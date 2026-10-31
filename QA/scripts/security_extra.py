from qa_api import *
r=load('QA/api/api_test_results.json',[]);other=next(x['response']['id'] for x in r if x['purpose']=='Dedicated isolation target');pre='/api/projects/'+other
payload={'category':'TEST','title':'<script>window.__qaInjected=1</script>','description':'Controlled QA renderer escaping probe, not a product requirement','requirement_type':'TEXT','target':None,'unit':None,'minimum':None,'maximum':None,'tolerance':None,'priority':'OPTIONAL'}
s,w=call('POST',pre+'/requirements',{'content':payload},'Controlled stored-text escaping probe in isolation target')
save('QA/artifacts/xss_probe.json',{'project_id':other,'payload':payload['title'],'requirement_id':w['requirements'][0]['id'] if s==201 else None})
call('POST','/api/projects',{},'Reject missing mandatory project fields')
call('GET','/api/projects/not-a-uuid',purpose='Reject invalid project ID')
call('PUT','/api/ai/config',{'config':{'provider':'OPENAI','base_url':'http://untrusted.invalid/v1','model':'gpt-4.1-mini','structured_output':'JSON_SCHEMA'},'api_key':''},'Reject insecure provider URL without replacing current secret configuration')
call('GET','/api/ai/config',purpose='Invalid provider update is atomic and credential is write-only')
