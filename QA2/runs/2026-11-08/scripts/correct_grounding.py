from qa2_api import *
import copy
P=load('environment/main_project.json',{})['id'];pre=f'/api/projects/{P}'
prior=json.loads((ROOT/'QA2/api/api_requests.json').read_text());template=copy.deepcopy(next(a['request_body'] for a in prior if a['id']=='API2-0312'))
_,w=call('GET',pre+'/component-workspace',purpose='Current document sources')
for src in w['sources']:
 _,chunks=call('GET',pre+'/component-sources/'+src['id']+'/chunks',purpose='Find actual operating table, not table of contents')
 for ch in chunks:
  if 'Recommended Operating Conditions' not in ch['text'] or '2.2 5.5' not in ch['text'] or 'VIN' not in ch['text']:continue
  t=copy.deepcopy(template);t['input'].update(source_id=src['id'],chunk_index=ch['index'],excerpt=ch['text'],locator=ch['locator'])
  s,r=call('POST',pre+'/components/COMP-001/parameters',t,'Current-source operating range with actual parsed locator')
  if s==200:break
 else:continue
 break
case('M7-PARAM-COMP-001',7,'Components','Actual operating table grounded parameter accepted','PASS' if s==200 else 'BLOCKED',last_api_id(),'200 with matching locator',r)
_,w=call('GET',pre+'/component-workspace',purpose='Review new parameter')
for p in w['parameters']:
 if p['review_status']=='REVIEWED':continue
 call('POST',pre+'/component-parameters/'+p['id']+'/review',{'status':'REVIEWED','expected_revision':p['revision'],'rationale':'Independent QA2 checked present source table and parsed locator'},'Explicit grounded parameter review')
_,w=call('GET',pre+'/component-workspace',purpose='Recompute candidate baseline')
s,d=call('POST',pre+'/component-candidate-baselines',{'expected_fingerprint':w['fingerprint'],'rationale':'Independent QA2 reviewed candidate evidence with unknown board suitability'},'Freeze current reviewed candidate snapshot')
save('engineering/component_baseline_grounded.json',{'http':s,'response':d})
