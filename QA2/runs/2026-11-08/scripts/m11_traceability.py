"""QA2 M11 traceability on the real QA2 project, with independent graph-integrity checks."""
from qa2_api import *
import collections, csv, io
P = load('environment/main_project.json', {})['id']; pre = f'/api/projects/{P}'
def tw():
    s, w = call('GET', pre + '/traceability/workspace', purpose='Traceability workspace'); return w
def tm(path, inp, rev=None):
    w = tw(); return call('POST', f'{pre}/traceability/{path}', {'input': inp, 'actor': 'QA2 traceability engineer', 'expected_fingerprint': w['fingerprint'], 'expected_review_stamp': w['review_stamp'], 'expected_revision': rev}, 'Traceability ' + path)
w = tw(); save('engineering/traceability_workspace.json', w)
check('M11-001', 11, 'Traceability', 'Traceability prerequisites met after M10 assessment', w.get('prerequisite_met') is True, 'true', w.get('prerequisite_message'))
g = w['assessment']['graph']; N = {n['id']: n for n in g['nodes']}; E = g['edges']
dangling = [e for e in E if e.get('source_node_id', e.get('source')) not in N or e.get('target_node_id', e.get('target')) not in N]
types = collections.Counter(n['artifact_type'] for n in g['nodes']); etypes = collections.Counter(e.get('relationship_type', e.get('type')) for e in E)
print('node types', dict(types)); print('edge types', dict(etypes))
check('M11-002', 11, 'Traceability', 'Graph integrity: every edge endpoint exists (no dangling relationships)', len(E) > 0 and not dangling, '0 dangling', {'nodes': len(N), 'edges': len(E), 'dangling': len(dangling)})
check('M11-003', 11, 'Traceability', 'Matrix has one row per approved requirement (8)', len(w['assessment']['matrix']) == 8, '8', len(w['assessment']['matrix']))
check('M11-004', 11, 'Traceability', 'Projected records only; no manual links fabricated', w.get('relationships') == [], '[]', len(w.get('relationships') or []))
fake = [n for n in g['nodes'] if 'QA2FAKE' in json.dumps(n)]
check('M11-005', 11, 'Traceability', 'Rejected fabricated MPN is not projected as a justified selection', not [n for n in fake if n['artifact_type'] == 'COMPONENT_SELECTION'], 'absent from selections', [(n['artifact_type'], n.get('label')) for n in fake])
s, fwd = call('GET', pre + '/traceability/forward/REQUIREMENT/REQ-006?depth=8&limit=200', purpose='Forward trace REQ-006 (low power)'); save('engineering/trace_forward_REQ-006.json', fwd)
ft = json.dumps(fwd)
check('M11-006', 11, 'Traceability', 'Forward trace REQ-006 reaches functional block BLOCK-010 and selection SEL-004', s == 200 and 'BLOCK-010' in ft and 'SEL-004' in ft, 'reaches both', {'status': s, 'BLOCK-010': 'BLOCK-010' in ft, 'SEL-004': 'SEL-004' in ft})
sel = [n for n in g['nodes'] if n['artifact_type'] == 'COMPONENT_SELECTION']
print('selection nodes', [(n['id'], n.get('artifact_id'), n.get('label')) for n in sel])
if sel:
    s, bwd = call('GET', f'{pre}/traceability/backward/COMPONENT_SELECTION/{sel[0]["artifact_id"]}?depth=8&limit=200', purpose='Backward trace from component selection'); save('engineering/trace_backward_selection.json', bwd)
    bt = json.dumps(bwd)
    check('M11-007', 11, 'Traceability', 'Backward trace from component selection reaches a requirement (justification)', s == 200 and 'REQ-0' in bt, 'requirement reached', {'status': s, 'requirements': sorted(set(x for x in __import__('re').findall(r'REQ-0\d\d', bt)))})
    s, art = call('GET', f'{pre}/traceability/artifacts/COMPONENT_SELECTION/{sel[0]["artifact_id"]}', purpose='Component justification'); save('engineering/trace_component_justification.json', art)
    check('M11-008', 11, 'Traceability', 'Component justification view loads', s == 200, '200', str(art)[:300])
    up_before = {k: call('GET', pre + p, purpose='Upstream fingerprint before impact')[1].get('fingerprint') for k, p in (('selection', '/component-selection/workspace'), ('verification', '/verification/workspace'))}
    node = sel[0]
    s, imp = tm('impact/analyze', {'source_node_id': node['id'], 'source_version': node['artifact_version'], 'proposed_change_type': 'COMPONENT_CHANGE', 'proposed_change_description': 'QA2 dry run: replace regulator', 'analysis_depth': 8}); save('engineering/trace_impact.json', imp)
    up_after = {k: call('GET', pre + p, purpose='Upstream fingerprint after impact')[1].get('fingerprint') for k, p in (('selection', '/component-selection/workspace'), ('verification', '/verification/workspace'))}
    check('M11-009', 11, 'Traceability', 'Change-impact analysis is a dry run (upstream fingerprints unchanged)', s in (200, 201) and up_before == up_after, 'unchanged', {'status': s, 'impacted': len((imp or {}).get('impacted_nodes', (imp or {}).get('items', []))) if isinstance(imp, dict) else None, 'unchanged': up_before == up_after})
for fmt in ('csv', 'json'):
    s, raw = call('GET', f'{pre}/traceability/export?format={fmt}&report=matrix', purpose=f'Traceability export {fmt}', raw=True)
    (Q / f'engineering/traceability_matrix_export.{fmt}').write_bytes(raw if isinstance(raw, bytes) else b'')
    ok = s == 200 and (raw[:1] in (b'{', b'[') if fmt == 'json' else b',' in raw[:500])
    rows = len(list(csv.reader(io.StringIO(raw.decode(errors='replace'))))) if fmt == 'csv' and s == 200 else None
    check(f'M11-010-{fmt}', 11, 'Traceability', f'Matrix export {fmt.upper()} downloads and parses', ok, 'valid file', {'status': s, 'bytes': len(raw) if isinstance(raw, bytes) else 0, 'csv_rows': rows})
w = tw(); iss = w['assessment']['issues']; print('trace issues', collections.Counter(i.get('severity') for i in iss))
s, d = call('POST', pre + '/traceability/approve', {'input': {'rationale': 'premature', 'acknowledged': True}, 'actor': 'QA2', 'expected_fingerprint': w['fingerprint'], 'expected_review_stamp': w['review_stamp'], 'expected_revision': None}, 'Premature traceability approval')
check('M11-011', 11, 'Traceability', 'Approval refused while traceability issues unreviewed', s >= 400 or not iss, '4xx', {'status': s, 'issues': len(iss)})
for i in iss:
    tm('issues/review', {'issue_id': i['id'], 'status': 'ACCEPTED_RISK', 'rationale': 'QA2 assessment; incomplete evidence explicit', 'known_risk': 'No production or electrical validation', 'corrective_action': 'Validate before schematic development'})
s, d = tm('approve', {'rationale': 'QA2 traceability assessment with retained risks', 'acknowledged': True})
check('M11-012', 11, 'Traceability', 'Traceability assessment approved with accepted risks', s in (200, 201), '200', str(d)[:300])
s, h = call('GET', pre + '/traceability/history', purpose='Traceability history'); save('engineering/traceability_history.json', h)
check('M11-013', 11, 'Traceability', 'Traceability history records the assessment version', s == 200 and len(h if isinstance(h, list) else h.get('baselines', h.get('history', []))) >= 1, '>=1', str(h)[:200])
