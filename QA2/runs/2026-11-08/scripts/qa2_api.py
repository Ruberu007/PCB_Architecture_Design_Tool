"""QA2 HTTP harness: records every request and every managed test case. No credentials are handled here."""
import json, time, urllib.request, urllib.error, datetime, os
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]; Q = ROOT / 'QA2/runs/2026-11-08'
BASE = os.environ.get('QA2_API', 'http://127.0.0.1:3250')
HEADERS = {'Content-Type': 'application/json', 'X-PCB-Client': 'desktop-v1'}
REDACT = ['qa2-dummy-credential-not-a-secret-7Q2']


def load(rel, default):
    p = Q / rel
    return json.loads(p.read_text()) if p.exists() else default


def save(rel, data):
    p = Q / rel; p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(data, indent=2, ensure_ascii=False) + '\n')


def scrub(raw: bytes) -> bytes:
    for s in REDACT:
        raw = raw.replace(s.encode(), b'[QA2-DUMMY-KEY-FOUND]')
    return raw


def call(method, path, body=None, purpose='', headers=None, timeout=70, raw=False):
    start = time.time()
    h = dict(HEADERS, **(headers or {}))
    h = {k: v for k, v in h.items() if v is not None}
    req = urllib.request.Request(BASE + path, data=None if body is None else json.dumps(body).encode(), headers=h, method=method)
    resp_headers = {}
    try:
        with urllib.request.urlopen(req, timeout=timeout) as r:
            status, data_raw = r.status, r.read(); resp_headers = dict(r.headers)
    except urllib.error.HTTPError as e:
        status, data_raw = e.code, e.read(); resp_headers = dict(e.headers)
    except Exception as e:
        status, data_raw = 0, json.dumps({'client_error': type(e).__name__}).encode()
    leaked = any(s.encode() in data_raw for s in REDACT)
    if raw:
        data = data_raw
    else:
        try:
            data = json.loads(scrub(data_raw))
        except Exception:
            data = {'body_excerpt': scrub(data_raw)[:400].decode(errors='replace')}
    rec = {'id': None, 'method': method, 'route': path, 'purpose': purpose, 'http_status': status,
           'duration_seconds': round(time.time() - start, 3),
           'timestamp': datetime.datetime.now(datetime.timezone.utc).isoformat(),
           'request_body': body, 'dummy_key_in_response': leaked,
           'content_type': resp_headers.get('content-type') or resp_headers.get('Content-Type'),
           'response': ('<binary %d bytes>' % len(data)) if raw else data}
    log_path = os.environ.get('QA2_REQUEST_LOG', 'api/api_requests.json'); log = load(log_path, []); rec['id'] = f'API2-{len(log)+1:04}'; log.append(rec); save(log_path, log)
    print(f'{rec["id"]} {method} {path} -> {status} ({rec["duration_seconds"]}s)', flush=True)
    return status, data


def case(cid, milestone, area, title, status, evidence='', expected='', actual='', category='API'):
    """status: PASS | FAIL | BLOCKED | NOT_RUN | NOT_APPLICABLE"""
    assert status in {'PASS', 'FAIL', 'BLOCKED', 'NOT_RUN', 'NOT_APPLICABLE'}
    cases = [c for c in load('test_cases/managed_cases.json', []) if c['id'] != cid]
    cases.append({'id': cid, 'milestone': milestone, 'area': area, 'category': category, 'title': title, 'status': status,
                  'expected': expected, 'actual': actual if isinstance(actual, str) else json.dumps(actual)[:1500], 'evidence': evidence})
    save('test_cases/managed_cases.json', cases)
    print(f'  [{status}] {cid} {title}', flush=True)
    return status


def last_api_id():
    path = os.environ.get('QA2_REQUEST_LOG', 'api/api_requests.json'); log = load(path, []); return path + '#' + log[-1]['id'] if log else ''


def check(cid, milestone, area, title, ok, expected, actual, evidence=None, category='API'):
    return case(cid, milestone, area, title, 'PASS' if ok else 'FAIL', evidence or last_api_id(), expected, actual, category)


def err(d):
    return (d.get('error') or {}).get('code') if isinstance(d, dict) else None
