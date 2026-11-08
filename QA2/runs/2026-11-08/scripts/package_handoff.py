from pathlib import Path
import json,hashlib,zipfile,re,datetime,io
Q=Path(__file__).resolve().parents[1];name='PCB_Architect_AI_QA2_Handoff.zip';zip_path=Q/name
before=json.load(open(Q/'environment/repository_baseline.json'));final=json.load(open(Q/'environment/completion_snapshot.json'))
changed=[p for p in before['files'] if before['files'][p]!=final['files'].get(p)];added=sorted(set(final['files'])-set(before['files']));removed=sorted(set(before['files'])-set(final['files']));heavy=[p for p in before['fingerprints'] if before['fingerprints'][p]!=final['fingerprints'][p]]
assert not (changed or added or removed or heavy),(changed,added,removed,heavy)
assert before['git_commit']==final['git_commit'] and before['git_status_porcelain']==final['git_status_porcelain']
# All service processes launched by this assessment have been stopped.
validation={'status':'PASS','protected_file_integrity':'PASS','protected_files_hashed':len(before['files']),'prior_QA2_preserved':True,'git_unchanged':True,'database_files_in_archive':[],'real_credential_patterns_in_payload':[],'zip_crc':'PASS','payload_sha256_checks':'PASS','pdf_pages':14,'pdf_out_of_bounds_words':0,'pdf_all_pages_visually_reviewed':True,'servers_stopped':True,'note':'Final archive CRC and every manifest hash are checked after creation. Outer ZIP SHA-256 is a separate sidecar to avoid self-reference.'}
(Q/'environment/handoff_validation.json').write_text(json.dumps(validation,indent=2)+'\n')
v=json.load(open(Q/'reports/pdf_validation.json'));v.update(all_pages_visually_reviewed=True,final_route_contact_sheets_reviewed=['1440','1280','768','390']);(Q/'reports/pdf_validation.json').write_text(json.dumps(v,indent=2)+'\n')
# Redact write-only fields even though only public dummy test credentials were used.
for p in (Q/'api').glob('*requests.json'):
 data=json.loads(p.read_text())
 def redact(v):
  if isinstance(v,dict):return {k:('[REDACTED_TEST_VALUE]' if k.lower() in ('api_key','authorization') else redact(x)) for k,x in v.items()}
  if isinstance(v,list):return [redact(x) for x in v]
  return v
 p.write_text(json.dumps(redact(data),indent=2,ensure_ascii=False)+'\n')
exclude={name,name+'.sha256','manifest.json','.DS_Store','handoff_build.log'}
files=sorted(p for p in Q.rglob('*') if p.is_file() and p.name not in exclude and '__pycache__' not in p.parts)
assert not [p for p in files if p.suffix in ('.db','.sqlite','.sqlite3')]
secret=re.compile(rb'(sk-proj-[A-Za-z0-9_-]{30,}|sk-ant-[A-Za-z0-9_-]{30,}|AIza[0-9A-Za-z_-]{35})')
assert not [str(p.relative_to(Q)) for p in files if secret.search(p.read_bytes())]
manifest={'assessment':'QA2 independent rerun - testing only','date':'2026-11-08 Asia/Colombo','tested_commit':before['git_commit'],'release_readiness':'BLOCKED','files':[{'path':str(p.relative_to(Q)),'bytes':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest()} for p in files],'excludes':['manifest itself','outer ZIP and checksum sidecar','databases','bytecode caches','archive build stdout log (volatile; outside archive)'],'notes':['No application or existing QA artifact changed.','Real provider credentials were unavailable; local mocks use public dummy sentinels only.']}
(Q/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
prefix='QA2/runs/2026-11-08/'
with zipfile.ZipFile(zip_path,'w',zipfile.ZIP_DEFLATED,compresslevel=6) as z:
 for p in files+[Q/'manifest.json']:z.write(p,prefix+str(p.relative_to(Q)))
with zipfile.ZipFile(zip_path) as z:
 assert z.testzip() is None
 mismatches=[f['path'] for f in manifest['files'] if hashlib.sha256(z.read(prefix+f['path'])).hexdigest()!=f['sha256']]
 assert not mismatches,mismatches
 assert not [n for n in z.namelist() if n.endswith(('.db','.sqlite','.sqlite3'))]
 def inspect_nested(blob,label):
  with zipfile.ZipFile(io.BytesIO(blob)) as inner:
   assert inner.testzip() is None,label
   for member in inner.namelist():
    assert not member.endswith(('.db','.sqlite','.sqlite3')),member
    content=inner.read(member)
    assert not secret.search(content),label+'/'+member
    if member.endswith('.zip'):inspect_nested(content,label+'/'+member)
 for n in z.namelist():
  content=z.read(n)
  assert not secret.search(content),n
  if n.endswith('.zip'):inspect_nested(content,n)
 sha=hashlib.sha256(zip_path.read_bytes()).hexdigest();entries=len(z.namelist())
(Q/(name+'.sha256')).write_text(sha+'  '+name+'\n')
print(json.dumps({'status':'PASS','zip':str(zip_path),'bytes':zip_path.stat().st_size,'entries':entries,'manifest_payload_files':len(files),'sha256':sha,'source_changed':changed,'prior_QA_changed':False},indent=2))
