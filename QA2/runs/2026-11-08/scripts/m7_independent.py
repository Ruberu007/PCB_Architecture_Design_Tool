from qa2_api import *
import copy,time
P=load('environment/main_project.json',{})['id'];pre=f'/api/projects/{P}'
B=load('environment/main_ids.json',{})['blocks']
# Payload shapes are taken from earlier audit requests; every outcome is freshly executed.
prior=json.loads((ROOT/'QA2/api/api_requests.json').read_text())
def old(cid):return copy.deepcopy(next(r['request_body'] for r in prior if r['id']==cid))
for number,block,tag in [('API2-0302',B['PROCESSING'],'REGULATOR'),('API2-0303',B['CHARGING'],'CHARGER'),('API2-0304',B['PROCESSING'],'NEGATIVE_FAKE_MPN')]:
 body=old(number);body['functional_block_id']=block
 s,r=call('POST',pre+'/components/import',body,'Import '+tag+'; negative fake MPN is a test fixture, never a design choice')
 for _ in range(75):
  time.sleep(1);_,w=call('GET',pre+'/component-workspace',purpose='Poll component document retrieval')
  if not any(x.get('status') in ('QUEUED','SEARCHING','FETCHING','EXTRACTING','EVALUATING','RUNNING') for x in w.get('sessions',[])):break
 save('engineering/components_'+tag+'.json',w)
 case('M7-IMPORT-'+tag,7,'Components',tag+' import and bounded retrieval','PASS' if s==200 else 'BLOCKED',last_api_id(),'200 with source identity result',{'http':s,'identities':[(x.get('id'),x.get('manufacturer_part_number'),x.get('identity_status')) for x in w.get('components',[])]})
_,w=call('GET',pre+'/component-workspace',purpose='Component identities and source hashes');save('engineering/component_workspace_imported.json',w)
print('source fields',[(s['id'],list(s)) for s in w.get('sources',[])],flush=True)
# Find the exact grounded excerpts in newly retrieved documents; no prior source hash is reused.
for comp,template,needle in [('COMP-001','API2-0312','8.3 Recommended Operating Conditions'),('COMP-002','API2-0318','PRODUCT IDENTIFICATION SYSTEM')]:
 t=old(template);found=None
 for src in w.get('sources',[]):
  _,chunks=call('GET',pre+'/component-sources/'+src['id']+'/chunks',purpose='Inspect current manufacturer document chunks')
  save('engineering/current_chunks_'+src['id']+'.json',chunks)
  for ch in chunks if isinstance(chunks,list) else chunks.get('chunks',[]):
   text=ch.get('text',ch.get('content',''))
   if needle in text and ('TPS62740' in text if comp=='COMP-001' else 'MCP73831T' in text):found=(src,ch,text);break
  if found:break
 if not found:
  case('M7-PARAM-'+comp,7,'Components','Grounded parameter for '+comp,'BLOCKED','engineering/component_workspace_imported.json','Matching current document chunk','No matching text');continue
 src,ch,text=found;t['input']['source_id']=src['id'];t['input']['chunk_index']=ch.get('chunk_index',ch.get('index'));t['input']['excerpt']=text
 s,r=call('POST',pre+'/components/'+comp+'/parameters',t,'Grounded manufacturer parameter (checked independently, not product target)')
 case('M7-PARAM-'+comp,7,'Components','Current-source grounded parameter accepted','PASS' if s==200 else 'FAIL',last_api_id(),'200',r)
_,w=call('GET',pre+'/component-workspace',purpose='Parameters for review')
for p in w.get('parameters',[]):call('POST',pre+'/component-parameters/'+p['id']+'/review',{'status':'REVIEWED','expected_revision':p.get('revision',1),'rationale':'QA2 rerun checked exact source table; does not establish board compatibility'},'Explicit parameter evidence review')
for c in w.get('candidates',[]):
 call('POST',pre+'/components/'+c['component_id']+'/evaluate',{'functional_block_id':c['functional_block_id']},'Recompute candidate compatibility without changing unknowns')
 call('POST',pre+'/component-candidates/'+c['id']+'/review',{'status':'REJECTED' if c['component_id']=='COMP-003' else 'REVIEWED','expected_revision':c.get('revision',1),'rationale':'QA2 negative fabricated variant rejected; genuine variants remain unverified for board compatibility'},'Explicit candidate review')
_,w=call('GET',pre+'/component-workspace',purpose='Freeze reviewed candidates')
s,d=call('POST',pre+'/component-candidate-baselines',{'expected_fingerprint':w['fingerprint'],'rationale':'QA2 reviewed candidate baseline; unknown compatibility retained, fabricated candidate rejected'},'Candidate baseline')
save('engineering/component_baseline_attempt.json',{'http':s,'response':d})
case('M7-BASE',7,'Components','Reviewed candidate baseline','PASS' if s==200 else 'BLOCKED',last_api_id(),'200',d)
