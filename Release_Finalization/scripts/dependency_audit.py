from pathlib import Path
import json,urllib.request,time
root=Path(__file__).resolve().parents[2]
meta=json.loads(Path('/private/tmp/release-desktop-metadata.json').read_text());packages={('crates.io',x['name'],x['version']) for x in meta['packages'] if x.get('source')}
lock=json.loads((root/'frontend/package-lock.json').read_text())
for path,x in lock['packages'].items():
 if path and not x.get('dev'):packages.add(('npm',x.get('name') or path.split('node_modules/')[-1],x['version']))
packages=sorted(packages);query={'queries':[{'package':{'ecosystem':e,'name':n},'version':v} for e,n,v in packages]}
request=urllib.request.Request('https://api.osv.dev/v1/querybatch',data=json.dumps(query).encode(),headers={'Content-Type':'application/json'},method='POST')
try:
 with urllib.request.urlopen(request,timeout=60) as r:result=json.load(r)
 findings=[{'ecosystem':e,'name':n,'version':v,'advisory_ids':[a['id'] for a in res.get('vulns',[])]} for (e,n,v),res in zip(packages,result['results']) if res.get('vulns')]
 out={'status':'FINDINGS_REQUIRE_REVIEW' if findings else 'PASS_NO_KNOWN_ADVISORY_MATCHES','service':'OSV official batch API','checked_packages':len(packages),'scope':'Full desktop Cargo graph (including build/other-platform dependencies) and frontend production packages; matches require applicability review','findings':findings}
except Exception as e:out={'status':'BLOCKED','reason':type(e).__name__,'checked_packages':0,'service':'OSV official batch API'}
(root/'Release_Finalization/evidence/dependency_audit.json').write_text(json.dumps(out,indent=2));print(json.dumps(out))
