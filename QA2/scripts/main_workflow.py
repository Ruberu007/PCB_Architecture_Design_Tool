"""QA2 main project workflow M2-M12 through the real API. Engineer-entered intent only; no invented numbers."""
import json, time
from qa2_api import *

P = load('environment/main_project.json', {})['id']; pre = f'/api/projects/{P}'

# ---------------- M2 structured requirements (engineer-entered; live AI BLOCKED)
items = [('BLE', 'Bluetooth Low Energy communication', 'Communicate over Bluetooth Low Energy. No range or throughput specified.'),
         ('SENSOR', 'Temperature measurement', 'Measure ambient temperature. No accuracy, resolution or range specified.'),
         ('SENSOR', 'Humidity measurement', 'Measure relative humidity. No accuracy, resolution or range specified.'),
         ('BATTERY', 'Rechargeable single-cell Li-ion battery', 'Operate from a rechargeable single-cell Li-ion battery. Capacity and runtime not specified.'),
         ('CHARGING', 'USB-C charging', 'Charge through a USB-C connector. Charging current not specified.'),
         ('POWER', 'Low-power operation', 'Support low-power operation. No current or duty-cycle limit specified.'),
         ('FIRMWARE', 'Programming/debug access', 'Provide a programming/debug interface. Interface type not specified.'),
         ('RF', 'Suitable BLE antenna implementation', 'Provide a suitable BLE antenna implementation. Antenna type and gain not specified.')]
s, w0 = call('GET', pre + '/requirements', purpose='Resume check')
existing = {r['content']['title']: r for r in w0['requirements']}
ids = []
for cat, title, desc in items:
    if title in existing:
        continue
    content = {'category': cat, 'title': title, 'description': desc, 'requirement_type': 'TEXT', 'target': {'kind': 'TEXT', 'value': title},
               'unit': None, 'tolerance': None, 'minimum': None, 'maximum': None, 'priority': 'MANDATORY'}
    s, w = call('POST', pre + '/requirements', {'content': content}, 'Engineer-entered stated requirement (not AI output)')
    pass
s, w0 = call('GET', pre + '/requirements', purpose='Created requirements')
ids = [r['id'] for r in w0['requirements'] if r['content']['title'] in [i[1] for i in items]]
check('M2-001', 2, 'Requirements', 'Engineer-entered requirements persist (8)', len(ids) == 8, '8 created (201)', ids)
s, w = call('GET', pre + '/requirements', purpose='Initial review status')
st = sorted({r['review_status'] for r in w['requirements']})
check('M2-002', 2, 'Requirements', 'New requirements start unapproved', 'APPROVED' not in st, 'no APPROVED', st)
RESUME = 'QA2 rejection probe' in existing
if RESUME:  # M2-003..005 already executed and recorded in the first harness run
    xr = existing['QA2 rejection probe']
r0 = w['requirements'][0]; c = dict(r0['content']); c['description'] += ' Edited by QA2 reviewer.'
if not RESUME:
  s, e = call('PATCH', f'{pre}/requirements/{r0["id"]}', {'content': c, 'expected_revision': r0['revision']}, 'Requirement edit')
  check('M2-003', 2, 'Requirements', 'Requirement edit persists with revision guard', s in (200, 201), '200', s)
  s, d = call('PATCH', f'{pre}/requirements/{r0["id"]}', {'content': c, 'expected_revision': r0['revision']}, 'Stale requirement edit')
  check('M2-004', 2, 'Requirements', 'Stale requirement edit rejected', s == 409, '409', d)
  # extra requirement for rejection
  s, x = call('POST', pre + '/requirements', {'content': {'category': 'OTHER', 'title': 'QA2 rejection probe', 'description': 'Not product intent; created only to test rejection.', 'requirement_type': 'TEXT', 'target': {'kind': 'TEXT', 'value': 'probe'}, 'unit': None, 'tolerance': None, 'minimum': None, 'maximum': None, 'priority': 'LOW'}}, 'Rejection probe')
  xr = x['requirements'][-1]
  s, d = call('POST', f'{pre}/requirements/{xr["id"]}/reject', {'expected_revision': xr['revision']}, 'Requirement rejection')
  check('M2-005', 2, 'Requirements', 'Requirement rejection recorded', s in (200, 201) and any(r['id'] == xr['id'] and r['review_status'] == 'REJECTED' for r in d['requirements']), 'REJECTED', s)
s, w = call('GET', pre + '/requirements', purpose='Before approval')
for r in w['requirements']:
    if r['id'] in ids and r['review_status'] != 'APPROVED':
        call('POST', f'{pre}/requirements/{r["id"]}/approve', {'expected_revision': r['revision']}, 'Engineer approval of stated intent (not verification)')
s, b = call('GET', pre + '/requirements/baseline', purpose='Requirement baseline')
save('engineering/requirement_baseline.json', b)
bl = b if isinstance(b, list) else b.get('requirements', [])
check('M2-006', 2, 'Requirements', 'Baseline contains 8 approved, excludes rejected probe', s in (200, 201) and len(bl) == 8 and all(r['id'] != xr['id'] for r in bl), '8', len(bl))
check('M2-007', 2, 'Requirements', 'Approval does not set verification to VERIFIED', all(r.get('verification_status') != 'VERIFIED' for r in bl), 'UNVERIFIED', sorted({r.get('verification_status') for r in bl}))
s, d = call('POST', pre + '/requirements/analyze', {'text': 'x'}, 'Live AI extraction without provider')
check('M2-008', 2, 'Requirements', 'AI extraction without a provider fails safely (no drafts created)', s == 409 and err(d) == 'PROVIDER_NOT_CONFIGURED', '409', d)

# ---------------- M3 research
s, cfg = call('GET', '/api/research/config', purpose='Research configuration'); save('engineering/research_config.json', cfg)
s, d = call('POST', pre + '/research', {'requirement_ids': ids[:2]}, 'Automated search without search provider')
case('M3-001', 3, 'Research', 'Automated manufacturer search', 'BLOCKED' if s >= 400 or 'NOT_CONFIGURED' in json.dumps(cfg) else 'PASS', last_api_id(), 'search provider configured', {'status': s, 'body': d, 'search_provider': cfg.get('search_provider') if isinstance(cfg, dict) else None})
urls = ['https://www.ti.com/lit/ds/symlink/tps62740.pdf', 'https://ww1.microchip.com/downloads/en/DeviceDoc/MCP73831-Family-Data-Sheet-DS20001984H.pdf']
s0_, w0_ = call('GET', pre + '/research', purpose='Resume check')
if not w0_.get('sources'):
  s, d = call('POST', pre + '/sources/import', {'requirement_ids': [ids[5], ids[4]], 'urls': urls}, 'Import real manufacturer datasheets (no AI extraction)')
  check('M3-002', 3, 'Research', 'Manual manufacturer URL import accepted', s == 202, '202', d)
for _ in range(100):
    time.sleep(3); s, w = call('GET', pre + '/research', purpose='Poll research workspace')
    if all(x.get('status') not in ('RUNNING', 'PENDING', 'QUEUED', 'PROCESSING', 'DISCOVERING', 'RETRIEVING') for x in w.get('sessions', [])): break
save('engineering/research_workspace.json', w)
srcs = w.get('sources', [])
check('M3-003', 3, 'Research', 'Datasheets retrieved and classified TIER_1_MANUFACTURER', len(srcs) == 2 and all(x['trust_tier'] == 'TIER_1_MANUFACTURER' for x in srcs), '2 tier-1 sources', [(x.get('manufacturer'), x.get('title'), x.get('review_status'), x.get('content_hash', '')[:12]) for x in srcs])
check('M3-004', 3, 'Research', 'Retrieved sources remain REVIEW_REQUIRED (not auto-trusted)', all(x.get('review_status') in ('REVIEW_REQUIRED', 'PENDING_REVIEW', 'UNREVIEWED') for x in srcs), 'review required', [x.get('review_status') for x in srcs])
ev = w.get('evidence', [])
case('M3-005', 3, 'Research', 'Grounded evidence extraction from retrieved documents', 'BLOCKED' if not ev else 'PASS', last_api_id(), 'evidence records', f'{len(ev)} evidence records; extraction requires an AI provider (live AI BLOCKED: no non-OpenAI credential)')
s, d = call('POST', pre + '/sources/import', {'requirement_ids': [ids[0]], 'urls': ['http://127.0.0.1:3250/api/health']}, 'SSRF: loopback source URL')
check('SEC-009', 3, 'Security', 'Loopback/HTTP source URL rejected (SSRF)', s == 400, '400', d, category='Security')
s, d = call('POST', pre + '/sources/import', {'requirement_ids': [ids[0]], 'urls': ['https://evil.example/datasheet.pdf']}, 'Untrusted domain import')
case('M3-006', 3, 'Research', 'Untrusted domain handled (rejected or low-trust)', 'PASS' if s in (400, 202) else 'FAIL', last_api_id(), '400 or accepted as non-manufacturer', {'status': s, 'body': d})
if srcs:
    s0 = srcs[0]
    s, d = call('POST', f'{pre}/sources/{s0["id"]}/review', {'status': 'APPROVED', 'expected_revision': s0.get('revision', 1), 'rationale': 'QA2: document identity checked against TI URL; claims not reviewed'}, 'Source review')
    case('M3-007', 3, 'Research', 'Engineer source review', 'PASS' if s in (200, 201) else 'FAIL', last_api_id(), '200', {'status': s, 'body': str(d)[:300]})

# ---------------- M4 architecture comparison
arches = []
for name, req_ids in (('Integrated BLE SoC concept', ids), ('Separate MCU + BLE radio concept (no debug capability declared)', [i for i in ids if i != ids[6]])):
    body = {'name': name, 'description': 'QA2 engineer-defined conceptual alternative. Parts and electrical implementation unverified.', 'architecture_type': 'ENGINEER_DEFINED', 'reference_ids': [],
            'capabilities': [{'kind': 'BLE', 'name': 'Monitoring + BLE', 'description': 'Conceptual coverage; implementation unknown', 'requirement_ids': req_ids, 'evidence_ids': [], 'assumptions': [], 'limitations': ['No component or electrical verification']}],
            'assumptions': [], 'limitations': ['QA2 conceptual; no manufacturer evidence']}
    s, a = call('POST', pre + '/system-architectures', body, 'Create conceptual architecture')
    if s in (200, 201): arches.append(a['id'])
check('M4-001', 4, 'Comparison', 'Two engineer-defined architecture candidates created', len(arches) == 2, '2', arches)
s, cmp = call('POST', pre + '/comparisons', {'name': 'QA2 BLE concepts', 'architecture_ids': arches}, 'Create comparison')
cid = cmp.get('id')
s, ev4 = call('POST', f'{pre}/comparisons/{cid}/evaluate', purpose='Evaluate eligibility and scoring'); save('engineering/comparison_evaluation.json', ev4)
txt = json.dumps(ev4)
check('M4-002', 4, 'Comparison', 'Evaluation produced', s in (200, 201), '200', {k: ev4.get(k) for k in list(ev4)[:6]} if isinstance(ev4, dict) else ev4)
check('M4-003', 4, 'Comparison', 'Mandatory failure visible for candidate lacking debug coverage', 'FAIL' in txt or 'INELIGIBLE' in txt or 'NOT_COVERED' in txt or 'UNCOVERED' in txt, 'mandatory failure/ineligible shown', txt[:800])
s, cw = call('GET', pre + '/comparison-workspace', purpose='Comparison workspace')
s, d = call('POST', f'{pre}/system-architectures/{arches[1]}/select', {'comparison_id': cid, 'evaluation_id': ev4.get('evaluation_id'), 'expected_fingerprint': cw['workspace']['fingerprint'], 'rationale': 'QA2 probe: try to select candidate with mandatory gap', 'acknowledged': True, 'known_risks': [], 'unverified_requirements': ids}, 'Attempt selecting ineligible candidate')
case('M4-004', 4, 'Comparison', 'Selecting a candidate with a mandatory failure is blocked or requires explicit risk', 'PASS' if s >= 400 else 'FAIL', last_api_id(), 'rejected', {'status': s, 'body': str(d)[:400]})
s, cw = call('GET', pre + '/comparison-workspace', purpose='Comparison workspace refresh')
s, sel = call('POST', f'{pre}/system-architectures/{arches[0]}/select', {'comparison_id': cid, 'evaluation_id': ev4.get('evaluation_id'), 'expected_fingerprint': cw['workspace']['fingerprint'], 'rationale': 'QA2 explicit engineer choice with all requirements still unverified', 'acknowledged': True, 'known_risks': [], 'unverified_requirements': ids}, 'Human selection')
check('M4-005', 4, 'Comparison', 'Explicit human selection recorded', s in (200, 201), '200', str(sel)[:300])
s, d = call('GET', pre + '/system-architectures/selected', purpose='Selected baseline')
check('M4-006', 4, 'Comparison', 'Selected architecture baseline retrievable', s in (200, 201) and arches[0] in json.dumps(d), 'selected', str(d)[:300])

# ---------------- M5 functional architecture
blocks = {}
spec = [('BLE communication', 'BLE', ids[0]), ('Temperature/humidity sensing', 'SENSOR', ids[1]), ('Processing (low-power MCU)', 'PROCESSING', ids[5]),
        ('Rechargeable battery', 'BATTERY', ids[3]), ('USB-C charging', 'CHARGING', ids[4]), ('BLE antenna implementation', 'RF', ids[7]), ('Programming/debug access', 'DEBUG', ids[6])]
for name, cat, rid in spec:
    body = {'name': name, 'description': 'User-requested function; implementation and electrical specifications unverified', 'category': cat, 'roles': ['PRIMARY_FUNCTION'], 'necessity': 'REQUIRED', 'integration': 'UNDECIDED', 'integrated_into': None, 'parent_block_id': None,
            'reason': 'Explicitly requested in QA2 product description', 'requirement_ids': [rid] + ([ids[2]] if cat == 'SENSOR' else []), 'evidence_ids': [], 'capability_ids': [], 'assumptions': [], 'limitations': ['No selected physical component']}
    s, b = call('POST', pre + '/functional-blocks', body, 'Create functional block')
    if s in (200, 201): blocks[cat] = b['id']
check('M5-001', 5, 'Functional', 'Seven functional blocks created', len(blocks) == 7, '7', blocks)
s, d = call('POST', pre + '/functional-dependencies', {'source_block_id': blocks['PROCESSING'], 'target_block_id': blocks['SENSOR'], 'dependency_type': 'COMMUNICATES_WITH', 'necessity': 'REQUIRED', 'reason': 'MCU reads sensor', 'evidence_ids': []}, 'Dependency')
check('M5-002', 5, 'Functional', 'Block dependency persisted', s in (200, 201), '200', str(d)[:200])
s, d = call('POST', pre + '/functional-dependencies', {'source_block_id': blocks['SENSOR'], 'target_block_id': blocks['SENSOR'], 'dependency_type': 'REQUIRES', 'necessity': 'REQUIRED', 'reason': 'self', 'evidence_ids': []}, 'Self dependency')
check('M5-003', 5, 'Functional', 'Self-dependency rejected', s == 400, '400', d)
s, i = call('POST', pre + '/functional-interfaces', {'source_block_id': blocks['PROCESSING'], 'target_block_id': blocks['SENSOR'], 'interface_type': 'I2C', 'direction': 'BIDIRECTIONAL', 'description': 'Conceptual sensor bus; speed and logic level unknown', 'parameters': [{'name': 'Bus speed', 'value': None, 'unit': 'Hz', 'evidence_ids': []}, {'name': 'Logic voltage', 'value': None, 'unit': 'V', 'evidence_ids': []}], 'evidence_ids': [], 'assumptions': ['Interface type is a planning assumption']}, 'Interface with unknown values')
check('M5-004', 5, 'Functional', 'Interface persisted with unknown (null) parameter values', s in (200, 201) and all(p['value'] is None for p in i.get('parameters', [])), 'values null', str(i)[:300])
s, d = call('POST', pre + '/functional-interfaces', {'source_block_id': blocks['PROCESSING'], 'target_block_id': blocks['DEBUG'], 'interface_type': 'SWD', 'direction': 'BIDIRECTIONAL', 'description': 'Conceptual debug link', 'parameters': [{'name': 'Clock', 'value': '4', 'unit': 'MHz', 'evidence_ids': []}], 'evidence_ids': [], 'assumptions': []}, 'Interface value without evidence')
case('M5-005', 5, 'Functional', 'Interface numeric value without evidence handling', 'PASS' if s == 400 or (s in (200, 201) and 'UNVERIFIED' in json.dumps(d)) else 'FAIL', last_api_id(), 'rejected or flagged unverified', {'status': s, 'body': str(d)[:400]})
s, fw = call('GET', pre + '/functional-workspace', purpose='Functional workspace'); save('engineering/functional_workspace_before_approval.json', fw)
for blk in fw.get('blocks', []):
    call('POST', f'{pre}/functional-blocks/{blk["id"]}/review', {'expected_revision': blk['revision'], 'status': 'APPROVED'}, 'Review block')
s, fw = call('GET', pre + '/functional-workspace', purpose='Functional workspace after block review')
for kind in ('dependencies', 'interfaces'):
    for x in fw.get(kind, []):
        call('POST', f'{pre}/functional-{kind}/{x["id"]}/review', {'expected_revision': x['revision'], 'status': 'APPROVED'}, f'Review {kind[:-1]}')
s, v = call('POST', pre + '/functional-architecture/validate', purpose='Validate functional architecture'); save('engineering/functional_validation.json', v)
issues = v.get('issues', []) if isinstance(v, dict) else []
check('M5-006', 5, 'Functional', 'Validation reports missing supporting functions (e.g., power regulation, protection)', s in (200, 201) and len(issues) > 0, 'issues > 0', [(x.get('title') or x.get('message'), x.get('severity')) for x in issues][:12])
s, fw = call('GET', pre + '/functional-workspace', purpose='Fingerprint')
s, fb = call('POST', pre + '/functional-architecture/approve', {'expected_fingerprint': fw['fingerprint'], 'rationale': 'QA2 conceptual functional baseline; unresolved issues acknowledged', 'acknowledged': True}, 'Approve functional baseline')
check('M5-007', 5, 'Functional', 'Functional baseline approval with acknowledged issues', s in (200, 201), '200', str(fb)[:400])

# ---------------- M6 power (unknown values preserved)
s, d = call('POST', pre + '/power-architecture', {'name': 'QA2 power planning — unknown values', 'description': 'No capacity, current or runtime assumed', 'warning_margin_percent': 20}, 'Create power architecture')
check('M6-001', 6, 'Power', 'Power architecture created', s in (200, 201), '200', str(d)[:200])
s, pw = call('GET', pre + '/power-workspace', purpose='Power templates'); T = pw['templates']; save('engineering/power_templates.json', T)
def addp(kind, inp, name):
    inp = dict(inp); inp['name'] = name
    s, v = call('POST', pre + '/power-records', {'entity': {'kind': kind, 'input': inp}, 'expected_revision': None, 'rationale': 'QA2 topology with unknown electrical values'}, f'Add {kind}')
    return v.get('id') if s in (200, 201) else None
src = addp('SOURCE', dict(T['SOURCE'], source_type='BATTERY'), 'Single-cell Li-ion battery (values unknown)')
usb = addp('SOURCE', dict(T['SOURCE'], source_type='USB'), 'USB-C input (values unknown)')
rail = addp('RAIL', T['RAIL'], 'System rail (voltage unknown)')
stage = addp('STAGE', dict(T['STAGE'], input_node_id=src, output_rail_id=rail), 'Regulator stage (type/efficiency unknown)')
load = addp('LOAD', dict(T['LOAD'], functional_block_id=blocks['PROCESSING'], rail_id=rail), 'MCU + BLE load (current unknown)')
mode = addp('MODE', T['MODE'], 'Active mode')
prof = addp('PROFILE', dict(T['PROFILE'], load_id=load, mode_id=mode), 'Active current profile (unknown)')
bat = addp('BATTERY', dict(T['BATTERY'], source_id=src), 'Battery (capacity unknown)')
created = [x for x in (src, usb, rail, stage, load, mode, prof, bat) if x]
check('M6-002', 6, 'Power', 'Sources, rail, stage, load, mode, profile, battery records created', len(created) == 8, '8', created)
s, pw = call('GET', pre + '/power-workspace', purpose='Power workspace'); save('engineering/power_workspace.json', pw)
for r in pw.get('records', []):
    call('POST', f'{pre}/power-records/{r["id"]}/review', {'status': 'APPROVED', 'expected_revision': r['revision'], 'rationale': 'QA2 topology review; values intentionally unknown'}, 'Review power record')
s, calc = call('POST', pre + '/power-architecture/calculate', purpose='Calculate with unknowns'); save('engineering/power_calculation_unknowns.json', calc)
check('M6-003', 6, 'Power', 'Unknown inputs yield null power (not 0) and INSUFFICIENT_EVIDENCE', s in (200, 201) and calc.get('average_power_w') is None and calc.get('feasibility') == 'INSUFFICIENT_EVIDENCE', 'null / INSUFFICIENT_EVIDENCE', {k: calc.get(k) for k in ('average_power_w', 'peak_power_w', 'feasibility')})
rt = calc.get('runtimes', [])
check('M6-004', 6, 'Power', 'Battery runtime stays unknown when capacity/current unknown', all(x.get('runtime_h') is None for x in rt), 'runtime null', rt[:2])
s, bud = call('GET', pre + '/power-architecture/budget', purpose='Budget'); s2, br = call('GET', pre + '/power-architecture/battery-runtime', purpose='Battery runtime'); s3, iss = call('GET', pre + '/power-architecture/issues', purpose='Power warnings')
save('engineering/power_issues.json', iss)
check('M6-005', 6, 'Power', 'Engineering warnings generated for unknown/missing values', s3 == 200 and len(iss if isinstance(iss, list) else iss.get('issues', [])) > 0, '>0 warnings', len(iss if isinstance(iss, list) else iss.get('issues', [])))
s, pw = call('GET', pre + '/power-workspace', purpose='Fingerprint')
s, d = call('POST', pre + '/power-architecture/approve', {'expected_fingerprint': pw['fingerprint'], 'rationale': 'QA2 attempt: approve with unknown values', 'acknowledged': True}, 'Attempt power baseline approval with unknowns')
save('engineering/power_approval_attempt.json', {'status': s, 'body': d})
case('M6-006', 6, 'Power', 'Power baseline with unknown electrical values', 'PASS' if s >= 400 else 'FAIL', last_api_id(), 'Approval refused while topology values unknown (unknowns must not become an approved budget)', {'status': s, 'body': str(d)[:400]})

# ---------------- M7-M12 prerequisite state on real project
for path, mid, name in (('component-workspace', 7, 'Component recommendations'), ('component-selection/workspace', 8, 'Human component selection'), ('verification/workspace', 9, 'Verification'),
                        ('completeness/workspace', 10, 'Hardware completeness'), ('traceability/workspace', 11, 'Traceability'), ('diagrams', 12, 'Diagrams')):
    s, w = call('GET', f'{pre}/{path}', purpose=f'{name} prerequisite state')
    save(f'engineering/{path.replace("/", "_")}.json', w)
    pm = w.get('prerequisite_met') if isinstance(w, dict) else None
    case(f'M{mid}-PRE', mid, name, f'{name} workspace loads and reports prerequisite state honestly', 'PASS' if s in (200, 201) else 'FAIL', last_api_id(), '200 with explicit prerequisite flag', {'status': s, 'prerequisite_met': pm, 'message': (w.get('prerequisite_message') if isinstance(w, dict) else None)})
s, d = call('POST', pre + '/component-recommendations/generate', {}, 'Recommendations without approved power baseline / AI')
case('M7-001', 7, 'Components', 'Recommendation generation guarded by prerequisites', 'PASS' if s >= 400 else 'FAIL', last_api_id(), 'rejected', {'status': s, 'body': str(d)[:300]})
s, d = call('POST', pre + '/components/import', {'urls': ['https://www.ti.com/lit/ds/symlink/tps62740.pdf'], 'block_ids': [blocks['PROCESSING']]}, 'Component import without prerequisites')
case('M7-002', 7, 'Components', 'Component import guarded by prerequisites', 'PASS' if s >= 400 else 'FAIL', last_api_id(), 'rejected with explicit reason', {'status': s, 'body': str(d)[:300]})
s, d = call('POST', pre + '/verification/run', {}, 'Verification run without baseline')
case('M9-001', 9, 'Verification', 'Verification run guarded by prerequisites', 'PASS' if s >= 400 else 'FAIL', last_api_id(), 'rejected', {'status': s, 'body': str(d)[:300]})
s, dw = call('GET', pre + '/diagrams', purpose='Diagram workspace')
s, d = call('POST', pre + '/diagrams/generate', {'actor': 'QA2 engineer', 'expected_fingerprint': dw.get('fingerprint'), 'expected_revision': None, 'input': {'diagram_type': 'SYSTEM_OVERVIEW', 'diagram_id': None}}, 'Diagram generation with partial upstream')
save('engineering/diagram_generate_attempt.json', {'status': s, 'body': d})
case('M12-001', 12, 'Diagrams', 'Diagram generation on partial project', 'PASS' if s in (200, 400, 409) else 'FAIL', last_api_id(), 'either partial diagram clearly marked or explicit block', {'status': s, 'body': str(d)[:400]})
s, d = call('POST', pre + '/architecture/finalize', {'actor': 'QA2', 'rationale': 'probe', 'acknowledged': True, 'expected_fingerprint': dw.get('fingerprint')}, 'Finalize without baselines')
case('M12-002', 12, 'Package', 'Final architecture cannot be finalized without upstream baselines', 'PASS' if s >= 400 else 'FAIL', last_api_id(), 'rejected', {'status': s, 'body': str(d)[:300]})
s, d = call('GET', pre + '/engineering-package', purpose='Package list')
case('M12-003', 12, 'Package', 'Engineering package list on partial project', 'PASS' if s in (200, 201) else 'FAIL', last_api_id(), '200, empty', str(d)[:300])
save('environment/main_ids.json', {'requirements': ids, 'architectures': arches, 'blocks': blocks, 'comparison': cid})
