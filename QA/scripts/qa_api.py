import json,time,urllib.request,urllib.error,datetime
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2];BASE='http://127.0.0.1:3150';HEADERS={'Content-Type':'application/json','X-PCB-Client':'desktop-v1'}
DESCRIPTION='''Design a compact, rechargeable, battery-powered environmental monitoring device capable of measuring ambient temperature and relative humidity. The device must communicate with a smartphone through Bluetooth Low Energy. It must operate from a rechargeable single-cell Li-ion or Li-polymer battery and support charging through a USB-C connector.
The design should include a suitable microcontroller, environmental sensor, battery charging circuit, voltage regulation, BLE antenna implementation, battery protection, and programming/debug interface.
The device should support low-power operation and be suitable for a compact handheld enclosure.
The engineering architecture must identify required functional blocks, recommend real manufacturer components, provide datasheet evidence, analyze power requirements, verify engineering constraints, identify missing hardware dependencies, and generate a final architecture package.
Do not assume exact battery runtime, charging current, RF range, sensor accuracy, or PCB dimensions without supporting information.'''
def load(name,default):
 p=ROOT/name;return json.loads(p.read_text()) if p.exists() else default
def save(name,data):(ROOT/name).write_text(json.dumps(data,indent=2,ensure_ascii=False)+'\n')
def call(method,path,body=None,purpose='',live=False):
 ledger=load('QA/api/live_openai_requests.json',[])
 if live and len(ledger)>=30:raise RuntimeError('Live request budget exhausted')
 start=time.time();req=urllib.request.Request(BASE+path,data=None if body is None else json.dumps(body).encode(),headers=HEADERS,method=method)
 try:
  with urllib.request.urlopen(req,timeout=65) as r: status=r.status;raw=r.read()
 except urllib.error.HTTPError as e:status=e.code;raw=e.read()
 except Exception as e:status=0;raw=json.dumps({'error':type(e).__name__}).encode()
 try:data=json.loads(raw)
 except:data={'body_excerpt':raw[:500].decode(errors='replace')}
 result={'id':f'API-{len(load("QA/api/api_test_results.json",[]))+1:03}','method':method,'route':path,'purpose':purpose,'http_status':status,'duration_seconds':round(time.time()-start,3),'timestamp':datetime.datetime.now(datetime.timezone.utc).isoformat(),'response':data}
 results=load('QA/api/api_test_results.json',[]);results.append(result);save('QA/api/api_test_results.json',results)
 if live:ledger.append({'request_number':len(ledger)+1,'purpose':purpose,'model':'gpt-4.1-mini','backend_http_status':status,'upstream_http_status':None,'duration_seconds':result['duration_seconds'],'token_usage':None,'estimated_cost_usd':None,'response_summary':data});save('QA/api/live_openai_requests.json',ledger)
 print(method,path,status,result['duration_seconds'],flush=True);return status,data
if __name__=='__main__':
 call('GET','/api/health',purpose='Backend startup')
 call('GET','/api/ai/config',purpose='Configured model and write-only credential response')
 s,p=call('POST','/api/projects',{'name':'Battery-Powered BLE Environmental Monitoring Device','description':'PCB Architect AI — End-to-End QA Validation; isolated assessment, not production hardware','natural_language_requirements':DESCRIPTION},'Create isolated requested QA project')
 save('QA/artifacts/project.json',p)
 call('GET','/api/projects',purpose='Persisted project list')
 call('PATCH','/api/projects/'+p['id'],{'name':'QA edit attempt'},'Project editing capability')
 call('POST','/api/ai/test',purpose='Real OpenAI authentication/model/text generation probe',live=True)
 call('POST','/api/projects/'+p['id']+'/requirements/analyze',{'text':DESCRIPTION},'Real OpenAI structured engineering requirement extraction',live=True)
 call('GET','/api/projects/'+p['id']+'/requirements',purpose='Inspect generated requirements and assumptions')
