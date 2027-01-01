import json,pathlib,urllib.request
out=pathlib.Path('QA3_Remediation');data=json.load(open(out/'regression/security_live_api.json'));p=data['project_id']
text='Design a rechargeable BLE sensor with temperature and humidity sensing, a single-cell Li-ion battery and USB-C charging.'
log=out/'logs/mock_provider_requests.jsonl'
count=lambda:len(log.read_text().splitlines())
headers={'Content-Type':'application/json','X-PCB-Client':'desktop-v1'}
url=f'http://127.0.0.1:3254/api/projects/{p}/requirements/analyze'
config={'config':{'provider':'OPENAI_COMPATIBLE','base_url':'http://127.0.0.1:18094/v1','model':'qa3-ok','structured_output':'JSON_SCHEMA'},'api_key':'qa3-dummy-credential-NOT-A-SECRET-9X3'}
req=urllib.request.Request('http://127.0.0.1:3254/api/ai/config',data=json.dumps(config).encode(),headers=headers,method='PUT')
with urllib.request.urlopen(req,timeout=30) as r:r.read()
results=[];before=count()
for _ in range(2):
 req=urllib.request.Request(url,data=json.dumps({'text':text}).encode(),headers=headers,method='POST')
 with urllib.request.urlopen(req,timeout=30) as r:results.append({'status':r.status,'workspace':json.load(r)})
after=count()
req=urllib.request.Request(url,data=json.dumps({'text':text+' Fresh logging probe for QA3 remediation.'}).encode(),headers=headers,method='POST')
with urllib.request.urlopen(req,timeout=30) as r:r.read()
messages=(out/'logs/security_reuse_backend.log').read_text()
result={'status':'PASS' if after==before and all(r['status']==200 for r in results) and 'Requirement analysis reused; provider not called' in messages else 'FAIL','provider_calls':after-before,'counts':[len(r['workspace']['requirements']) for r in results],'reuse_log_present':'Requirement analysis reused; provider not called' in messages,'created_log_present':'Requirement analysis created with record-level reuse' in messages}
(out/'regression/pre_call_reuse_live.json').write_text(json.dumps(result,indent=2));print(json.dumps(result))
