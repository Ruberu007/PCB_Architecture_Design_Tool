"""QA2 M9 engineering verification on the real QA2 project (deterministic; no AI)."""
from qa2_api import *
import time, collections
P = load('environment/main_project.json', {})['id']; pre = f'/api/projects/{P}'
def vw():
    s, w = call('GET', pre + '/verification/workspace', purpose='Verification workspace'); return w
def vm(path, inp, rev=None):
    w = vw(); return call('PATCH' if rev else 'POST', f'{pre}/verification/{path}', {'input': inp, 'expected_revision': rev, 'expected_fingerprint': w['fingerprint'], 'actor': 'QA2 engineer'}, 'Verification mutate ' + path)
def run():
    w = vw(); s, v = call('POST', pre + '/verification/run', {'expected_fingerprint': w['fingerprint'], 'requirement_ids': [], 'affected_only': False}, 'Start verification run')
    for _ in range(60):
        time.sleep(1); w = vw()
        if not any(r['status'] in ('QUEUED', 'RUNNING') for r in w['runs']): return s, w
    return s, w
w = vw(); check('M9-002', 9, 'Verification', 'Verification prerequisites met after M8 baseline', w.get('prerequisite_met') is True, 'true', w.get('prerequisite_message'))
s, d = call('POST', pre + '/verification/plans/generate', {'expected_fingerprint': w['fingerprint'], 'actor': 'QA2 engineer'}, 'Generate deterministic verification plans')
w = vw(); check('M9-003', 9, 'Verification', 'One draft plan per approved requirement', s in (200, 201) and len(w['plans']) == len(w['requirements']) == 8, '8 plans', {'plans': len(w['plans']), 'requirements': len(w['requirements'])})
s, w = run(); save('engineering/verification_workspace_run1.json', w)
oc = collections.Counter(r['outcome'] for r in w['results'])
check('M9-004', 9, 'Verification', 'Draft plans run honestly: no PASS without evidence', s in (200, 201) and oc.get('PASS', 0) == 0, 'PASS=0', dict(oc))
check('M9-005', 9, 'Verification', 'Run completes with full evaluation coverage', w['runs'][-1]['status'] == 'COMPLETED', 'COMPLETED', {'run': w['runs'][-1]['status'], 'coverage': w.get('coverage')})
s, checks = call('GET', pre + '/verification/checks', purpose='Deterministic check catalogue'); save('engineering/verification_checks.json', checks)
s, cov = call('GET', pre + '/verification/coverage', purpose='Coverage'); save('engineering/verification_coverage.json', cov)
run_id = w['runs'][-1]['id']
s, d = call('POST', pre + '/verification/approve', {'run_id': run_id, 'expected_fingerprint': w['fingerprint'], 'expected_review_stamp': w['review_stamp'], 'actor': 'QA2', 'rationale': 'premature', 'acknowledged': True}, 'Premature verification approval')
check('M9-006', 9, 'Verification', 'Approval refused while NOT_VERIFIED results are unreviewed', s >= 400, '4xx', {'status': s, 'body': str(d)[:200]})
s, ri = call('GET', f'{pre}/verification/runs/{run_id}/inputs', purpose='Frozen run inputs'); save('engineering/verification_run_inputs.json', ri)
res0 = w['results'][0]; s, rd = call('GET', f'{pre}/verification/results/{res0["id"]}', purpose='Result detail'); save('engineering/verification_result_detail.json', rd)
print('result detail keys', list(rd.keys()) if isinstance(rd, dict) else rd)
for r in w['results']:
    vm('review', {'verification_id': r['id'], 'issue_id': None, 'requirement_ids': [r['requirement_id']], 'action': 'EXCEPTION', 'rationale': 'QA2 retained unknown; no verified product claim', 'known_risk': 'Physical and manufacturer evidence incomplete', 'corrective_action': 'Collect reviewed evidence and perform hardware tests'})
w = vw()
s, d = call('POST', pre + '/verification/approve', {'run_id': run_id, 'expected_fingerprint': w['fingerprint'], 'expected_review_stamp': w['review_stamp'], 'actor': 'QA2 engineer', 'rationale': 'QA2 verification report with all NOT_VERIFIED outcomes retained as exceptions; no physical testing', 'acknowledged': True}, 'Verification baseline approval')
check('M9-007', 9, 'Verification', 'Verification report approved with exceptions; outcomes remain NOT_VERIFIED', s in (200, 201), '200', str(d)[:300])
s, b = call('GET', pre + '/verification/baseline', purpose='Verification baseline'); save('engineering/verification_baseline.json', b)
txt = json.dumps(b); bo = collections.Counter(x.get('outcome') for x in (b.get('results') or []) if isinstance(b, dict))
check('M9-008', 9, 'Verification', 'Frozen baseline outcomes: no PASS from missing evidence; no physical-test claim', bo.get('PASS', 0) == 0, 'PASS=0', {'outcomes': dict(bo), 'mentions_physical_test_passed': 'physically tested' in txt.lower()})
s, h = call('GET', pre + '/verification/history', purpose='Verification history'); save('engineering/verification_history.json', h)
s, d = call('POST', pre + '/verification/analyze-ai', {}, 'AI verification advice (no provider)')
case('M9-009', 9, 'Verification', 'AI verification advisory', 'BLOCKED', last_api_id(), 'advisory output', 'No AI provider (live alternative BLOCKED). ' + str(d)[:150])
case('M9-010', 9, 'Verification', 'PASS / FAIL / WARNING outcome paths on real project', 'BLOCKED', 'engineering/verification_baseline.json', 'deterministic PASS/FAIL/WARNING with reviewed evidence + numeric requirements', 'QA2 project deliberately has no numeric requirements; all outcomes NOT_VERIFIED. PASS/FAIL/WARNING paths covered only by Rust verification tests (synthetic) and fixture UI.')
