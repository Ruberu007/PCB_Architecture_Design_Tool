import getpass,urllib.request,urllib.error,json,time,datetime
from qa_api import load,save
key=getpass.getpass('OpenAI diagnostic credential (hidden input): ')
for method,path,body,purpose in [('GET','models/gpt-4.1-mini',None,'Direct authenticated model availability'),('POST','chat/completions',{'model':'gpt-4.1-mini','messages':[{'role':'user','content':'Reply QA_OK only.'}],'max_tokens':16},'One bounded direct text probe to distinguish quota from transient limits')]:
 ledger=load('QA/api/live_openai_requests.json',[])
 if len(ledger)>=30:raise SystemExit('Budget exhausted')
 req=urllib.request.Request('https://api.openai.com/v1/'+path,headers={'Authorization':'Bearer '+key,'Content-Type':'application/json'},data=None if body is None else json.dumps(body).encode(),method=method);t=time.time()
 try:
  with urllib.request.urlopen(req,timeout=35) as r:status=r.status;v=json.load(r)
 except urllib.error.HTTPError as e:status=e.code;v=json.load(e)
 except Exception as e:status=0;v={'error':{'type':type(e).__name__}}
 summary={'error_code':v.get('error',{}).get('code'),'error_type':v.get('error',{}).get('type'),'model_id':v.get('id') if method=='GET' else v.get('model'),'text':v.get('choices',[{}])[0].get('message',{}).get('content'),'usage':v.get('usage')}
 ledger.append({'request_number':len(ledger)+1,'purpose':purpose,'model':'gpt-4.1-mini','upstream_http_status':status,'duration_seconds':round(time.time()-t,3),'response_summary':summary,'token_usage':v.get('usage'),'estimated_cost_usd':None});save('QA/api/live_openai_requests.json',ledger);print(status,json.dumps(summary),flush=True)
