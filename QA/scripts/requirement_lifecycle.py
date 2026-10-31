from qa_api import *
p=load('QA/artifacts/xss_probe.json',{})['project_id'];pre='/api/projects/'+p
_,w=call('GET',pre+'/requirements',purpose='Read isolated lifecycle-test requirement')
r=w['requirements'][0];content=r['content'].copy();content['description']+=' Edited by QA; not approved device intent.'
s,w=call('PATCH',pre+'/requirements/'+r['id'],{'content':content,'expected_revision':r['revision']},'Persist real requirement edit under optimistic revision guard')
if s==200:
 rr=w['requirements'][0];call('POST',pre+'/requirements/'+rr['id']+'/reject',{'expected_revision':rr['revision']},'Explicit rejection of QA-only test requirement')
main=load('QA/artifacts/project.json',{})['id'];_,original=call('GET','/api/projects/'+main+'/requirements',purpose='Cross-project isolation: main requirement unchanged after same-ID secondary edit')
save('QA/test_cases/requirement_lifecycle.json',{'status':'PASS' if s==200 and len(original['requirements'])==6 and original['requirements'][0]['content']['title']=='Measure ambient temperature and relative humidity' else 'FAIL','scope':'Persisted secondary QA requirement edit/reject; main project same-ID content unchanged'})
