from qa_api import *
p=load('QA/artifacts/project.json',{})['id'];pre='/api/projects/'+p
_,w=call('GET',pre+'/requirements',purpose='Requirement edit revision precondition')
r=w['requirements'][0];content=r['content'].copy();content['description']+=' QA wording review: no numeric performance target has been introduced.'
s,v=call('PATCH',pre+'/requirements/'+r['id'],{'content':content,'expected_revision':r['revision']},'Controlled requirement edit should invalidate affected architecture context')
_,d=call('GET',pre+'/diagrams',purpose='Detect stale diagrams after actual upstream requirement mutation')
save('QA/artifacts/staleness_check.json',{'actual_mutation_http_status':s,'diagrams':[{k:x[k] for k in ['id','revision','lifecycle_status']} for x in d['diagrams']],'status':'PASS' if s==200 and all(x['lifecycle_status']=='STALE' for x in d['diagrams']) else 'FAIL'})
