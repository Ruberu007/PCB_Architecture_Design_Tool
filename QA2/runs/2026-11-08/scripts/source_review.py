from qa2_api import *
import time
_,p=call('POST','/api/projects',{'name':'QA2 — Manufacturer source review fixture','description':'Disposable document-identity review only; not a product baseline','natural_language_requirements':'Review a manufacturer regulator datasheet; no board targets specified.'},'Separate source review fixture')
pre='/api/projects/'+p['id']
content={'category':'POWER','title':'Review regulator document','description':'Source identity test only','requirement_type':'TEXT','target':{'kind':'TEXT','value':'Review document'},'unit':None,'minimum':None,'maximum':None,'tolerance':None,'priority':'LOW'}
call('POST',pre+'/requirements',{'content':content},'Source-review test requirement')
call('POST',pre+'/requirements/REQ-001/approve',{'expected_revision':1},'Explicit approval of source-review fixture intent')
call('POST',pre+'/sources/import',{'requirement_ids':['REQ-001'],'urls':['https://www.ti.com/lit/ds/symlink/tps62740.pdf']},'Retrieve real TI source for isolated review')
for _ in range(60):
 time.sleep(1);_,w=call('GET',pre+'/research',purpose='Wait for actual document retrieval')
 if w['sources'] and all(s['status'] not in ('QUEUED','PROCESSING','SEARCHING','PLANNING','RUNNING') for s in w['sessions']):break
sources=[s for s in w['sources'] if s.get('content_hash')]
if sources:
 src=sources[0];status,result=call('POST',pre+'/sources/'+src['id']+'/review',{'status':'APPROVED','expected_revision':src['revision']},'Supported source-review contract after independent document-identity check')
 case('M3-007',3,'Research','Source review using supported identity-review contract','PASS' if status==200 else 'FAIL',last_api_id(),'200; source identity only, not approval of claims',result)
else:case('M3-007',3,'Research','Source review using supported contract','BLOCKED','engineering/source_review.json','Retrieved document required','Document retrieval did not complete')
save('engineering/source_review.json',{'project_id':p['id'],'scope':'Source identity review only; no electrical claim approved','workspace':w})
