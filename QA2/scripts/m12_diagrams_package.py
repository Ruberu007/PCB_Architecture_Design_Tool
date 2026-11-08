"""QA2 M12 diagrams, exports, final baseline and engineering package on the real QA2 project."""
from qa2_api import *
import time, zipfile, io, hashlib, re
P = load('environment/main_project.json', {})['id']; pre = f'/api/projects/{P}'; X = Q / 'engineering/exports'
def dw():
    s, w = call('GET', pre + '/diagrams', purpose='Diagram workspace'); return w
def dm(path, inp, rev=None):
    w = dw(); return call('POST', f'{pre}/{path}', {'actor': 'QA2 architecture engineer', 'expected_fingerprint': w['fingerprint'], 'expected_revision': rev, 'input': inp}, 'Diagram ' + path)
w = dw(); check('M12-004', 12, 'Diagrams', 'Diagram prerequisites met after M11 approval', w.get('prerequisite_met') is True, 'true', w.get('prerequisite_message'))
ACC = {'decision': 'ACCEPT_WITH_EXCEPTIONS', 'rationale': 'QA2 reviewed; unverified findings explicit; not a PCB design', 'acknowledge_boundaries': True}
ids = {}
for kind in ('SYSTEM_OVERVIEW', 'FUNCTIONAL_ARCHITECTURE', 'COMPONENT_ARCHITECTURE', 'POWER_DISTRIBUTION', 'INTERFACE_ARCHITECTURE'):
    s, d = dm('diagrams/generate', {'diagram_type': kind, 'diagram_id': None})
    save(f'engineering/diagram_{kind}.json', d)
    nodes = {n['id'] for n in d.get('nodes', [])}; edges = d.get('edges', [])
    bad = [e for e in edges if e.get('source') not in nodes or e.get('target') not in nodes]
    check(f'M12-GEN-{kind}', 12, 'Diagrams', f'{kind} generated with nodes and referentially intact edges', s in (200, 201) and nodes and not bad, 'nodes>0, 0 dangling', {'nodes': len(nodes), 'edges': len(edges), 'dangling': len(bad)})
    check(f'M12-FAKE-{kind}', 12, 'Diagrams', f'{kind} does not show the rejected fabricated MPN', 'QA2FAKE' not in json.dumps(d), 'absent', 'QA2FAKE' in json.dumps(d))
    did = d.get('id'); ids[kind] = did
    s, v = call('POST', f'{pre}/diagrams/{did}/validate', None, 'Validate diagram')
    s1, _ = dm(f'diagrams/{did}/approve', ACC, 1)
    s2, _ = dm(f'diagrams/{did}/review', ACC, 1)
    s3, _ = dm(f'diagrams/{did}/approve', ACC, 1)
    check(f'M12-APP-{kind}', 12, 'Diagrams', f'{kind}: approve-before-review refused; review then approve succeeds', s1 >= 400 and s2 in (200, 201) and s3 in (200, 201), '400/200/200', {'validate': v.get('status') if isinstance(v, dict) else v, 'approve_first': s1, 'review': s2, 'approve': s3})
did = ids['SYSTEM_OVERVIEW']
for fmt, sig in (('svg', b'<svg'), ('png', b'\x89PNG\r\n\x1a\n'), ('json', b'{'), ('csv', b'node_id')):
    s, raw = call('GET', f'{pre}/diagrams/{did}/export?format={fmt}', purpose=f'Diagram export {fmt}', raw=True)
    (X / f'system_overview.{fmt}').write_bytes(raw)
    extra = {}
    if fmt == 'svg': extra = {'script_tag': b'<script' in raw.lower(), 'foreign_href': bool(re.search(rb'href="https?://', raw))}
    check(f'M12-EXP-{fmt}', 12, 'Exports', f'System overview {fmt.upper()} export valid signature', s == 200 and raw.startswith(sig) and not extra.get('script_tag'), sig.decode(errors='replace'), dict(extra, status=s, bytes=len(raw)))
for k in ('POWER_DISTRIBUTION', 'INTERFACE_ARCHITECTURE', 'FUNCTIONAL_ARCHITECTURE', 'COMPONENT_ARCHITECTURE'):
    for fmt in ('svg', 'png'):
        s, raw = call('GET', f'{pre}/diagrams/{ids[k]}/export?format={fmt}', purpose=f'{k} export {fmt}', raw=True)
        (X / f'{k.lower()}.{fmt}').write_bytes(raw)
s, d = call('GET', f'{pre}/diagrams/{did}', purpose='Diagram detail for layout')
lay = d.get('layout') or {}; first = next(iter((lay.get('positions') or {})), None)
if first:
    lay['positions'][first]['x'] = -90.0
    w = dw(); s, out = call('PATCH', f'{pre}/diagrams/{did}/layout', {'actor': 'QA2', 'input': lay, 'expected_fingerprint': w['fingerprint'], 'expected_revision': d.get('revision', 1)}, 'Layout edit')
    s2, d2 = call('GET', f'{pre}/diagrams/{did}', purpose='Layout persisted?')
    check('M12-005', 12, 'Diagrams', 'Manual layout change persists as a new revision', s in (200, 201) and (d2.get('layout') or {}).get('positions', {}).get(first, {}).get('x') == -90.0, 'x=-90 persisted', {'status': s, 'revision': d2.get('revision')})
    s, h = call('GET', f'{pre}/diagrams/{did}/history', purpose='Diagram history'); save('engineering/diagram_history.json', h)
    check('M12-006', 12, 'Diagrams', 'Diagram history lists revisions', s == 200 and len(h if isinstance(h, list) else h.get('revisions', [])) >= 2, '>=2', str(h)[:200])
    # layout invalidates approval -> re-review/approve the new revision
    s, d = call('GET', f'{pre}/diagrams/{did}', purpose='Current revision'); rev = d.get('revision')
    call('POST', f'{pre}/diagrams/{did}/validate', None, 'Re-validate'); dm(f'diagrams/{did}/review', ACC, rev); dm(f'diagrams/{did}/approve', ACC, rev)
s, b = dm('architecture/finalize', ACC)
save('engineering/final_baseline_response.json', {'status': s, 'body': b})
check('M12-007', 12, 'Package', 'Final architecture baseline frozen (ACCEPT_WITH_EXCEPTIONS)', s in (200, 201), '200', str(b)[:300])
s, fb = call('GET', pre + '/architecture/final-baseline', purpose='Final baseline'); save('engineering/final_baseline.json', fb)
s, p = dm('engineering-package/generate', {})
pid = p.get('id') if isinstance(p, dict) else None
for _ in range(120):
    time.sleep(1); s, st = call('GET', f'{pre}/engineering-package/{pid}', purpose='Package status')
    if st.get('generation_status') in ('COMPLETED', 'FAILED'): break
save('engineering/package_status.json', st)
check('M12-008', 12, 'Package', 'Engineering package generation completes', st.get('generation_status') == 'COMPLETED', 'COMPLETED', {k: st.get(k) for k in ('generation_status', 'error_summary')})
s, z = call('GET', f'{pre}/engineering-package/{pid}/download?format=zip', purpose='Package ZIP', raw=True); (X / 'engineering_package.zip').write_bytes(z)
zf = zipfile.ZipFile(io.BytesIO(z)); names = zf.namelist(); man = json.loads(zf.read('PCB_Architect_AI_Project/manifest.json'))
bad = [f['path'] for f in man['files'] if hashlib.sha256(zf.read('PCB_Architect_AI_Project/' + f['path'])).hexdigest() != f['sha256']]
alltext = b''.join(zf.read(n) for n in names)
check('M12-009', 12, 'Package', 'Package ZIP manifest checksums all match', not bad and len(man['files']) > 0, '0 mismatches', {'files': len(man['files']), 'mismatches': bad})
check('SEC-010', 12, 'Security', 'Package/exports contain no credential material', b'qa2-dummy-credential' not in alltext and b'PCB_AI_API_KEY=' not in alltext, 'absent', 'checked ZIP payload', category='Security')
check('M12-010', 12, 'Package', 'Package does not list the rejected fabricated MPN as selected', b'QA2FAKE' not in alltext, 'absent', {'QA2FAKE_present': b'QA2FAKE' in alltext, 'files': names[:40]})
s, pdf = call('GET', f'{pre}/engineering-package/{pid}/download?format=pdf', purpose='Package PDF', raw=True); (X / 'final_architecture_report.pdf').write_bytes(pdf)
check('M12-011', 12, 'Package', 'Final architecture report PDF valid', s == 200 and pdf.startswith(b'%PDF-'), '%PDF-', {'bytes': len(pdf)})
s, j = call('GET', f'{pre}/engineering-package/{pid}/download?format=json', purpose='Package JSON', raw=True); (X / 'engineering_package.json').write_bytes(j)
save('environment/m12_ids.json', {'diagrams': ids, 'package': pid})
