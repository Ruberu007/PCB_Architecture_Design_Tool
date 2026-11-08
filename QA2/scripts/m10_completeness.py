"""QA2 M10 hardware completeness on the real QA2 project."""
from qa2_api import *
import collections
P = load('environment/main_project.json', {})['id']; pre = f'/api/projects/{P}'
def cw():
    s, w = call('GET', pre + '/completeness/workspace', purpose='Completeness workspace'); return w
def cm(path, inp):
    w = cw(); return call('POST', f'{pre}/completeness/{path}', {'input': inp, 'actor': 'QA2 engineer', 'expected_fingerprint': w['fingerprint'], 'expected_review_stamp': w['review_stamp']}, 'Completeness ' + path)
w = cw(); check('M10-001', 10, 'Completeness', 'Completeness prerequisites met after M9 baseline', w.get('prerequisite_met') is True, 'true', w.get('prerequisite_message'))
s, d = call('POST', pre + '/completeness/analyze', {'expected_fingerprint': w['fingerprint'], 'affected_only': False}, 'Deterministic completeness analysis')
w = cw(); save('engineering/completeness_workspace.json', w)
F = w['findings']; fn = w['functions']
print('metrics', w.get('metrics'))
cats = collections.Counter((f.get('category'), f.get('finding_type') or f.get('kind'), f.get('determination') or f.get('status')) for f in F)
print('finding categories', cats.most_common(30))
print('functions', [(x.get('name') or x.get('function'), x.get('status') or x.get('determination')) for x in fn][:40])
check('M10-002', 10, 'Completeness', 'Analysis completes and derives required hardware functions', s in (200, 201) and w['runs'][0]['status'] == 'COMPLETED' and len(fn) > 1, 'COMPLETED; functions>1', {'functions': len(fn), 'findings': len(F)})
txt = json.dumps(F).lower()
for cid, word, title in (('M10-003', 'protect', 'Battery protection gap identified'), ('M10-004', 'antenna', 'RF/antenna implementation gap identified'), ('M10-005', 'debug', 'Programming/debug dependency gap identified'), ('M10-006', 'usb', 'USB-C input/charging dependency identified'), ('M10-007', 'sensor', 'Sensor (temperature/humidity) hardware missing identified')):
    check(cid, 10, 'Completeness', title, word in txt, f'finding mentions "{word}"', [ (f.get('title') or f.get('summary') or '')[:120] for f in F if word in json.dumps(f).lower()][:3])
m = w.get('metrics', {})
check('M10-008', 10, 'Completeness', 'Missing hardware distinguished from missing evidence (separate metrics)', isinstance(m, dict) and any('missing' in k for k in m) and any('evidence' in k or 'unverified' in k or 'investigat' in k for k in m), 'distinct counters', m)
run_id = w['runs'][0]['id']
s, d = cm('approve', {'run_id': run_id, 'rationale': 'premature', 'acknowledged': True})
check('M10-009', 10, 'Completeness', 'Premature completeness approval refused', s >= 400, '4xx', {'status': s, 'body': str(d)[:200]})
s, d = cm(f'findings/{F[0]["id"]}/resolution', {'action': 'ADD_ENGINEERING_EVIDENCE', 'required_function': 'QA2 review', 'proposed_action': 'Add missing hardware / evidence before schematic', 'implementation_options': ['Engineer to select'], 'verification_requirements': ['M9 electrical compatibility']})
check('M10-010', 10, 'Completeness', 'Resolution plan recorded (RESOLUTION_PROPOSED)', s in (200, 201) and cw()['findings'][0].get('resolution_status') == 'RESOLUTION_PROPOSED', 'RESOLUTION_PROPOSED', str(d)[:200])
for f in F:
    cm(f'findings/{f["id"]}/review', {'decision': 'CONFIRMED_BY_ENGINEER', 'rationale': 'QA2 reviewed; unresolved', 'evidence_ids': [], 'accept_risk': True, 'known_risk': 'Hardware incomplete; not verified', 'corrective_action': 'Complete hardware and manufacturer verification'})
s, d = cm('approve', {'run_id': run_id, 'rationale': 'QA2 completeness assessment with explicit exceptions', 'acknowledged': True})
w = cw(); save('engineering/completeness_workspace_final.json', w)
check('M10-011', 10, 'Completeness', 'Assessment approved only as APPROVED_WITH_EXCEPTIONS', s in (200, 201) and w['baselines'][0].get('approval_status') == 'APPROVED_WITH_EXCEPTIONS', 'APPROVED_WITH_EXCEPTIONS', {'status': s, 'baseline': w['baselines'][0].get('approval_status') if w.get('baselines') else None})
s, d = call('POST', pre + '/completeness/analyze-ai', None, 'AI completeness advice (no provider)')
case('M10-012', 10, 'Completeness', 'AI completeness advisory', 'BLOCKED', last_api_id(), 'advisory', 'No AI provider. ' + str(d)[:150])
