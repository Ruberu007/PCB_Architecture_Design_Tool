from qa2_api import *
P=load('environment/main_project.json',{})['id'];pre=f'/api/projects/{P}'
_,w=call('GET',pre+'/component-selection/workspace',purpose='Inspect stale selections after changed candidate evidence')
ev={p['component_id']:p['evidence']['id'] for p in w['candidates']['parameters']}
for item in w['selections']:
 inp=dict(item['input']);inp['evidence_ids']=[ev[inp['component_id']]];inp['rationale']='QA2 explicitly re-reviewed this disposable selection after grounded source evidence changed. Unknown board suitability retained.'
 _,now=call('GET',pre+'/component-selection/workspace',purpose='Fresh selection fingerprint')
 call('PATCH',pre+'/component-selection/records/selections/'+item['id'],{'input':inp,'expected_revision':item['revision'],'expected_fingerprint':now['fingerprint'],'actor':'Independent QA2 reviewer'},'Explicit refresh of stale disposable selection')
_,w=call('GET',pre+'/component-selection/workspace',purpose='Current validation after re-review')
s,b=call('POST',pre+'/component-selection/approve',{'expected_fingerprint':w['fingerprint'],'rationale':'QA2 software assessment baseline only; explicit recorded exceptions retain incomplete/unverified hardware','actor':'Independent QA2','acknowledged':True},'Approve current disposable selection with existing controlled exceptions')
case('M8-010',8,'Selection','Component selection baseline with explicit exceptions','PASS' if s==200 else 'BLOCKED',last_api_id(),'200 preserving unknowns',b)
assert s==200,b
for filename in ['m9_verification.py','m10_completeness.py','m11_traceability.py','m12_diagrams_package.py']:
 content=(Q/'scripts'/filename).read_text()
 if filename=='m11_traceability.py':content=content.replace('BLOCK-010',load('environment/main_ids.json',{})['blocks']['PROCESSING'])
 exec(compile(content,str(Q/'scripts'/filename),'exec'))
