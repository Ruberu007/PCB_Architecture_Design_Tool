from qa_api import *
import urllib.request,hashlib
p=load('QA/artifacts/project.json',{})['id'];pre='/api/projects/'+p
_,w=call('GET',pre+'/diagrams',purpose='Read current partial traceability projection')
ids=[]
for kind in ['SYSTEM_OVERVIEW','FUNCTIONAL_ARCHITECTURE','COMPONENT_ARCHITECTURE','POWER_DISTRIBUTION','INTERFACE_ARCHITECTURE']:
 s,d=call('POST',pre+'/diagrams/generate',{'actor':'QA presentation tester','expected_fingerprint':w['fingerprint'],'expected_revision':None,'input':{'diagram_type':kind,'diagram_id':None}},'Generate actual partial source diagram; not final approval')
 if s==200:ids.append(d['id'])
save('QA/artifacts/diagram_ids.json',ids)
exports=[]
if ids:
 id=ids[0];_,detail=call('GET',pre+'/diagrams/'+id,purpose='Inspect exact artifact/provenance and validation')
 d=detail['diagram'];layout=d['layout'];first=next(iter(layout['positions']),None)
 if first:
  layout['positions'][first]['x']+=31
  call('PATCH',pre+'/diagrams/'+id+'/layout',{'actor':'QA layout tester','expected_fingerprint':w['fingerprint'],'expected_revision':d['revision'],'input':layout},'Save controlled node-position change as a new revision')
 call('GET',pre+'/diagrams/'+id+'/history',purpose='Immutable layout revision history')
 call('POST',pre+'/diagrams/'+id+'/approve',{'actor':'QA tester','expected_fingerprint':w['fingerprint'],'expected_revision':2,'input':{'decision':'APPROVE','rationale':'Negative test must reject incompatible baseline context','acknowledge_boundaries':True}},'Reject diagram approval with incomplete prerequisites')
 for fmt in ['svg','png','json','csv']:
  req=urllib.request.Request(BASE+pre+'/diagrams/'+id+'/export?format='+fmt,headers=HEADERS)
  try:
   with urllib.request.urlopen(req,timeout=40) as r:data=r.read();status=r.status
  except urllib.error.HTTPError as e:status=e.code;data=e.read()
  file=ROOT/'QA/artifacts'/('partial_system_overview.'+fmt);file.write_bytes(data)
  sig={'svg':b'<svg','png':b'\x89PNG','json':b'{','csv':b'node_id'}[fmt]
  exports.append({'format':fmt,'http_status':status,'file':str(file.relative_to(ROOT)),'sha256':hashlib.sha256(data).hexdigest(),'signature_valid':data.startswith(sig),'scope':'Partial unapproved architecture only'})
call('POST',pre+'/engineering-package/generate',{'actor':'QA tester','expected_fingerprint':w['fingerprint'],'expected_revision':None,'input':{}},'Reject final package generation without approved final baseline')
save('QA/api/export_results.json',exports)
# Capture actual security responses without writing authorization headers.
security=[]
for label,path,headers in [('Missing client header','/api/projects',{}),('Rejected Origin','/api/projects',dict(HEADERS,Origin='https://untrusted.invalid')),('Path traversal unknown export',pre+'/engineering-package/..%2F..%2Fetc%2Fpasswd/download?format=zip',HEADERS)]:
 try:
  with urllib.request.urlopen(urllib.request.Request(BASE+path,headers=headers),timeout=10) as r:status=r.status;body=r.read()
 except urllib.error.HTTPError as e:status=e.code;body=e.read()
 security.append({'case':label,'status':status,'result':'PASS' if status>=400 else 'FAIL','response_excerpt':body.decode(errors='replace')[:250]})
other={'name':'QA project isolation target','description':'Disposable cross-project negative tests','natural_language_requirements':'Isolation test only'}
_,op=call('POST','/api/projects',other,'Dedicated isolation target')
if ids:
 s,v=call('GET','/api/projects/'+op['id']+'/diagrams/'+ids[0],purpose='Actual diagram ID must not cross project boundaries')
 security.append({'case':'Cross-project diagram lookup','status':s,'result':'PASS' if s>=400 else 'FAIL'})
s,v=call('GET','/api/projects/'+op['id']+'/functional-blocks/BLOCK-001',purpose='Actual block ID cross-project negative lookup')
security.append({'case':'Cross-project functional block lookup','status':s,'result':'PASS' if s>=400 else 'FAIL','limitation':'A 404 may reflect an unsupported individual GET; workspace ownership checked separately'})
save('QA/api/security_results.json',security)
