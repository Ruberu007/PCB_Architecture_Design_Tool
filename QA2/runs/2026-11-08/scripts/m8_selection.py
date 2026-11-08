"""QA2 M8 human component selection on the real QA2 project."""
from qa2_api import *
P = load('environment/main_project.json', {})['id']; pre = f'/api/projects/{P}'
def sw():
    s, w = call('GET', pre + '/component-selection/workspace', purpose='Selection workspace'); return w
def mut(kind, inp, rid=None, rev=None, actor='QA2 engineer'):
    w = sw()
    return call('PATCH' if rid else 'POST', f'{pre}/component-selection/records/{kind}' + (f'/{rid}' if rid else ''), {'input': inp, 'expected_revision': rev, 'expected_fingerprint': w['fingerprint'], 'actor': actor}, f'Selection mutate {kind}')
w = sw(); save('engineering/selection_workspace_initial.json', w)
check('M8-001', 8, 'Selection', 'Selection workspace prerequisites met from frozen candidate baseline', w.get('prerequisite_met') is True, 'true', w.get('prerequisite_message'))
ev = {p['component_id']: p['evidence']['id'] for p in w['candidates']['parameters']}
print('evidence', ev)
def choice(comp, qty, rd, origin='ENGINEER_SELECTED', role='PRIMARY'):
    return {'component_id': comp, 'status': 'SELECTED', 'role': role, 'origin': origin, 'quantity': qty, 'rationale': 'QA2 engineer choice; exact identity confirmed; electrical compatibility NOT verified', 'evidence_ids': [ev[comp]] if comp in ev else [], 'acknowledged_unknowns': True, 'reference_designators': rd}
s, d = mut('selections', choice('COMP-003', 1, ['U9']))
check('M8-002', 8, 'Selection', 'Fabricated/rejected candidate (identity unconfirmed) cannot be selected', s >= 400, '4xx', {'status': s, 'body': str(d)[:300]})
s, d = mut('selections', choice('COMP-001', 1, ['U2'], origin='AI_RECOMMENDATION_ACCEPTED'))
check('M8-003', 8, 'Selection', 'AI-accepted origin refused when no AI recommendation exists (AI separate from engineer)', s >= 400, '4xx', {'status': s, 'body': str(d)[:300]})
s, a = mut('selections', choice('COMP-001', 1, ['U2'])); sa = a.get('id')
s2, b = mut('selections', choice('COMP-002', 1, ['U3'])); sb = b.get('id')
check('M8-004', 8, 'Selection', 'Engineer selections recorded with ENGINEER_SELECTED origin', s in (200, 201) and s2 in (200, 201), '200', [sa, sb])
r = [mut('allocations', {'selection_id': sa, 'block_id': 'BLOCK-005', 'allocation_type': 'SUPPORTING', 'status': 'NOT_VERIFIED', 'capability_description': 'Candidate supply regulator for processing block; output voltage/current not established', 'rationale': 'QA2 allocation; no rail voltage defined', 'evidence_ids': [ev['COMP-001']]}),
     mut('allocations', {'selection_id': sb, 'block_id': 'BLOCK-007', 'allocation_type': 'PRIMARY', 'status': 'NOT_VERIFIED', 'capability_description': 'Li-ion charge control; charge current not selected', 'rationale': 'QA2 allocation', 'evidence_ids': [ev['COMP-002']]}),
     mut('allocations', {'selection_id': sb, 'block_id': 'BLOCK-006', 'allocation_type': 'INTEGRATED_FUNCTION', 'status': 'PARTIALLY_IMPLEMENTED', 'capability_description': 'Charge termination/regulation for battery block; protection not provided', 'rationale': 'QA2: one component allocated to two blocks', 'evidence_ids': [ev['COMP-002']]})]
check('M8-005', 8, 'Selection', 'One component allocated to multiple blocks (primary + integrated function)', all(x[0] in (200, 201) for x in r), '200 x3', [x[0] for x in r])
s, d = mut('alternatives', {'selection_id': sa, 'component_id': 'COMP-003', 'status': 'PROPOSED', 'classification': 'NOT_VERIFIED', 'substitution_constraints': ['Fabricated QA2 MPN'], 'evidence_ids': [], 'rationale': 'QA2 negative: alternative with unconfirmed identity'})
case('M8-006', 8, 'Selection', 'Alternative referencing an identity-unconfirmed/rejected part', 'PASS' if s >= 400 else 'FAIL', last_api_id(), 'refused, or flagged NOT_VERIFIED', {'status': s, 'body': str(d)[:300]})
w = sw(); save('engineering/selection_workspace_after_records.json', w)
v = w['validation']; print('summary', v.get('summary'), 'can_approve', v.get('can_approve'))
blocking = [i for i in v['issues'] if i.get('blocking')]
print('blocking', [(i['key'][:60], i.get('waivable')) for i in blocking][:20])
check('M8-007', 8, 'Selection', 'Validation lists blocking issues (unallocated blocks, unverified compatibility) and blocks approval', v.get('can_approve') is False and len(blocking) > 0, 'can_approve=false', {'blocking': len(blocking), 'summary': v.get('summary')})
s, d = call('POST', pre + '/component-selection/approve', {'expected_fingerprint': w['fingerprint'], 'rationale': 'QA2 premature', 'actor': 'QA2', 'acknowledged': True}, 'Premature selection approval')
check('M8-008', 8, 'Selection', 'Approval refused while blocking issues are unwaived', s >= 400, '4xx', {'status': s, 'body': str(d)[:300]})
unwaivable = [i for i in blocking if not i.get('waivable')]
for i in blocking:
    if i.get('waivable') and i.get('exception_id') is None:
        mut('exceptions', {'issue_key': i['key'], 'exception_type': 'QA2_ASSESSMENT_ACCEPTANCE_ONLY', 'requirement_ids': i.get('requirement_ids', []), 'selection_id': i.get('selection_id'), 'technical_justification': 'QA2 assessment-only acceptance; no physical claim', 'known_risk': 'Electrical compatibility and missing hardware not established', 'corrective_action': 'Obtain reviewed evidence and complete hardware before implementation'})
w = sw(); v = w['validation']; save('engineering/selection_workspace_after_exceptions.json', w)
print('after waivers can_approve', v.get('can_approve'), 'unwaivable', [(i['key'][:70]) for i in unwaivable][:10])
s, d = call('POST', pre + '/component-selection/approve', {'expected_fingerprint': w['fingerprint'], 'rationale': 'QA2 no-ack', 'actor': 'QA2', 'acknowledged': False}, 'Approval without acknowledgement')
check('M8-009', 8, 'Selection', 'Approval without explicit acknowledgement refused', s >= 400, '4xx', {'status': s, 'body': str(d)[:200]})
s, d = call('POST', pre + '/component-selection/approve', {'expected_fingerprint': w['fingerprint'], 'rationale': 'QA2 component selection baseline with explicitly accepted exceptions; not a verified design', 'actor': 'QA2 engineer', 'acknowledged': True}, 'Component selection baseline approval')
save('engineering/selection_approval.json', {'status': s, 'body': d, 'unwaivable': unwaivable})
case('M8-010', 8, 'Selection', 'Component selection baseline approval with accepted exceptions', 'PASS' if s in (200, 201) else ('BLOCKED' if unwaivable else 'FAIL'), last_api_id(), '200 or blocked by unwaivable gap', {'status': s, 'body': str(d)[:300], 'unwaivable': [i['key'] for i in unwaivable][:8]})
s, b = call('GET', pre + '/component-selection/baseline', purpose='Selection baseline'); save('engineering/selection_baseline.json', b)
s, h = call('GET', pre + '/component-selection/history', purpose='Selection history'); save('engineering/selection_history.json', h)
s, pi = call('GET', pre + '/component-selection/power-impact', purpose='Power impact'); save('engineering/selection_power_impact.json', pi)
s, d = call('POST', pre + '/component-selection/review-ai', {}, 'AI selection review (no provider)')
case('M8-011', 8, 'Selection', 'AI selection review (advisory)', 'BLOCKED', last_api_id(), 'advisory AI review', 'No AI provider configured (live alternative provider BLOCKED). ' + str(d)[:150])
