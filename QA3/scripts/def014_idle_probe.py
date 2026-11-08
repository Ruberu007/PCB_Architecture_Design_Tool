"""QA3 DEF-014 idle-stability probe for the opt-in in-memory M12 diagram fixture.

Usage: python3 -I def014_idle_probe.py <fixture.json> <out.json>

The original failure: the fixture used sqlite::memory: with sqlx pool defaults
(idle_timeout 10 min, max_lifetime 30 min, min_connections 0). Once the only
connection was recycled, a fresh empty in-memory database was opened and every
endpoint returned DATABASE_ERROR. This probe exercises the fixture immediately,
then after idle gaps beyond both limits (11 min, then a further 21 min, i.e.
> 32 min since the last request), and finally runs a mutation-free diagram
generation and package listing. Read-only except the fixture's own in-memory DB.
"""
import json, sys, time, urllib.request, datetime

FIX, OUT = sys.argv[1], sys.argv[2]
for _ in range(600):
    try:
        meta = json.load(open(FIX)); break
    except Exception:
        time.sleep(2)
P, API = meta['project_id'], meta['api']
H = {'X-PCB-Client': 'desktop-v1', 'Content-Type': 'application/json'}
log = []


def call(method, path, body=None):
    t = time.time()
    req = urllib.request.Request(API + path, data=None if body is None else json.dumps(body).encode(), method=method, headers=H)
    try:
        with urllib.request.urlopen(req, timeout=60) as r:
            raw = r.read(); status = r.status
    except urllib.error.HTTPError as e:
        raw = e.read(); status = e.code
    except Exception as e:
        raw = str(e).encode(); status = -1
    try:
        body = json.loads(raw)
    except Exception:
        body = None
    code = body.get('error', {}).get('code') if isinstance(body, dict) and isinstance(body.get('error'), dict) else None
    return status, body, code, round((time.time() - t) * 1000)


def probe(label):
    rows = []
    for path in ['/api/health', f'/api/projects/{P}', f'/api/projects/{P}/diagrams', f'/api/projects/{P}/engineering-package',
                 f'/api/projects/{P}/traceability/workspace', f'/api/projects/{P}/component-selection/workspace']:
        s, b, code, ms = call('GET', path)
        rows.append({'path': path.replace(P, '{project}'), 'status': s, 'error_code': code, 'ms': ms})
    s, w, _, _ = call('GET', f'/api/projects/{P}/diagrams')
    gen = None
    if s == 200:
        s2, d, code, ms = call('POST', f'/api/projects/{P}/diagrams/generate', {'actor': 'QA3 idle probe', 'expected_fingerprint': w.get('fingerprint'), 'expected_revision': None, 'input': {'diagram_type': 'SYSTEM_OVERVIEW', 'diagram_id': None}})
        gen = {'status': s2, 'error_code': code, 'nodes': len(d.get('nodes', [])) if isinstance(d, dict) else None, 'ms': ms}
    entry = {'label': label, 'at': datetime.datetime.now().astimezone().isoformat(), 'requests': rows, 'generate_system_overview': gen,
             'database_error_seen': any(r['error_code'] == 'DATABASE_ERROR' for r in rows) or (gen or {}).get('error_code') == 'DATABASE_ERROR',
             'all_ok': all(r['status'] == 200 for r in rows) and (gen or {}).get('status') == 200}
    log.append(entry); json.dump({'project_id': P, 'api': API, 'probes': log}, open(OUT, 'w'), indent=1)
    print(label, entry['all_ok'], entry['database_error_seen'], flush=True)


probe('t0_immediate')
for i in range(5):  # connection reuse: rapid repeated requests
    probe(f't0_repeat_{i+1}')
time.sleep(11 * 60)
probe('after_11min_idle (beyond sqlx default idle_timeout 10 min)')
time.sleep(21 * 60)
probe('after_further_21min_idle (>32 min since start; beyond default max_lifetime 30 min)')
