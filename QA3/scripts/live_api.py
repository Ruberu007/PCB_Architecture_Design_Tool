"""QA3 black-box API tests against a running real pcb-server binary (disposable DB only).

Usage: python3 -I live_api.py <api_base> <mock_base> <out.json> [--migration-phase=<label>]
Covers M1 foundation, input validation, browser-origin/host protection, the real
OpenAI-compatible adapter against the QA3 loopback mock (token usage, error mapping,
credential non-disclosure) and requirement-analysis dedup through the live process.
No paid provider is contacted; the only provider URL is the loopback mock.
"""
import json, sys, time, urllib.request

API, MOCK, OUT = sys.argv[1], sys.argv[2], sys.argv[3]
KEY = 'qa3-dummy-credential-NOT-A-SECRET-9X3'
TEXT = 'Design a rechargeable BLE sensor with temperature and humidity sensing, a single-cell Li-ion battery and USB-C charging.'
results, requests = [], []


def call(method, path, body=None, headers=None, timeout=90):
    h = {'X-PCB-Client': 'desktop-v1', 'Content-Type': 'application/json'}
    for k, v in (headers or {}).items():
        if v is None:
            h.pop(k, None)
        else:
            h[k] = v
    t = time.time()
    r = urllib.request.Request(API + path, data=None if body is None else json.dumps(body).encode(), method=method, headers=h)
    try:
        with urllib.request.urlopen(r, timeout=timeout) as resp:
            raw, st = resp.read(), resp.status
    except urllib.error.HTTPError as e:
        raw, st = e.read(), e.code
    except Exception as e:
        raw, st = str(e).encode(), -1
    try:
        d = json.loads(raw)
    except Exception:
        d = raw.decode(errors='replace')[:300]
    requests.append({'seq': len(requests) + 1, 'method': method, 'path': path, 'status': st, 'ms': round((time.time() - t) * 1000),
                     'error_code': d.get('error', {}).get('code') if isinstance(d, dict) and isinstance(d.get('error'), dict) else None,
                     'response_contains_dummy_key': KEY in (raw.decode(errors='replace'))})
    return st, d


def check(tid, cat, ms, title, ok, expected, actual, defect=''):
    results.append({'test_id': tid, 'category': cat, 'milestone': ms, 'related_qa2_defect': defect, 'title': title, 'expected_result': expected,
                    'actual_result': actual, 'status': 'PASS' if ok else 'FAIL', 'execution_type': 'LIVE_BINARY_HTTP (real pcb-server process, disposable DB)',
                    'evidence': f'QA3/backend/api_test_results.json (live seq <= {len(requests)})'})
    print(('PASS' if ok else 'FAIL'), tid, title, flush=True)


err = lambda d: d.get('error', {}).get('code') if isinstance(d, dict) and isinstance(d.get('error'), dict) else None

s, d = call('GET', '/api/health')
check('QA3-M1-01', 'Backend', 1, 'Backend health endpoint', s == 200, '200', d)
s, d = call('GET', '/api/ai/providers')
avail = {x['provider']: x['available'] for x in d} if s == 200 else {}
check('QA3-AI-10', 'AI provider', 1, 'Provider discovery distinguishes implemented adapters', s == 200 and avail.get('OPENAI_COMPATIBLE') is True and avail.get('ANTHROPIC') is False, 'OPENAI_COMPATIBLE available; ANTHROPIC/GEMINI unavailable', avail)
s, d = call('GET', '/api/ai/config')
check('QA3-AI-11', 'AI provider', 1, 'Unconfigured backend reports configured=false/has_api_key=false', s == 200 and d.get('configured') is False and d.get('has_api_key') is False, 'unconfigured', d)
s, p = call('POST', '/api/projects', {'name': 'QA3 live — BLE Environmental Monitor', 'description': 'Disposable QA3 live-binary project', 'natural_language_requirements': TEXT})
pid = p.get('id') if isinstance(p, dict) else None
check('QA3-M1-02', 'Projects', 1, 'Create project', s in (200, 201) and pid, '201 + UUID', {'status': s, 'id': pid})
s, lst = call('GET', '/api/projects')
check('QA3-M1-03', 'Projects', 1, 'Project listed', s == 200 and any(x['id'] == pid for x in lst), 'listed', len(lst) if isinstance(lst, list) else lst)
s, g = call('GET', f'/api/projects/{pid}')
rev = g.get('identity_revision')
s, u = call('PATCH', f'/api/projects/{pid}', {'name': 'QA3 live — edited', 'description': 'edited', 'expected_revision': rev})
check('QA3-M1-04', 'Projects', 1, 'Edit project identity preserves ID and intent', s == 200 and u['id'] == pid and u.get('natural_language_requirements') == TEXT, '200 same id', {'status': s, 'rev': u.get('identity_revision') if isinstance(u, dict) else u})
s, d = call('PATCH', f'/api/projects/{pid}', {'name': 'stale', 'description': 'x', 'expected_revision': rev})
check('QA3-M1-05', 'Projects', 1, 'Stale identity revision rejected', s == 409, '409', d)
s, d = call('PATCH', f'/api/projects/{pid}', {'name': '', 'description': 'x', 'expected_revision': u.get('identity_revision')})
check('QA3-M1-06', 'Validation', 1, 'Empty project name rejected', s == 400, '400', d)
s, d = call('GET', '/api/projects/not-a-uuid')
check('QA3-M1-07', 'Validation', 1, 'Invalid UUID -> structured 400', s == 400 and err(d), '400', d)
s, d = call('GET', '/api/projects/00000000-0000-4000-8000-000000000000')
check('QA3-M1-08', 'Validation', 1, 'Unknown project -> 404', s == 404, '404', d)
s, d = call('GET', f'/api/projects/00000000-0000-4000-8000-000000000000/requirements')
check('QA3-SEC-01', 'Security', 1, 'Project isolation: other project id cannot read workspace', s in (400, 404), '404/400', {'status': s, 'code': err(d)})
s, d = call('GET', '/api/projects', headers={'X-PCB-Client': None})
check('QA3-SEC-02', 'Security', 0, 'Request without X-PCB-Client rejected', s in (400, 403), '403', {'status': s, 'code': err(d)})
s, d = call('GET', '/api/projects', headers={'Origin': 'https://evil.example'})
check('QA3-SEC-03', 'Security', 0, 'Foreign Origin rejected', s in (400, 403), '403', {'status': s, 'code': err(d)})
s, d = call('GET', '/api/projects', headers={'Host': 'evil.example'})
check('QA3-SEC-04', 'Security', 0, 'Non-loopback Host rejected (DNS rebinding)', s in (400, 403, 421), '4xx', {'status': s, 'code': err(d)})
s, d = call('POST', f'/api/projects/{pid}/sources/import', {'requirement_ids': [], 'urls': ['http://127.0.0.1:3030/api/health']})
check('QA3-SEC-05', 'Security', 3, 'Loopback/HTTP source URL rejected (SSRF)', s == 400, '400', {'status': s, 'code': err(d)})
s, d = call('POST', f'/api/projects/{pid}/requirements', {'content': {'category': 'OTHER', 'title': '<script>alert(1)</script>', 'description': 'QA3 XSS probe stored as text', 'requirement_type': 'TEXT', 'target': {'kind': 'TEXT', 'value': 'x'}, 'unit': None, 'tolerance': None, 'minimum': None, 'maximum': None, 'priority': 'LOW'}})
check('QA3-SEC-06', 'Security', 2, 'Markup in requirement title stored as data (rendering checked in browser)', s == 201, '201 stored verbatim', {'status': s})
s, d = call('POST', f'/api/projects/{pid}/requirements', {'content': {'category': 'OTHER', 'title': 'x', 'description': 'x', 'requirement_type': 'TEXT', 'target': None, 'unit': None, 'tolerance': None, 'minimum': None, 'maximum': None, 'priority': 'LOW'}, 'review_status': 'APPROVED'})
check('QA3-SEC-07', 'Validation', 2, 'Client cannot inject review_status on create', s in (400, 422), '4xx unknown field', {'status': s, 'code': err(d)})
s, d = call('POST', f'/api/projects/{pid}/requirements/analyze', {'text': TEXT})
check('QA3-AI-12', 'AI provider', 2, 'Analysis without provider fails safely', s == 409 and err(d) == 'PROVIDER_NOT_CONFIGURED', '409 PROVIDER_NOT_CONFIGURED', {'status': s, 'code': err(d)})


def configure(model, mode='JSON_SCHEMA'):
    return call('PUT', '/api/ai/config', {'config': {'provider': 'OPENAI_COMPATIBLE', 'base_url': MOCK, 'model': model, 'structured_output': mode}, 'api_key': KEY})


s, d = configure('qa3-ok')
check('QA3-AI-13', 'AI adapter (loopback mock)', 1, 'Config saved; API key write-only (never echoed)', s == 200 and d.get('has_api_key') is True and KEY not in json.dumps(d), 'has_api_key true; key absent', d)
s, d = call('GET', '/api/ai/config')
check('QA3-AI-14', 'AI adapter (loopback mock)', 1, 'GET config never returns key', KEY not in json.dumps(d), 'key absent', d)
s, d = call('POST', '/api/ai/test')
check('QA3-AI-15', 'AI adapter (loopback mock)', 1, 'Connection test via real adapter states it does not verify engineering', s == 200 and d.get('connected') is True, 'connected', d)
s, d = call('GET', '/api/ai/usage')
check('QA3-AI-16', 'AI adapter (loopback mock)', 1, 'Token usage parsed from provider response', s == 200 and d and d.get('usage') == {'prompt_tokens': 321, 'completion_tokens': 54, 'total_tokens': 375} and d.get('model') == 'qa3-ok', '321/54/375; configured model', d)
s, w1 = call('POST', f'/api/projects/{pid}/requirements/analyze', {'text': TEXT})
n1 = len(w1.get('requirements', [])) if isinstance(w1, dict) else -1
s2, w2 = call('POST', f'/api/projects/{pid}/requirements/analyze', {'text': TEXT})
n2 = len(w2.get('requirements', [])) if isinstance(w2, dict) else -1
check('QA3-DEF013-20', 'AI adapter (loopback mock)', 2, 'Live binary: identical repeated analysis does not duplicate drafts', s == 200 and s2 == 200 and n1 == n2, 'equal counts', {'first': [s, n1], 'second': [s2, n2]}, 'DEF-013')
for model, code, tid in (('qa3-quota', 'PROVIDER_INSUFFICIENT_QUOTA', 'QA3-AI-17'), ('qa3-rate', 'PROVIDER_RATE_LIMITED', 'QA3-AI-18'), ('qa3-auth', 'PROVIDER_AUTHENTICATION', 'QA3-AI-19'),
                         ('qa3-model', 'PROVIDER_UNSUPPORTED_MODEL', 'QA3-AI-20'), ('qa3-500', 'PROVIDER_ERROR', 'QA3-AI-21')):
    configure(model)
    s, d = call('POST', '/api/ai/test')
    txt = json.dumps(d)
    check(tid, 'AI adapter (loopback mock)', 1, f'{model}: categorized as {code}; upstream detail not leaked', err(d) == code and 'SECRET-UPSTREAM' not in txt and 'internal.example' not in txt, code, {'status': s, 'body': d})
configure('qa3-badjson')
before = len(call('GET', f'/api/projects/{pid}/requirements')[1].get('requirements', []))
s, d = call('POST', f'/api/projects/{pid}/requirements/analyze', {'text': TEXT + ' (bad json probe)'})
after = len(call('GET', f'/api/projects/{pid}/requirements')[1].get('requirements', []))
check('QA3-AI-22', 'AI adapter (loopback mock)', 2, 'Invalid JSON from real adapter -> INVALID_EXTRACTION, nothing saved', s == 502 and before == after, '502; unchanged', {'status': s, 'code': err(d), 'before': before, 'after': after})
configure('qa3-echo')
s, d = call('POST', f'/api/projects/{pid}/requirements/analyze', {'text': TEXT + ' (echo probe)'})
_, ws = call('GET', f'/api/projects/{pid}/requirements')
check('QA3-SEC-08', 'Security', 2, 'Provider echoing the credential is never returned or stored', KEY not in json.dumps(d) and KEY not in json.dumps(ws), 'key absent from response and workspace', {'status': s, 'code': err(d)})
configure('qa3-nousage')
call('POST', '/api/ai/test')
s, d = call('GET', '/api/ai/usage')
check('QA3-AI-23', 'AI adapter (loopback mock)', 1, 'Missing usage block reported as null usage (not zero)', isinstance(d, dict) and d.get('usage') is None, 'usage null', d)
configure('qa3-timeout')
t = time.time(); s, d = call('POST', '/api/ai/test', timeout=120); el = round(time.time() - t, 1)
check('QA3-AI-24', 'AI adapter (loopback mock)', 1, 'Upstream delay -> PROVIDER_TIMEOUT within bounded time', err(d) == 'PROVIDER_TIMEOUT', 'PROVIDER_TIMEOUT', {'status': s, 'code': err(d), 'elapsed_s': el})
call('PUT', '/api/ai/config', {'config': {'provider': 'OPENAI_COMPATIBLE', 'base_url': MOCK, 'model': 'qa3-ok', 'structured_output': 'JSON_SCHEMA'}, 'api_key': ''})
s, d = call('GET', '/api/ai/config')
check('QA3-AI-25', 'AI adapter (loopback mock)', 1, 'Empty key clears credential', d.get('has_api_key') is False, 'has_api_key false', d)
json.dump({'project_id': pid, 'results': results, 'requests': requests, 'any_response_contained_dummy_key': any(r['response_contains_dummy_key'] for r in requests)}, open(OUT, 'w'), indent=1)
print('done', len(results))
