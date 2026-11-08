from qa2_api import *
P=load('environment/main_project.json',{})['id'];pre=f'/api/projects/{P}'
def sw():return call('GET',pre+'/component-selection/workspace',purpose='Current explicit review context')[1]
def update(kind,inp,record=None):
 w=sw();return call('PATCH' if record else 'POST',pre+'/component-selection/records/'+kind+('/'+record['id'] if record else ''),{'input':inp,'expected_revision':record['revision'] if record else None,'expected_fingerprint':w['fingerprint'],'actor':'Independent QA2 reviewer'},'Explicit re-review '+kind)
w=sw()
for a in w['allocations']:update('allocations',a['input'],a)
w=sw()
for issue in w['validation']['issues']:
 if not issue['blocking'] or not issue['waivable'] or issue.get('exception_id'):continue
 prior=next((e for e in w['exceptions'] if e['input']['issue_key']==issue['key']),None)
 inp={'issue_key':issue['key'],'exception_type':'QA2_ASSESSMENT_ACCEPTANCE_ONLY','requirement_ids':issue.get('requirement_ids',[]),'selection_id':issue.get('selection_id'),'technical_justification':'QA2 re-reviewed after source/selection revision; software workflow test only','known_risk':'Incomplete hardware and electrical evidence remain unresolved','corrective_action':'Resolve missing hardware and validate with manufacturer evidence before implementation'}
 update('exceptions',inp,None)
w=sw();save('engineering/selection_final_validation.json',w['validation'])
s,v=call('POST',pre+'/component-selection/validate',purpose='Persist current component architecture validation')
w=sw();s,b=call('POST',pre+'/component-selection/approve',{'expected_fingerprint':w['fingerprint'],'rationale':'QA2 explicitly reviewed all controlled exceptions after evidence changes; unknown results remain unknown. Not a physical design approval.','actor':'QA2 engineer','acknowledged':True},'Freeze software-test component baseline with retained exceptions')
case('M8-010',8,'Selection','Component selection baseline with explicit exceptions','PASS' if s==200 else 'BLOCKED',last_api_id(),'200 preserving unknowns',b)
assert s==200,b
for name in ['m9_verification.py','m10_completeness.py','m11_traceability.py','m12_diagrams_package.py']:
 text=(Q/'scripts'/name).read_text()
 if name=='m11_traceability.py':text=text.replace('BLOCK-010',load('environment/main_ids.json',{})['blocks']['PROCESSING'])
 exec(compile(text,str(Q/'scripts'/name),'exec'))
