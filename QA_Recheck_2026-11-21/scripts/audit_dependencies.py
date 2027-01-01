from pathlib import Path
import json,urllib.request
root=Path.cwd();out=Path('/private/tmp/pcb-recheck-20261121')
meta=json.loads((out/'desktop-metadata.json').read_text())
packages={('crates.io',p['name'],p['version']) for p in meta['packages'] if p.get('source')}
lock=json.loads((root/'frontend/package-lock.json').read_text())
for path,p in lock['packages'].items():
 if path:packages.add(('npm',p.get('name') or path.split('node_modules/')[-1],p['version']))
packages=sorted(packages);findings=[]
try:
 for start in range(0,len(packages),150):
  batch=packages[start:start+150]
  req=urllib.request.Request('https://api.osv.dev/v1/querybatch',data=json.dumps({'queries':[{'package':{'ecosystem':e,'name':n},'version':v} for e,n,v in batch]}).encode(),headers={'Content-Type':'application/json'},method='POST')
  with urllib.request.urlopen(req,timeout=45) as response:results=json.load(response)['results']
  for (e,n,v),res in zip(batch,results):
   if res.get('vulns'):findings.append({'ecosystem':e,'package':n,'version':v,'advisories':[a['id'] for a in res['vulns']]})
 report={'status':'FINDINGS_REQUIRE_APPLICABILITY_REVIEW' if findings else 'NO_MATCHES','date':'2026-11-21','packages_checked':len(packages),'scope':'Desktop Cargo graph and all frontend npm lockfile dependencies including development tools','findings':findings}
except Exception as error:report={'status':'BLOCKED','reason':type(error).__name__,'partial_findings':findings}
(out/'dependency-audit.json').write_text(json.dumps(report,indent=2));print(json.dumps(report,indent=2))
