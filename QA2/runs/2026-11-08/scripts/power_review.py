from qa2_api import *
P=load('environment/main_project.json',{})['id'];pre=f'/api/projects/{P}'
s,v=call('POST',pre+'/power-architecture/validate',purpose='Validate unknown-valued planning topology before explicit baseline review')
save('engineering/power_validation.json',v)
_,w=call('GET',pre+'/power-workspace',purpose='Current power review fingerprint')
s,b=call('POST',pre+'/power-architecture/approve',{'expected_fingerprint':w['fingerprint'],'rationale':'QA2 explicit review of a conceptual topology only. All electrical unknowns and warnings retained; not a verified power budget or release approval.','acknowledged':True},'Approve only disposable planning baseline with explicit unknowns retained')
save('engineering/power_baseline_review.json',{'http':s,'baseline':b,'validation':v})
case('M6-REVIEW',6,'Power','Validate then explicitly review planning baseline','PASS' if s==200 else 'BLOCKED',last_api_id(),'Baseline must retain unknown calculations and issues',{'http':s,'baseline':b})
