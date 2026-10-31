import re,json,platform,subprocess
from pathlib import Path
R=Path(__file__).resolve().parents[2]
nav=(R/'frontend/src/routes/navigation.ts').read_text();routes=re.findall(r"path: '([^']+)'",nav)
api=[]
for p in (R/'crates/server/src').rglob('*.rs'):
 s=p.read_text()
 for m in re.finditer(r'\.route\(\s*"([^"\n]+)"\s*,\s*([^;]{1,450}?)\)',s,re.S):
  path,call=m.groups()
  if not path.startswith('/api/'):continue
  methods=re.findall(r'\b(get|post|put|patch|delete)\s*\(',call)
  for method in dict.fromkeys(methods or ['DYNAMIC']):api.append(dict(method=method.upper(),route=path,source=str(p.relative_to(R)),authentication='Local loopback Host, Origin allowlist, X-PCB-Client; no user identity authentication',expected_request='See typed extractor/input in source',expected_response='Typed JSON or format-specific export; actual tests recorded separately',test_status='NOT_RUN'))
# Preserve dynamic route registrations explicitly instead of pretending the regex expands loops.
dynamic=[]
for p in (R/'crates/server/src').rglob('*.rs'):
 s=p.read_text()
 if 'format!("/api/' in s or 'format!(\n' in s and 'route(' in s:dynamic.append(str(p.relative_to(R)))
tables=[]
for p in sorted((R/'crates/server/migrations').glob('*.sql')):tables+=re.findall(r'CREATE TABLE(?: IF NOT EXISTS)?\s+(\w+)',p.read_text(),re.I)
pages=[]
for p in sorted((R/'frontend/src/pages').glob('*.tsx')):pages.append(str(p.relative_to(R)))
buttons=[]
for p in sorted((R/'frontend/src/components').rglob('*.tsx')):
 s=p.read_text();labels=re.findall(r'<(?:button|Button)[^>]*>\s*([^<>{\n][^<>{]*?)\s*</(?:button|Button)>',s)
 if labels:buttons.append((str(p.relative_to(R)),[l.strip() for l in labels]))
(R/'QA/api/api_inventory.json').write_text(json.dumps({'static_endpoints':api,'dynamic_registration_sources_requiring_expansion':dynamic},indent=2))
env={'application':'PCB Architect AI','git_commit':subprocess.check_output(['git','rev-parse','HEAD'],cwd=R,text=True).strip(),'git_branch':subprocess.check_output(['git','branch','--show-current'],cwd=R,text=True).strip(),'os':platform.platform(),'rust':subprocess.check_output(['rustc','--version'],text=True).strip(),'node':'v24.19.0','package_manager':'npm (package-lock.json; direct bundled Node for configured scripts)','database':'Isolated sqlite:///private/tmp/pcb-e2e-qa-20261025.db','backend':'http://127.0.0.1:3150','frontend':'http://127.0.0.1:5173','ai_provider':'OpenAI','model':'gpt-4.1-mini','test_date':'2026-10-25 Asia/Colombo'}
(R/'QA/inventory/environment.json').write_text(json.dumps(env,indent=2))
text='# Application inventory\n\nSource commit: '+env['git_commit']+' on '+env['git_branch']+'\n\n## Frontend routes\n\n'+'\n'.join('- `'+r+'`' for r in routes)+'\n\n## Page implementations\n\n'+'\n'.join('- '+p for p in pages)+'\n\n## Discovered controls and forms\n\n'+'\n'.join('- '+p+': '+', '.join(labels) for p,labels in buttons)+'\n\n## API registrations\n\nStatic endpoint inventory: ../api/api_inventory.json. Dynamic registration sources are separately identified; regex-discovered endpoints are not a claim of exhaustive method expansion.\n\n## Database tables\n\n'+'\n'.join('- '+t for t in tables)+'\n\n## Background services and exports\n\nManufacturer research and component research; verification run worker; engineering package queue; AI probe/analysis semaphores. Exports include M11 CSV/JSON, M12 SVG/PNG/JSON/CSV and frozen PDF/ZIP packages.\n\n## Automated tests\n\nRust workspace unit/integration suites; frontend Vitest/jsdom suites; opt-in synthetic live API fixtures. Real Chromium QA navigation is separate from jsdom.\n\n## Nested tabs\n\nVerification: Requirement Verification, Hardware Completeness. Traceability: Overview, Matrix, Graph, Paths, Components, Evidence, Verification, Completeness, Change Impact, Issues, Review, History, Export. System Diagram: five diagram types, Engineering Review, Final Package. Additional runtime-discovered tabs are recorded in browser audit.\n'
(R/'QA/inventory/application_inventory.md').write_text(text)
print('routes',len(routes),'static method/route registrations',len(api),'tables',len(tables))
