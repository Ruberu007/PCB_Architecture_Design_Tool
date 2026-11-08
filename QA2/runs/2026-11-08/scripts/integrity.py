"""QA2 read-only integrity snapshot. Writes only inside QA2/ (or a path given on the CLI).

Usage: python3 -I integrity.py snapshot <out.json>
       python3 -I integrity.py compare <before.json> <after.json> <report.md>
"""
import hashlib, json, os, subprocess, sys, datetime
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
# Full SHA-256 for everything except heavy build/dependency trees and QA2 itself.
FINGERPRINT_ONLY = {'target', 'frontend/node_modules', 'desktop/target'}
SKIP = {'.git', 'QA2/runs/2026-11-08'}


def sha(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for chunk in iter(lambda: f.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


def git(*args):
    return subprocess.run(['git', '--no-optional-locks', *args], cwd=ROOT, capture_output=True, text=True).stdout


def fingerprint(rel):
    """size+mtime digest: detects writes without hashing gigabytes."""
    h = hashlib.sha256(); count = 0
    base = ROOT / rel
    if not base.exists():
        return None
    for dirpath, dirnames, files in os.walk(base):
        dirnames.sort()
        for name in sorted(files):
            p = Path(dirpath) / name
            try:
                st = p.lstat()
            except OSError:
                continue
            h.update(f'{p.relative_to(ROOT)}|{st.st_size}|{st.st_mtime_ns}\n'.encode()); count += 1
    return {'files': count, 'digest': h.hexdigest()}


def snapshot():
    files = {}
    for dirpath, dirnames, names in os.walk(ROOT):
        rel_dir = Path(dirpath).relative_to(ROOT).as_posix()
        dirnames[:] = sorted(d for d in dirnames
                             if (f'{rel_dir}/{d}' if rel_dir != '.' else d) not in SKIP | FINGERPRINT_ONLY)
        for n in sorted(names):
            p = Path(dirpath) / n
            if p.is_symlink() or not p.is_file():
                continue
            files[p.relative_to(ROOT).as_posix()] = {'bytes': p.stat().st_size, 'sha256': sha(p)}
    return {
        'captured_at_utc': datetime.datetime.now(datetime.timezone.utc).isoformat(),
        'repository_root': str(ROOT),
        'git_branch': git('rev-parse', '--abbrev-ref', 'HEAD').strip(),
        'git_commit': git('rev-parse', 'HEAD').strip(),
        'git_status_porcelain': git('status', '--porcelain=v1').splitlines(),
        'git_status_ignored': git('status', '--porcelain=v1', '--ignored').splitlines(),
        'git_head_tree_hash': git('rev-parse', 'HEAD^{tree}').strip(),
        'git_diff_stat_worktree': git('diff', '--stat').strip(),
        'fingerprints': {r: fingerprint(r) for r in sorted(FINGERPRINT_ONLY)},
        'file_count': len(files),
        'files': files,
    }


def compare(before, after, report):
    b, a = json.loads(Path(before).read_text()), json.loads(Path(after).read_text())
    bf, af = b['files'], a['files']
    added = sorted(set(af) - set(bf)); removed = sorted(set(bf) - set(af))
    changed = sorted(k for k in set(af) & set(bf) if af[k]['sha256'] != bf[k]['sha256'])
    fp = {k: (b['fingerprints'].get(k), a['fingerprints'].get(k)) for k in a['fingerprints']}
    fp_changed = sorted(k for k, (x, y) in fp.items() if x != y)
    groups = {
        'Application source (crates/, frontend/src, desktop/)': lambda k: k.startswith(('crates/', 'frontend/src/', 'desktop/')),
        'Configuration / dependency manifests': lambda k: k in {'Cargo.toml', 'Cargo.lock', 'frontend/package.json', 'frontend/package-lock.json', 'frontend/tsconfig.json', 'frontend/vite.config.ts', 'frontend/vitest.config.ts', 'frontend/eslint.config.js', 'frontend/tsconfig.tsbuildinfo'} or k.startswith('config/') or '/.env' in k,
        'Databases (data/)': lambda k: k.startswith('data/'),
        'QA1 artifacts (QA/, QA handoff ZIP)': lambda k: k.startswith('QA/') or k.startswith('PCB_Architect_AI_QA_Handoff'),
        'Previous refinement evidence (docs/)': lambda k: k.startswith('docs/'),
        'Build outputs (frontend/dist, build/)': lambda k: k.startswith(('frontend/dist/', 'build/')),
    }
    lines = [f'# {Path(report).stem.replace("_", " ").title()}', '',
             f'- Baseline captured: {b["captured_at_utc"]}', f'- Comparison captured: {a["captured_at_utc"]}',
             f'- Branch: `{b["git_branch"]}` → `{a["git_branch"]}`', f'- Commit: `{b["git_commit"]}` → `{a["git_commit"]}`',
             f'- HEAD tree: `{b["git_head_tree_hash"]}` → `{a["git_head_tree_hash"]}`',
             f'- Files hashed (SHA-256, excluding .git, QA2, heavy trees): {len(bf)} → {len(af)}', '',
             '## Git status', '', '| Snapshot | Porcelain status |', '| --- | --- |',
             f'| Baseline | {"<br>".join(b["git_status_porcelain"]) or "clean"} |',
             f'| Final | {"<br>".join(a["git_status_porcelain"]) or "clean"} |', '',
             'Expected difference: `?? QA2/` appears only after QA2 artifacts exist (QA2 is excluded from hashing).', '',
             '## File hash comparison', '', '| Category | Added | Removed | Changed | Result |', '| --- | --- | --- | --- | --- |']
    unexpected = []
    for name, pred in groups.items():
        ad = [k for k in added if pred(k)]; rm = [k for k in removed if pred(k)]; ch = [k for k in changed if pred(k)]
        unexpected += ad + rm + ch
        lines.append(f'| {name} | {len(ad)} | {len(rm)} | {len(ch)} | {"UNCHANGED" if not (ad or rm or ch) else "MODIFIED"} |')
    other = [k for k in added + removed + changed if k not in unexpected]
    lines.append(f'| Other files | {len([k for k in other if k in added])} | {len([k for k in other if k in removed])} | {len([k for k in other if k in changed])} | {"UNCHANGED" if not other else "MODIFIED"} |')
    lines += ['', '## Heavy-tree fingerprints (path+size+mtime)', '', '| Tree | Baseline files | Final files | Result |', '| --- | --- | --- | --- |']
    for k, (x, y) in fp.items():
        lines.append(f'| `{k}` | {x and x["files"]} | {y and y["files"]} | {"UNCHANGED" if x == y else "CHANGED"} |')
    lines += ['', '## Detail', '']
    for label, items in (('Added', added), ('Removed', removed), ('Changed', changed)):
        lines.append(f'**{label}:** ' + (', '.join(f'`{k}`' for k in items) if items else 'none'))
        lines.append('')
    verdict = 'PASS — no repository file outside QA2/ changed.' if not (added or removed or changed or fp_changed) else 'ATTENTION — differences listed above were detected and are reported, not reverted.'
    lines += ['## Verdict', '', verdict, '']
    Path(report).write_text('\n'.join(lines))
    print(verdict, {'added': added, 'removed': removed, 'changed': changed, 'fingerprints_changed': fp_changed})


if __name__ == '__main__':
    if sys.argv[1] == 'snapshot':
        Path(sys.argv[2]).write_text(json.dumps(snapshot(), indent=1))
        print('snapshot written', sys.argv[2])
    else:
        compare(*sys.argv[2:5])
