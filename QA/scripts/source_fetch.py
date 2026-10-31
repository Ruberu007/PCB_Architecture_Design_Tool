from qa_api import *
# QA-only secondary server on 3151 has extraction-call budget zero; no AI calls.
BASE='http://127.0.0.1:3151'
import qa_api
qa_api.BASE=BASE
p=load('QA/artifacts/project.json',{})['id'];pre='/api/projects/'+p
qa_api.call('GET','/api/research/config',purpose='Assert zero extraction-call budget before real document retrieval')
qa_api.call('POST',pre+'/sources/import',{'requirement_ids':['REQ-001'],'urls':['https://www.ti.com/lit/ds/symlink/bq24074.pdf']},'Retrieve actual TI PDF with zero AI call budget')
for _ in range(45):
 time.sleep(1);s,w=qa_api.call('GET',pre+'/research',purpose='Poll bounded manufacturer retrieval')
 sessions=w.get('sessions',[])
 if sessions and sessions[-1].get('status') not in ['QUEUED','PLANNING','SEARCHING','PROCESSING']:break
save('QA/engineering/research_retrieval_result.json',w)
