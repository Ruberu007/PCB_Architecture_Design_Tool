"""QA3 repository integrity snapshot (read-only).

Usage: python3 -I integrity.py <output.json>

Hashes every git-tracked file plus untracked, non-ignored files outside QA3/,
the production SQLite database, and fingerprints heavy generated trees
(target/, build/, frontend/node_modules, frontend/dist) by file count, total
size and newest mtime instead of content hashes. Never writes outside the
given output path. Secrets: only hashes are recorded, never file contents.
"""
import hashlib, json, os, subprocess, sys, datetime

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
HEAVY = ['target', 'build', 'frontend/node_modules', 'frontend/dist', 'desktop/target']
GROUPS = {
    'dependency_manifests': ['Cargo.toml', 'Cargo.lock', 'frontend/package.json', 'frontend/package-lock.json',
                             'crates/domain/Cargo.toml', 'crates/server/Cargo.toml', 'crates/ai-providers/Cargo.toml', 'desktop/Cargo.toml'],
    'configuration': ['config/example.toml', 'config/trusted-sources.toml', 'frontend/vite.config.ts', 'frontend/vitest.config.ts',
                      'frontend/tsconfig.json', 'frontend/eslint.config.js', 'frontend/tsconfig.tsbuildinfo', '.gitignore'],
    'production_database': ['data/pcb-architect.db', 'data/pcb-architect.db-wal', 'data/pcb-architect.db-shm'],
}


def sha(path):
    h = hashlib.sha256()
    with open(path, 'rb') as f:
        for chunk in iter(lambda: f.read(1 << 20), b''):
            h.update(chunk)
    return h.hexdigest()


def git(*args):
    return subprocess.run(['git', *args], cwd=ROOT, capture_output=True, text=True).stdout


def tree_fingerprint(rel):
    p = os.path.join(ROOT, rel)
    if not os.path.isdir(p):
        return None
    n = size = 0; newest = 0.0
    for d, _, fs in os.walk(p):
        for f in fs:
            try:
                st = os.lstat(os.path.join(d, f))
            except OSError:
                continue
            n += 1; size += st.st_size; newest = max(newest, st.st_mtime)
    return {'files': n, 'bytes': size, 'newest_mtime': datetime.datetime.fromtimestamp(newest).isoformat() if n else None}


def main(out):
    tracked = [f for f in git('ls-files', '-z').split('\0') if f]
    untracked = [f for f in git('ls-files', '-z', '--others', '--exclude-standard').split('\0') if f and not f.startswith('QA3/')]
    files = {}
    for f in sorted(set(tracked + untracked)):
        p = os.path.join(ROOT, f)
        if os.path.isfile(p) and not f.startswith('QA3/'):
            files[f] = sha(p)
    groups = {}
    for g, paths in GROUPS.items():
        groups[g] = {}
        for f in paths:
            p = os.path.join(ROOT, f)
            groups[g][f] = {'sha256': sha(p), 'bytes': os.path.getsize(p),
                            'mtime': datetime.datetime.fromtimestamp(os.path.getmtime(p)).isoformat()} if os.path.isfile(p) else None
    def bucket(prefix):
        return {k: v for k, v in files.items() if k.startswith(prefix)}
    snap = {
        'generated_at': datetime.datetime.now().astimezone().isoformat(),
        'repository_root': ROOT,
        'git': {'branch': git('rev-parse', '--abbrev-ref', 'HEAD').strip(), 'commit': git('rev-parse', 'HEAD').strip(),
                'status_porcelain': git('status', '--porcelain=v1').splitlines()},
        'counts': {'tracked': len(tracked), 'untracked_non_ignored_outside_QA3': len(untracked), 'hashed': len(files)},
        'aggregate_sha256': {
            'all_hashed_files': hashlib.sha256(json.dumps(files, sort_keys=True).encode()).hexdigest(),
            'source_crates': hashlib.sha256(json.dumps(bucket('crates/'), sort_keys=True).encode()).hexdigest(),
            'source_frontend_src': hashlib.sha256(json.dumps(bucket('frontend/src/'), sort_keys=True).encode()).hexdigest(),
            'desktop': hashlib.sha256(json.dumps(bucket('desktop/'), sort_keys=True).encode()).hexdigest(),
            'QA1_evidence': hashlib.sha256(json.dumps(bucket('QA/'), sort_keys=True).encode()).hexdigest(),
            'QA2_evidence': hashlib.sha256(json.dumps(bucket('QA2/'), sort_keys=True).encode()).hexdigest(),
            'qa2_remediation_docs': hashlib.sha256(json.dumps(bucket('docs/qa2-remediation/'), sort_keys=True).encode()).hexdigest(),
        },
        'groups': groups,
        'heavy_tree_fingerprints': {t: tree_fingerprint(t) for t in HEAVY},
        'database_locations': ['data/pcb-architect.db (browser development, production for this workspace)',
                               'Tauri desktop app-data directory com.pcbarchitect.ai (not inspected)'],
        'secrets_policy': 'Only hashes recorded. Environment variable values are never captured.',
        'files_sha256': files,
    }
    with open(out, 'w') as f:
        json.dump(snap, f, indent=1)
    print(json.dumps({k: snap[k] for k in ('git', 'counts', 'aggregate_sha256')}, indent=1)[:3000])


if __name__ == '__main__':
    main(sys.argv[1])
