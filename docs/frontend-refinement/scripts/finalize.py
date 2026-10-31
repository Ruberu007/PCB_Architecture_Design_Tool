from pathlib import Path
import json,re,hashlib,shutil,subprocess
root=Path('docs/frontend-refinement')
a=json.loads((root/'after-browser.json').read_text());b=json.loads((root/'before-browser.json').read_text());inter=json.loads((root/'interactions.json').read_text());diagram=json.loads((root/'diagram-browser.json').read_text())
assert len(a['results'])==64 and all(r['pass'] for r in a['results']) and not a['errors']
assert len(inter['checks'])==41 and all(r['pass'] for r in inter['checks']) and not inter['errors']
assert len(diagram['checks'])==7 and not diagram['errors']
logs=root/'logs';logs.mkdir(exist_ok=True)
for name in ['rust-tests','frontend-tests','diagram-integration','lint','build','fmt','check','clippy','browser','interactions','diagram-browser']:
 src=Path('/private/tmp/refinement-'+name+'.log');shutil.copyfile(src,logs/(name+'.log'))
rust=(logs/'rust-tests.log').read_text();frontend=(logs/'frontend-tests.log').read_text();integration=(logs/'diagram-integration.log').read_text()
assert not re.search(r'test result: FAILED',rust)
counts=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored',rust)
assert sum(int(c[0]) for c in counts)==186
assert re.search(r'Tests\s+92 passed',frontend)
assert re.search(r'Tests\s+1 passed',integration)
assert not (logs/'lint.log').read_text().strip()
images=[]
for p in sorted((root/'screenshots').glob('*.png')):
 context=next((r for r in a['results']+b['results'] if r['file']==str(p.relative_to(root))),None)
 images.append({'file':p.name,'bytes':p.stat().st_size,'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'scope': 'Baseline committed frontend' if p.name.startswith('before-') else 'Synthetic approved engineering fixture' if p.name.startswith('synthetic-') else 'Actual browser UI against isolated QA project','route':context['route'] if context else None,'viewport':context['size'] if context else None})
(root/'screenshots/index.json').write_text(json.dumps(images,indent=2)+'\n')
summary={'date':'2026-11-01 Asia/Colombo','rust':{'passed':186,'ignored':5},'frontend':{'passed':92,'skipped':12},'explicit_diagram_package_integration':{'passed':1},'typescript':'PASS','eslint':'PASS','production_build':'PASS','cargo_fmt':'PASS','cargo_check':'PASS','cargo_clippy_all_targets_all_features':'PASS','responsive':{'checks':64,'viewports':['1440x900','1280x800','768x1024','390x844'],'document_overflow':0,'uncaught_browser_errors':0},'browser_interactions':41,'populated_diagram_browser_checks':7,'screenshots':len(images),'paid_ai_calls':0,'original_qa':'Preserved','database':'Isolated /private/tmp/pcb-refinement.db; separate synthetic M12 fixture','identity_restart_persistence':json.loads((root/'persistence.json').read_text())}
(root/'validation.json').write_text(json.dumps(summary,indent=2)+'\n')
lines=['# Before / after comparison','','Actual committed-source desktop captures compared with final 1440px captures. These are isolated QA fixtures, so IDs may differ; comparisons concern UI behavior and layout, not engineering design equivalence.','','| Page | Before | After | Change and result |','|---|---|---|---|']
changes={'/':'Health metrics, twelve milestones, prerequisite guidance and scoped activity.','/requirements':'Analysis readiness and connected review/identity navigation.','/engineering-requirements':'Readable table, sort and pagination; existing review preserved.','/power-architecture':'Bounded responsive input navigation; original overflow fixed.','/project-settings':'Editable revision-checked persisted identity.','/ai-settings':'Sanitized quota errors and nullable usage snapshot.','/system-diagram':'Responsive artifact/canvas/inspector; native selection and existing review retained.'}
for old in b['results']:
 new=next(r for r in a['results'] if r['route']==old['route'] and r['size']['width']==1440)
 lines.append(f"| `{old['route']}` | [Before]({old['file']}) | [After]({new['file']}) | {changes.get(old['route'],'Grouped navigation, typography, status and responsive boundaries; existing domain workbench reused.')} Route/overflow PASS. |")
lines+=['','New direct views have no fabricated before image:','','- [Hardware Completeness](screenshots/after-1440-verification_view_completeness.png): previously accessed inside Verification.','- [Final Engineering Package](screenshots/after-1440-final-engineering-package.png): previously embedded in System Diagram.','','## Populated synthetic diagrams','','These screenshots use existing synthetic software-test baselines, not verified real component designs.']
for image in images:
 if image['file'].startswith('synthetic-'):lines.append(f"- [{image['file']}](screenshots/{image['file']})")
lines+=['','## Tab screenshots','','35 actual read-only tab captures are indexed in `screenshots/index.json`. Before-tab images were not separately recaptured in this phase; the prior QA screenshot set remains available. No unseen before-tab comparison is claimed.','','## Responsive result','','16 route/view entries × four requested viewport sizes = 64 checks, all without document overflow or uncaught page exceptions. Contact sheets for all four sizes were visually inspected. Internal table overflow remains intentional.']
(root/'before_after_comparison.md').write_text('\n'.join(lines)+'\n')
report=root/'FRONTEND_REFINEMENT_REPORT.md';s=report.read_text();s += f"\n## Final validation summary\n\n186 Rust tests passed (5 opt-in fixtures ignored); 92 frontend tests passed (12 opt-in tests skipped); the separately enabled diagram/package integration passed. TypeScript, ESLint, production build, rustfmt, cargo check and clippy passed. Chromium: 64 responsive route checks, 41 interactions and 7 populated diagram checks passed; {len(images)} screenshots retained. No paid AI calls.\n";report.write_text(s)
# Fingerprint changed tracked source without accessing user data or credentials.
files=subprocess.check_output(['git','diff','--name-only'],text=True).splitlines()+['crates/server/migrations/0013_project_identity.sql','frontend/src/components/engineering/EngineeringState.tsx','frontend/src/components/engineering/WorkflowProgress.tsx']
(root/'source_fingerprints.json').write_text(json.dumps({f:hashlib.sha256(Path(f).read_bytes()).hexdigest() for f in files},indent=2)+'\n')
print(json.dumps(summary,indent=2))
