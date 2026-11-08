from pathlib import Path
import json,urllib.request,urllib.error,time
Q=Path(__file__).resolve().parents[1];base='http://127.0.0.1:3250';requests=[];cases=[]
def call(method,path,body=None):
 req=urllib.request.Request(base+path,data=json.dumps(body).encode() if body is not None else None,headers={'X-PCB-Client':'desktop-v1','Content-Type':'application/json'},method=method);t=time.monotonic()
 try:
  with urllib.request.urlopen(req,timeout=40) as r:status=r.status;data=json.load(r)
 except urllib.error.HTTPError as e:status=e.code;data=json.load(e)
 requests.append({'method':method,'route':path,'status':status,'duration_seconds':time.monotonic()-t,'response':data});return status,data
main=json.load(open(Q/'environment/main_project.json'))['id'];mock=json.load(open(Q/'environment/mock_project.json'))['id']
ids={}
for name,key in [('QA2 — Empty-state fixture','empty'),('<img src=x onerror="window.__qa2xss=true">','xss')]:
 s,p=call('POST','/api/projects',{'name':name,'description':'QA2 disposable security/empty-state fixture. Not product data.','natural_language_requirements':'Controlled UI security fixture; no engineering specifications.'});assert s==201;ids[key]=p['id']
content={'category':'OTHER','title':'<img src=x onerror="window.__qa2xss=true">','description':'Literal escaping probe only','requirement_type':'TEXT','target':{'kind':'TEXT','value':'test fixture'},'unit':None,'tolerance':None,'minimum':None,'maximum':None,'priority':'LOW'}
call('POST','/api/projects/'+ids['xss']+'/requirements',{'content':content})
s,d=call('GET','/api/projects/'+main+'/requirements');original=d['requirements'][0]
call('POST','/api/projects/'+ids['empty']+'/requirements',{'content':{**content,'title':'Separate QA2 isolation fixture'}})
s,d=call('GET','/api/projects/'+main+'/requirements');same=any(r==original for r in d['requirements'])
cases.append({'id':'SEC-PROJECT-ISOLATION','category':'Security','status':'PASS' if same else 'FAIL','title':'Same local requirement ID in another disposable project does not change main requirement'})
for i,url in enumerate(['http://127.0.0.1:3250/api/health','https://user:password@example.invalid/a.pdf','file:///etc/passwd']):
 s,d=call('POST','/api/projects/'+ids['empty']+'/sources/import',{'requirement_ids':['REQ-001'],'urls':[url]});cases.append({'id':'SEC-URL-'+str(i),'category':'Security','status':'PASS' if 400<=s<500 else 'FAIL','title':'Unsafe source URL rejected','http':s})
(Q/'environment/browser_projects.json').write_text(json.dumps({'main':main,'mock':mock,**ids},indent=2)+'\n');(Q/'security/api_security.json').write_text(json.dumps({'cases':cases,'requests':requests},indent=2)+'\n')
