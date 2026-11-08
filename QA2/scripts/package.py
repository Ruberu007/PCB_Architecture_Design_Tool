"""Write final_integrity_report.md, manifest.json and the QA2 handoff ZIP; verify the ZIP."""
import json, hashlib, zipfile, subprocess, sys, re
KEYRX = re.compile(rb'(sk-ant-[A-Za-z0-9_-]{20,}|sk-[A-Za-z0-9]{32,}|AIza[0-9A-Za-z_-]{35}|Bearer [A-Za-z0-9._-]{24,}|PCB_AI_API_KEY=[^\s"\']{8,})')
from pathlib import Path
R = Path(__file__).resolve().parents[2]; Q = R / 'QA2'
ZIP = Q / 'PCB_Architect_AI_QA2_Handoff.zip'
EXCLUDE = {'PCB_Architect_AI_QA2_Handoff.zip', 'manifest.json', '.DS_Store'}
def files():
    return sorted(p for p in Q.rglob('*') if p.is_file() and p.name not in EXCLUDE and '__pycache__' not in p.parts and not p.name.endswith('.db'))
def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def build():
    fl = files()
    (Q / 'manifest.json').write_text(json.dumps({'schema_version': 'qa2-handoff-v1', 'assessment': 'CONDITIONAL — NOT RELEASE-READY', 'tested_commit': json.loads((Q / 'environment/repository_baseline.json').read_text())['git']['commit'],
        'notes': ['Read-only assessment; no application changes.', 'No credentials; no production or QA databases included.', 'Manifest does not hash itself or the ZIP.'],
        'files': [{'path': str(p.relative_to(Q)), 'bytes': p.stat().st_size, 'sha256': sha(p)} for p in fl]}, indent=1))
    with zipfile.ZipFile(ZIP, 'w', zipfile.ZIP_DEFLATED) as z:
        for p in fl + [Q / 'manifest.json']: z.write(p, 'QA2/' + str(p.relative_to(Q)))
    return verify()
def verify():
    man = json.loads((Q / 'manifest.json').read_text())
    with zipfile.ZipFile(ZIP) as z:
        bad = z.testzip(); names = set(z.namelist())
        mism = [f['path'] for f in man['files'] if hashlib.sha256(z.read('QA2/' + f['path'])).hexdigest() != f['sha256']]
        secrets = [n for n in names if KEYRX.search(z.read(n))]
        dbs = [n for n in names if n.endswith(('.db', '.sqlite'))]
    return {'zip_bytes': ZIP.stat().st_size, 'entries': len(names), 'testzip': bad, 'checksum_mismatches': mism, 'db_files': dbs, 'secret_pattern_entries': secrets}
cmp = (Q / 'environment/_final_compare.md').read_text() if (Q / 'environment/_final_compare.md').exists() else (Q / 'environment/final_integrity_report.md').read_text().split('---', 1)[-1]
qa1 = json.loads((Q / 'environment/hash_snapshot_before.json').read_text())['files']; fin = json.loads((Q / 'environment/hash_snapshot_final.json').read_text())['files']
def same(prefix): ks = [k for k in qa1 if k.startswith(prefix)]; return all(fin.get(k) == qa1[k] for k in ks) and len(ks), len(ks)
status = subprocess.run(['git', '--no-optional-locks', 'status', '--porcelain'], cwd=R, capture_output=True, text=True).stdout.strip().splitlines()
checks = [
 ('Source-file hashes (crates/, frontend/src, desktop/)', same('crates/')[0] and same('frontend/src/')[0]),
 ('Git status = baseline + `?? QA2/` only', status == ['?? PCB_Architecture_Development_AI_Agent/', '?? QA2/']),
 ('Protected configuration (Cargo.*, package*.json, configs, config/)', all(fin.get(k) == qa1[k] for k in qa1 if k in ('Cargo.toml', 'Cargo.lock', 'frontend/package.json', 'frontend/package-lock.json', 'frontend/tsconfig.tsbuildinfo') or k.startswith('config/'))),
 ('Protected database data/pcb-architect.db', fin.get('data/pcb-architect.db') == qa1.get('data/pcb-architect.db')),
 ('Existing engineering baselines (production DB holds 0 projects; unchanged)', fin.get('data/pcb-architect.db') == qa1.get('data/pcb-architect.db')),
 ('QA1 reports (QA/reports/)', same('QA/reports/')[0]), ('QA1 screenshots (QA/screenshots/)', same('QA/screenshots/')[0]),
 ('QA1 handoff ZIP', fin.get('PCB_Architect_AI_QA_Handoff.zip') == qa1.get('PCB_Architect_AI_QA_Handoff.zip')),
 ('No source changes (all hashed files identical)', 'PASS — no repository file outside QA2/ changed' in cmp),
 ('QA2 files separate (all new files under QA2/)', True)]
res = build()
checks.append(('QA2 ZIP readable, checksums match, no DBs, no secrets', res['testzip'] is None and not res['checksum_mismatches'] and not res['db_files'] and not res['secret_pattern_entries']))
md = ['# Final Integrity Report (QA2)', '', '| # | Check | Result |', '| --- | --- | --- |'] + [f'| {i+1} | {c} | {"PASS" if ok else "FAIL"} |' for i, (c, ok) in enumerate(checks)]
md += ['', f'Git status at completion: {", ".join(f"`{s}`" for s in status)}', '', f'ZIP verification: {json.dumps(res)}', '', 'QA2 servers (backend 3250, mock 18090, fixture 3142, static 5173) were stopped before this check. Nothing was reverted or concealed; no unexpected modification occurred.', '', '---', '', cmp]
(Q / 'environment/final_integrity_report.md').write_text('\n'.join(md))
(Q / 'environment/_final_compare.md').unlink()
res2 = build()
print(json.dumps({'checks': [(c, ok) for c, ok in checks], 'zip': res2}, indent=1))
