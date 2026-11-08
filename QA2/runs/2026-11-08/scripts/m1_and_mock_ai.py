"""M1 foundation, provider discovery and MOCKED AI tests (loopback mock; zero paid requests)."""
import json, threading, time
from qa2_api import *

MOCK = 'http://127.0.0.1:18090/v1'; KEY = 'qa2-dummy-credential-not-a-secret-7Q2'
BLE_TEXT = ('Design a rechargeable BLE environmental monitoring device using a temperature and humidity sensor, a low-power MCU, '
            'a single-cell Li-ion battery, USB-C charging, a suitable BLE antenna, and a programming/debug interface. The device must '
            'support low-power operation. Identify missing engineering requirements instead of inventing specifications.')
MAIN = {'name': 'QA2 — BLE Environmental Monitoring Device',
        'description': 'Disposable isolated QA2 assessment project. Not production hardware; no numeric specification assumed.',
        'natural_language_requirements': BLE_TEXT}

# ---- M1 foundation
s, d = call('GET', '/api/health', purpose='Backend startup / liveness')
check('M1-001', 1, 'Backend', 'Backend starts and health reports milestone 12', s == 200 and d.get('status') == 'ok', '200 status ok', d)
s, d = call('GET', '/api/ai/providers', purpose='Provider discovery')
avail = {x['provider']: x['available'] for x in d} if s == 200 else {}
save('api/provider_discovery.json', d)
check('AI-001', 1, 'AI provider', 'Provider list distinguishes implemented adapters', s == 200 and avail.get('OPENAI_COMPATIBLE') and avail.get('GOOGLE_GEMINI') is False and avail.get('ANTHROPIC') is False,
      'OpenAI-compatible family available; native Gemini/Anthropic flagged unavailable', avail)
s, d = call('GET', '/api/ai/config', purpose='Initial AI config (no provider)')
check('AI-002', 1, 'AI provider', 'Unconfigured backend reports configured=false, has_api_key=false', s == 200 and d['configured'] is False and d['has_api_key'] is False, 'configured=false', d)
s, d = call('POST', '/api/ai/test', purpose='Connection test without provider')
check('AI-003', 1, 'AI provider', 'Connection test without provider returns PROVIDER_NOT_CONFIGURED', s == 409 and err(d) == 'PROVIDER_NOT_CONFIGURED', '409 PROVIDER_NOT_CONFIGURED', d)
for kind, cid in (('GOOGLE_GEMINI', 'AI-004'), ('ANTHROPIC', 'AI-005')):
    s, d = call('PUT', '/api/ai/config', {'config': {'provider': kind, 'base_url': 'https://example.invalid/v1', 'model': 'x', 'structured_output': 'JSON_SCHEMA'}, 'api_key': ''}, f'Native {kind} adapter availability')
    check(cid, 1, 'AI provider', f'Native {kind} configuration is rejected as unsupported (no adapter)', s >= 400 and s < 500, '4xx unsupported provider; no network call', d)

s, p = call('POST', '/api/projects', MAIN, 'Create isolated QA2 main project')
save('environment/main_project.json', p)
pid = p['id']
check('M1-002', 1, 'Projects', 'Create QA2 main project', s in (200, 201) and p['name'] == MAIN['name'], '201 with UUID', {k: p.get(k) for k in ('id', 'name', 'identity_revision', 'verification_state')})
s, lst = call('GET', '/api/projects', purpose='Project list/selection source')
check('M1-003', 1, 'Projects', 'Project list contains created project', s == 200 and any(x['id'] == pid for x in lst), 'listed', len(lst))
s, g = call('GET', f'/api/projects/{pid}', purpose='Project fetch')
check('M1-004', 1, 'Projects', 'Project fetch by id', s == 200 and g['id'] == pid, '200', g.get('id'))
rev = g.get('identity_revision', g.get('revision'))
s, u = call('PATCH', f'/api/projects/{pid}', {'name': MAIN['name'] + ' (edited)', 'description': MAIN['description'], 'expected_revision': rev}, 'BUG-001 regression: edit identity')
check('BUG001-1', 1, 'Projects', 'BUG-001: PATCH edits existing project and preserves ID', s == 200 and u['id'] == pid and u['name'].endswith('(edited)'), 'same ID, new name, revision+1', {k: u.get(k) for k in ('id', 'name', 'identity_revision')})
check('BUG001-2', 1, 'Projects', 'BUG-001: identity edit leaves natural-language intent untouched', s == 200 and u.get('natural_language_requirements') == BLE_TEXT, 'intent unchanged', u.get('natural_language_requirements', '')[:80])
s, d = call('PATCH', f'/api/projects/{pid}', {'name': 'stale write', 'description': 'x', 'expected_revision': rev}, 'Stale revision guard')
check('BUG001-3', 1, 'Projects', 'BUG-001: stale identity revision rejected (409)', s == 409, '409 PROJECT_REVISION_CONFLICT', d)
s, d = call('PATCH', f'/api/projects/{pid}', {'name': '', 'description': 'x', 'expected_revision': u['identity_revision']}, 'Invalid name')
check('BUG001-4', 1, 'Projects', 'BUG-001: empty name rejected', s == 400, '400', d)
s, d = call('PATCH', f'/api/projects/{pid}', {'name': 'x', 'description': 'x', 'expected_revision': u['identity_revision'], 'natural_language_requirements': 'tamper'}, 'Protected field')
check('BUG001-5', 1, 'Projects', 'BUG-001: protected field (intent) cannot be patched', s == 400, '400 unknown field', d)
s, u2 = call('PATCH', f'/api/projects/{pid}', {'name': MAIN['name'], 'description': MAIN['description'], 'expected_revision': u['identity_revision']}, 'Restore name')
check('M1-005', 1, 'Projects', 'Identity can be restored; ID still preserved', s == 200 and u2['id'] == pid and u2['name'] == MAIN['name'], 'restored', {k: u2.get(k) for k in ('id', 'name', 'identity_revision')})
s, d = call('GET', '/api/projects/not-a-uuid', purpose='Invalid UUID')
check('M1-006', 1, 'API errors', 'Invalid project UUID returns 400 structured error', s == 400 and err(d), '400', d)
s, d = call('GET', '/api/projects/00000000-0000-4000-8000-000000000000', purpose='Unknown project')
check('M1-007', 1, 'API errors', 'Unknown project returns 404', s == 404, '404', d)
s, d = call('POST', '/api/projects', {'name': 'x'}, 'Missing fields')
check('M1-008', 1, 'API errors', 'Malformed create body rejected with structured error', 400 <= s < 500 and err(d), '4xx', d)
s, d = call('GET', '/api/projects', purpose='Missing X-PCB-Client header', headers={'X-PCB-Client': None})
check('SEC-001', 0, 'Security', 'Request without X-PCB-Client header rejected', s in (400, 403), '403/400', d, category='Security')
s, d = call('GET', '/api/projects', purpose='Foreign Origin', headers={'Origin': 'https://evil.example'})
check('SEC-002', 0, 'Security', 'Foreign browser Origin rejected', s in (400, 403), '403', d, category='Security')
s, d = call('GET', '/api/projects', purpose='DNS-rebinding Host', headers={'Host': 'evil.example:3250'})
check('SEC-003', 0, 'Security', 'Non-loopback Host header rejected', s in (400, 403, 421), '4xx', d, category='Security')

# ---- Mocked AI (separate disposable project)
s, mp = call('POST', '/api/projects', {'name': 'QA2 — Mock AI harness (NOT engineering data)', 'description': 'Canned loopback mock responses only; validates parsing and error handling.', 'natural_language_requirements': BLE_TEXT}, 'Mock-AI project')
mid = mp['id']; save('environment/mock_project.json', mp)


def configure(model, kind='OPENAI_COMPATIBLE', mode='JSON_SCHEMA', key=KEY, base=MOCK):
    return call('PUT', '/api/ai/config', {'config': {'provider': kind, 'base_url': base, 'model': model, 'structured_output': mode}, 'api_key': key}, f'Configure mock model {model}')


s, d = configure('qa2-mock-ok')
check('AI-006', 1, 'AI provider', 'Mock config saved; key is write-only (not echoed)', s == 200 and d['has_api_key'] is True and KEY not in json.dumps(d), 'has_api_key true; key absent', d, category='Mocked AI')
s, d = call('GET', '/api/ai/usage', purpose='Usage before any request')
check('BUG005-1', 1, 'AI telemetry', 'BUG-005: usage is null before any completion (not zero)', s == 200 and d is None, 'null', d, category='Mocked AI')
s, d = call('POST', '/api/ai/test', purpose='Mock connection test')
check('AI-007', 1, 'AI provider', 'Connection test succeeds and states it does not verify engineering', s == 200 and d.get('connected') is True and 'does not verify' in d.get('message', ''), 'connected', d, category='Mocked AI')
s, d = call('GET', '/api/ai/usage', purpose='Usage after probe')
check('BUG005-2', 1, 'AI telemetry', 'BUG-005: usage reports prompt/completion/total tokens and configured model (not upstream echo)', s == 200 and d and d['usage'] == {'prompt_tokens': 123, 'completion_tokens': 45, 'total_tokens': 168} and d['model'] == 'qa2-mock-ok' and d['request_status'] == 'SUCCEEDED', 'tokens 123/45/168, model qa2-mock-ok', d, category='Mocked AI')

s, w = call('POST', f'/api/projects/{mid}/requirements/analyze', {'text': BLE_TEXT}, 'Mock structured extraction (canned valid)')
save('api/mock_extraction_workspace.json', w)
reqs = w.get('requirements', []) if s == 200 else []
check('AI-008', 2, 'Requirements', 'Valid structured output parsed and saved', s == 200 and len(reqs) == 8, '8 drafts', len(reqs), category='Mocked AI')
statuses = sorted({r.get('review_status') for r in reqs}); vstates = sorted({r.get('verification_state', r.get('verification')) for r in reqs})
check('AI-009', 2, 'Requirements', 'AI drafts are NOT auto-approved', s == 200 and 'APPROVED' not in statuses, 'no APPROVED', {'review_status': statuses, 'verification': vstates}, category='Mocked AI')
issues = w.get('issues', w.get('missing_information', []))
check('AI-010', 2, 'Requirements', 'Missing information preserved as review issues', s == 200 and len([i for i in issues if i.get('kind', i.get('issue_type', 'MISSING')) in ('MISSING_INFORMATION', 'MISSING')]) >= 7 or len(issues) >= 8, '>=7 missing items + 1 ambiguity', len(issues), category='Mocked AI')
nums = [r for r in reqs if r['content'].get('minimum') is not None or r['content'].get('maximum') is not None or r['content']['target'].get('kind') == 'NUMBER']
check('AI-011', 2, 'Requirements', 'No numeric values present when none supplied', not nums, '0 numeric targets', len(nums), category='Mocked AI')
before = len(reqs)
s, d = configure('qa2-mock-fabricated-quote')
s, d = call('POST', f'/api/projects/{mid}/requirements/analyze', {'text': BLE_TEXT}, 'Mock: USER_STATED with fabricated quote')
s2, w2 = call('GET', f'/api/projects/{mid}/requirements', purpose='Count after rejected extraction')
check('AI-012', 2, 'Requirements', 'Fabricated source excerpt rejected; nothing saved', s == 502 and err(d) == 'INVALID_EXTRACTION' and len(w2['requirements']) == before, '502 INVALID_EXTRACTION, count unchanged', {'status': s, 'code': err(d), 'count': len(w2['requirements'])}, category='Mocked AI')
for model, cid, label in (('qa2-mock-badjson', 'AI-013', 'Non-JSON structured output'), ('qa2-mock-schema', 'AI-014', 'Schema-invalid structured output')):
    configure(model); s, d = call('POST', f'/api/projects/{mid}/requirements/analyze', {'text': BLE_TEXT}, 'Mock: ' + label)
    s2, w2 = call('GET', f'/api/projects/{mid}/requirements', purpose='Count after rejected extraction')
    check(cid, 2, 'Requirements', label + ' rejected; nothing saved', s == 502 and err(d) == 'INVALID_EXTRACTION' and len(w2['requirements']) == before, '502 INVALID_EXTRACTION', {'status': s, 'code': err(d)}, category='Mocked AI')
configure('qa2-mock-invented'); s, d = call('POST', f'/api/projects/{mid}/requirements/analyze', {'text': BLE_TEXT}, 'Mock: AI_INFERRED invented numeric (500 mAh) with no source')
inv = [r for r in d.get('requirements', []) if r['content']['title'] == 'Battery capacity 500 mAh'] if s == 200 else []
save('api/mock_invented_numeric.json', inv)
case('AI-015', 2, 'Requirements', 'Invented AI_INFERRED numeric requirement (no source excerpt) handling',
     'FAIL' if inv and inv[0].get('review_status') != 'APPROVED' else ('PASS' if s == 502 else 'FAIL'),
     last_api_id(), 'Unsupported invented numeric value is rejected or clearly flagged as unsupported',
     {'http': s, 'saved': bool(inv), 'record': {k: inv[0].get(k) for k in ('origin', 'review_status', 'confidence', 'source_text')} if inv else None}, category='Mocked AI')
configure('qa2-mock-echo-key'); s, d = call('POST', f'/api/projects/{mid}/requirements/analyze', {'text': BLE_TEXT}, 'Mock: provider echoes credential in structured output')
check('SEC-004', 1, 'Security', 'Credential echoed by provider is never returned/saved', s == 502 and KEY not in json.dumps(d), '502; key absent', {'status': s, 'code': err(d)}, category='Security')
errors = [('qa2-mock-quota', 'PROVIDER_INSUFFICIENT_QUOTA', 'BUG002-1', 'BUG-002: insufficient_quota reported as quota (not rate limit)'),
          ('qa2-mock-credit', 'PROVIDER_INSUFFICIENT_QUOTA', 'BUG002-2', 'BUG-002: credit_balance_exhausted reported as quota'),
          ('qa2-mock-rate', 'PROVIDER_RATE_LIMITED', 'BUG002-3', 'BUG-002: transient 429 still reported as rate limit'),
          ('qa2-mock-auth', 'PROVIDER_AUTHENTICATION', 'AI-016', 'Authentication failure categorized'),
          ('qa2-mock-model', 'PROVIDER_UNSUPPORTED_MODEL', 'AI-017', 'Unavailable model categorized'),
          ('qa2-mock-500', 'PROVIDER_ERROR', 'AI-018', 'Upstream 500 categorized generically')]
for model, code, cid, title in errors:
    configure(model); s, d = call('POST', '/api/ai/test', purpose='Mock error: ' + model)
    txt = json.dumps(d)
    check(cid, 1, 'AI errors', title + ' and upstream message not leaked', err(d) == code and 'SECRET-UPSTREAM' not in txt and 'internal.example' not in txt, code, {'status': s, 'body': d}, category='Mocked AI')
s, u = call('GET', '/api/ai/usage', purpose='Usage after failure')
check('BUG005-3', 1, 'AI telemetry', 'BUG-005: failed request recorded as FAILED with null usage', u and u['request_status'] == 'FAILED' and u['usage'] is None, 'FAILED/null', u, category='Mocked AI')
configure('qa2-mock-timeout'); t = time.time(); s, d = call('POST', '/api/ai/test', purpose='Mock timeout (35 s upstream delay)', timeout=90)
check('AI-019', 1, 'AI errors', 'Upstream timeout surfaces PROVIDER_TIMEOUT within ~30 s', err(d) == 'PROVIDER_TIMEOUT' and time.time() - t < 40, '504 PROVIDER_TIMEOUT', {'status': s, 'elapsed_s': round(time.time() - t, 1), 'body': d}, category='Mocked AI')
# concurrency: a second probe during an in-flight probe must be refused
res = {}
th = threading.Thread(target=lambda: res.setdefault('a', call('POST', '/api/ai/test', purpose='Concurrency holder (timeout model)', timeout=90))); th.start(); time.sleep(1.5)
s, d = call('POST', '/api/ai/test', purpose='Concurrent second probe')
th.join()
check('AI-020', 1, 'AI errors', 'Concurrent connection test refused (TEST_IN_PROGRESS); no queueing/retry', s == 429 and err(d) == 'TEST_IN_PROGRESS', '429', d, category='Mocked AI')
configure('qa2-mock-nousage'); call('POST', '/api/ai/test', purpose='Mock success without usage block'); s, u = call('GET', '/api/ai/usage', purpose='Usage when provider omits usage')
check('BUG005-4', 1, 'AI telemetry', 'BUG-005: absent provider usage shown as null, not zero', u and u['request_status'] == 'SUCCEEDED' and u['usage'] is None, 'SUCCEEDED/null', u, category='Mocked AI')
s, d = configure('qa2-mock-ok', mode='JSON_OBJECT')
check('AI-021', 1, 'AI provider', 'JSON_OBJECT structured mode accepted', s == 200, '200', d, category='Mocked AI')
for base, cid, title in (('http://example.com/v1', 'SEC-005', 'Plain HTTP to non-loopback host rejected'), ('https://user:pw@example.com/v1', 'SEC-006', 'Base URL with embedded credentials rejected'), ('https://example.com/v1?x=1', 'SEC-007', 'Base URL with query rejected')):
    s, d = configure('m', base=base)
    check(cid, 1, 'Security', title, s == 400, '400 INVALID_PROVIDER_CONFIG', d, category='Security')
s, d = configure('m', kind='OPENROUTER', key='', base='https://openrouter.ai/api/v1')
check('AI-022', 1, 'AI provider', 'OpenRouter without key rejected before any network call', s == 400, '400', d, category='Mocked AI')
s, d = configure('qa2-mock-ok', kind='OLLAMA', key='')
check('AI-023', 1, 'AI provider', 'Ollama/loopback provider accepted without key', s == 200 and d['has_api_key'] is False, '200', d, category='Mocked AI')
s, d = call('GET', '/api/ai/config', purpose='Final config view')
check('SEC-008', 1, 'Security', 'Config view never contains the credential', KEY not in json.dumps(d), 'absent', d, category='Security')
log = (ROOT / 'QA2/runs/2026-11-08/api/mock_provider_requests.jsonl').read_text().splitlines()
save('api/mock_request_summary.json', {'requests_received_by_mock': len(log), 'paid_requests': 0, 'note': 'Loopback mock only. No external AI provider was contacted.'})
print('mock requests', len(log))
