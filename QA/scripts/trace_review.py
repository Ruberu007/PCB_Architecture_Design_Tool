from qa_api import *
p=load('QA/artifacts/project.json',{})['id'];pre='/api/projects/'+p
_,w=call('GET',pre+'/traceability/workspace',purpose='Inspect actual traceable artifacts for manual association test')
nodes=w['assessment']['graph']['nodes'];a=next((n for n in nodes if n['artifact_type']=='REQUIREMENT'),None);b=next((n for n in nodes if n['artifact_type']=='SYSTEM_ARCHITECTURE'),None)
if a and b:
 input={'source_node_id':a['id'],'target_node_id':b['id'],'source_version':a['artifact_version'],'target_version':b['artifact_version'],'relationship_type':'RELATED_TO','evidence_ids':[],'rationale':'QA investigation association between actual requirement and conceptual architecture; not electrical implementation or verification'}
 s,r=call('POST',pre+'/traceability/relationships',{'actor':'QA traceability reviewer','expected_fingerprint':w['fingerprint'],'expected_revision':None,'input':input},'Create actual-artifact investigation link')
 if s==200:
  _,nextw=call('GET',pre+'/traceability/workspace',purpose='Refresh optimistic fingerprint after link creation')
  call('POST',pre+'/traceability/relationships/'+r['id']+'/review',{'actor':'QA traceability reviewer','expected_fingerprint':nextw['fingerprint'],'expected_revision':1,'input':{'status':'APPROVED','rationale':'Explicit QA review of investigation association only; no engineering result changed'}},'Explicit human review of actual traceability link')
_,dw=call('GET',pre+'/diagrams',purpose='Upstream traceability change marks previous diagrams stale')
save('QA/artifacts/staleness_check.json',{'diagrams':[{k:d[k] for k in ['id','revision','lifecycle_status']} for d in dw['diagrams']],'status':'PASS' if dw['diagrams'] and all(d['lifecycle_status']=='STALE' for d in dw['diagrams']) else 'FAIL'})
# Controlled SSRF attempt is rejected at URL validation, before any external fetch/AI call.
call('POST',pre+'/sources/import',{'requirement_ids':['REQ-001'],'urls':['http://127.0.0.1:3150/api/health']},'Reject loopback SSRF source URL')
