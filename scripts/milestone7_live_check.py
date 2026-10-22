# Explicit opt-in: genuine public document retrieval against milestone7_smoke only.
import urllib.request,json,time,concurrent.futures
base='http://127.0.0.1:3137/api'
def api(path,body=None):
 req=urllib.request.Request(base+path,data=None if body is None else json.dumps(body).encode(),headers={'Content-Type':'application/json','X-PCB-Client':'desktop-v1'},method='GET' if body is None else 'POST')
 with urllib.request.urlopen(req,timeout=35) as r:return json.load(r)
projects=api('/projects')
assert projects and all('SYNTHETIC SOFTWARE TEST' in p['name'] for p in projects), 'Run only against the disposable milestone7_smoke fixture'
items=[('Wearable','BLOCK-003','u-blox','MAX-M10S-00B','GNSS_MODULE','https://www.u-blox.com/en/product/max-m10-series','https://content.u-blox.com/sites/default/files/MAX-M10S_DataSheet_UBX-20035208.pdf'),('High-Speed DAQ','BLOCK-004','Texas Instruments','ADS127L11IPWR','ADC','https://www.ti.com/product/ADS127L11/part-details/ADS127L11IPWR','https://www.ti.com/lit/ds/symlink/ads127l11.pdf')]
def run(item):
 name,block,maker,mpn,category,url,pdf=item;p=next(v['id'] for v in projects if name in v['name']);root=f'/projects/{p}';before=api(root+'/power-workspace')['fingerprint']
 result=api(root+'/components/import',{'functional_block_id':block,'component':{'manufacturer':maker,'manufacturer_part_number':mpn,'description':'Real identity/document retrieval test; suitability remains unverified for this synthetic planning fixture','category':category,'package':None,'mounting_type':None,'product_url':url,'datasheet_url':pdf}})
 for _ in range(120):
  w=api(root+'/component-workspace')
  if w['sessions'] and all(v['status'] not in ['QUEUED','SEARCHING','FETCHING','EXTRACTING','EVALUATING'] for v in w['sessions']):break
  time.sleep(2)
 c=next(v for v in w['components'] if v['id']==result['id']);return {'project':name,'component_id':c['id'],'manufacturer':c['manufacturer'],'exact_mpn':c['manufacturer_part_number'],'identity_status':c['identity_status'],'linked_source_ids':c['source_ids'],'prerequisites_preserved':w['prerequisite_met'],'power_baseline_unchanged':api(root+'/power-workspace')['fingerprint']==before,'sources':[{'id':s['id'],'url':s['canonical_url'],'type':s['source_type'],'hash':s['content_hash'],'trust':s['trust_tier']} for s in w['sources']],'sessions':[{'status':s['status'],'sources':s['sources_discovered'],'confirmed':s['candidates_verified'],'errors':s['errors']} for s in w['sessions']],'parameter_count':len(w['parameters']),'evaluation_statuses':[{'status':e['status'],'suitability':e['suitability']} for e in w['evaluations']]}
with concurrent.futures.ThreadPoolExecutor(2) as pool:result=list(pool.map(run,items))
with open('docs/milestone-7-live-check.json','w')as f:json.dump(result,f,indent=2)
print(json.dumps(result,indent=2))
