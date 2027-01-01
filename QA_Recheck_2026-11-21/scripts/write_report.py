from pathlib import Path
import json,re,shutil,hashlib,subprocess,collections,html
root=Path.cwd();src=Path('/private/tmp/pcb-recheck-20261121');dest=root/'QA_Recheck_2026-11-21';dest.mkdir(exist_ok=True)
def load(name):return json.loads((src/name).read_text())
def totals(name):
 text=(src/name).read_text();matches=re.findall(r'test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored',text)
 return dict(zip(['passed','failed','ignored'],[sum(int(x[i]) for x in matches) for i in range(3)]))
rust=totals('rust-tests.log');rest=totals('desktop-restore.log');browser=load('browser_release_results.json');focused=load('focused-browser-results.json');workflow=load('workflow/harness_results.json')
assert all(x['status']=='PASS' for x in browser['checks']) and not browser['console_errors']
assert all(x['status']=='PASS' for x in focused['checks']) and not focused['errors']
assert load('export-validation.json')['failed']==0
assert '106 passed' in (src/'frontend-tests-final.log').read_text()
assert '2 passed' in (src/'frontend-real-api-tests.log').read_text()
assert not any(x['status']=='FAIL' for x in workflow)
protected=json.loads((root/'Release_Finalization/initial_state.json').read_text())['protected_hashes']
changed=[p for p,h in protected.items() if not (root/p).is_file() or hashlib.sha256((root/p).read_bytes()).hexdigest()!=h]
assert not changed
report={
'date':'2026-11-21','product':'PCB Architect AI 0.1.0','assessment':'FUNCTIONAL_CHECKS_PASSED_WITH_OPEN_RELEASE_SECURITY_AND_COVERAGE_GATES',
'scope':'Current working tree, isolated SQLite databases, deterministic AI/manufacturer mocks, real local HTTP and Chromium browser. This is not a certification of all possible workflows, hardware correctness, or production security.',
'source':load('environment.json'),
'checks':{'rust_workspace':rust,'added_desktop_recovery_tests':rest,'rust_total_passed':rust['passed']+rest['passed'],'frontend_standard':{'passed':106,'skipped':12},'frontend_real_http_opt_in':{'passed':2,'previously_skipped_cases_executed':2},'frontend_unique_total_passed':108,'remaining_frontend_opt_in_cases_not_executed':10,'typescript':'PASS','eslint':'PASS','strict_workspace_clippy':'PASS','new_desktop_recovery_target_clippy':'PASS','macos_release_cargo_check':'PASS','production_frontend_build':'PASS','rust_format':'PASS','frontend_format':'PASS','version_consistency':'PASS_0.1.0','browser_route_viewport_checks':{'passed':len(browser['checks']),'failed':0,'viewports':[390,768,1280,1440,1920],'routes':16,'console_errors':[]},'browser_about_dialog_checks':len(browser['about']),'mobile_navigation':'PASS','focused_browser_checks':len(focused['checks']),'workflow_assertions':dict(collections.Counter(x['status'] for x in workflow)),'full_workflow_passed_assertions':len([x for x in workflow if x['category']=='Workflow' and x['status']=='PASS']),'exports':{'passed':13,'failed':0},'disposable_database_integrity':{'databases':len(load('database-integrity.json')),'failed':0},'protected_files_unchanged':len(protected),'existing_installer_integrity':load('installer-integrity.json')},
'fixes_during_recheck':[
{'id':'RECHECK-001','status':'FIXED_IN_SOURCE_TESTED','problem':'Invalid/obsolete saved AI configuration, including a formerly saved blank OpenAI key, could abort desktop startup before Settings became accessible.','change':'Restore failures are recoverable; app startup continues with AI unconfigured. Existing OS credential entry is left untouched; no saved values are logged. Valid credentials still restore.','files':['desktop/src/main.rs','desktop/src/provider_restore.rs','crates/server/tests/desktop_restore.rs'],'validation':'2 recovery tests, strict Clippy and current macOS release compile check passed.'},
{'id':'RECHECK-002','status':'FIXED_IN_SOURCE_BROWSER_VERIFIED','problem':'At 390px, component panel actions squeezed the heading into a narrow multi-line column even though the document had no horizontal overflow.','change':'Panel heading text occupies a full row at widths at most 540px.','files':['frontend/src/styles.css'],'validation':'Actual populated component cards and title width checked in Chromium, then all 80 responsive checks repeated.'},
{'id':'RECHECK-003','status':'UPDATED_TEST_AND_PASSED','problem':'Opt-in real API UI fixture assumed the previous default Chat protocol, probe text, and hidden upstream bodies.','change':'Explicitly select legacy Chat for its mock; assert current probe text and visible URL/401/body with credential redaction.','files':['frontend/src/test/server.integration.test.tsx'],'validation':'2 tests passed with real Axum HTTP and a local mock upstream.'}],
'previous_fix_revalidated':{'problem':'Blank key saves for OPENAI_COMPATIBLE targeting api.openai.com could replace a stored key and omit Authorization.','status':'SOURCE_GUARD_AND_ATOMIC_UPDATE_AND_HEADER_REGRESSIONS_PASSED','packaged_installers_include_guard':False},
'open_items':[
{'id':'OPEN-001','severity':'HIGH','status':'RELEASE_SECURITY_GATE_OPEN','description':'Fresh OSV scan matched 20 locked package/version records across 1074 checked records. These include maintenance notices and dev-tool findings, not 20 proven exploitable application vulnerabilities. Bundled libsqlite3-sys and Linux GLib remain material review/remediation gates.','evidence':['dependency-audit.json','advisory-details.json','dependency-applicability.json']},
{'id':'OPEN-002','severity':'HIGH','status':'INSTALLER_REBUILD_REQUIRED','description':'The November 11 installer archive matches d8bebd81a129d941c5354eafb1deff7d0b340289 and does not contain the later blank-key guard or new recovery/layout fixes. No new installers were produced, installed or launched during this recheck. Older Windows/Linux lifecycle evidence was reviewed but is not a fresh native pass for the working tree.'},
{'id':'OPEN-003','severity':'COVERAGE','status':'LIVE_ACCOUNT_NOT_TESTED','description':'No real key or paid AI request used. Actual provider account access, quota, model permission, OS keychain restoration, and current Windows/Linux native runtime remain unverified here.'},
{'id':'OPEN-004','severity':'COVERAGE','status':'EXPLICITLY_NOT_EXECUTED','description':'5 opt-in Rust fixtures and 10 remaining opt-in frontend cases were not run. One historical harness path for AI-generated numerical interface values is BLOCKED because its mock lacks the schema; it is not counted as passed. Related repository Rust coverage passed.'},
{'id':'OPEN-005','severity':'LOW','status':'PDF_USABILITY_RECOMMENDATION','description':'Generated 48-page handoff was rendered and visually reviewed. No clipped page content was observed in the contact sheets; dense raw JSON sections, sparse diagram sheets, and ASCII substitutions reduce readability. Structured JSON retains canonical source text. No PDF redesign was performed.'}],
'execution_notes':['First cold frontend run: 15 timing/lazy-load failures during two concurrent Rust compilations. Warm rerun under compilation: 2 timeouts. Final standard run after compilation: 106 passed with unchanged test time limits; these attempts are retained, not suppressed.','Initial browser fixture mistakenly paired desktop bootstrap headers with a bare development router; CORS errors were fixture setup errors. Corrected fixture used the production desktop transport wrapper and a synthetic session token. All final loaded checks passed.','Bundled Poppler emitted Fontconfig cache warnings. PDF visual review used bundled PDFium as a fallback. No PDF contents were edited.','Only source changes, disposable test data and new QA evidence were written. No production project migrations, credential store reads/writes, commits, pushes, installer replacement, merges or public release were performed.'],
'workflow_not_passed':[{'test_id':x['test_id'],'status':x['status'],'notes':x['notes']} for x in workflow if x['status'] in ['FAIL','BLOCKED']],
'pdf_visual_review':{'pages_rendered_and_contact_reviewed':48,'renderer':'PDFium','source':'synthetic-exports/final_architecture_report.pdf','layout_issue':'No clipped content observed; readability recommendations retained as OPEN-005.'}}
(dest/'report.json').write_text(json.dumps(report,indent=2)+'\n')
# Keep evidence compact; no disposable databases, downloaded package data or real credentials.
for name in ['dependency-audit.json','advisory-details.json','dependency-applicability.json','installer-integrity.json','database-integrity.json','environment.json','browser_release_results.json','focused-browser-results.json','export-validation.json']:
 shutil.copy2(src/name,dest/name)
for sub in ['logs','browser','pdf-review','synthetic-exports','scripts']: (dest/sub).mkdir(exist_ok=True)
for name in ['rust-tests.log','desktop-restore.log','clippy.log','desktop-restore-clippy.log','desktop-check.log','typescript.log','eslint.log','frontend-tests.log','frontend-tests-rerun.log','frontend-tests-final.log','frontend-real-api-tests.log','format.log','format-final.log','production-build-final.log','browser-final.log','focused-browser-final.log','workflow.log']:
 shutil.copy2(src/name,dest/'logs'/name)
for p in src.glob('*.png'):
 if p.name.startswith(('components-','diagram-','blank-key-')):shutil.copy2(p,dest/'browser'/p.name)
 if p.name.startswith('pdf-contact-'):shutil.copy2(p,dest/'pdf-review'/p.name)
for p in (src/'exports').iterdir():
 if p.is_file():shutil.copy2(p,dest/'synthetic-exports'/p.name)
for name in ['browser_recheck.mjs','focused_browser.mjs','audit_dependencies.py','export_validation.py','write_report.py']:
 shutil.copy2(src/name,dest/'scripts'/name)
shutil.copy2(src/'workflow/harness_results.json',dest/'workflow-results.json')
# Human-readable static companion; no hosted page or external service needed.
rows=[('Rust tests',str(report['checks']['rust_total_passed'])+' passed; 5 opt-in fixtures ignored'),('Frontend tests','106 standard + 2 real HTTP passed; 10 opt-in cases remain'),('Loaded browser','80 route/viewport + 5 About + '+str(len(focused['checks']))+' focused checks passed'),('M1–M12 workflow','106 assertions passed; 1 mock path explicitly untested'),('Exports','13 checks passed'),('macOS source','Release compile check passed; app not installed/launched'),('Project data','543 original protected files unchanged')]
body='<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>PCB Architect AI QA recheck — 21 November 2026</title><style>body{font:16px/1.6 system-ui,sans-serif;max-width:960px;margin:36px auto;padding:0 24px;color:#183044}h1,h2{line-height:1.2}table{width:100%;border-collapse:collapse}td,th{padding:10px;text-align:left;border-bottom:1px solid #dce3ea}a{color:#075e9c}.status{background:#fff1cf;padding:16px;border-left:4px solid #ad7100}li{margin:12px 0}</style><h1>PCB Architect AI: software recheck</h1><p>21 November 2026 · Version 0.1.0 · Current working tree</p><p class="status"><strong>Functional checks passed. Production release clearance remains open.</strong> Dependency security review, updated installers, and live-account/native-runtime coverage still require work.</p><h2>Results</h2><table><tr><th>Check</th><th>Result</th></tr>'
for title,result in rows:body+='<tr><td>'+html.escape(title)+'</td><td>'+html.escape(result)+'</td></tr>'
body+='</table><h2>Corrections verified</h2><ul>'
for item in report['fixes_during_recheck']:body+='<li><strong>'+html.escape(item['problem'])+'</strong> '+html.escape(item['change'])+'</li>'
body+='</ul><h2>Open items</h2><ul>'
for item in report['open_items']:body+='<li><strong>'+html.escape(item['id']+' — '+item['status'])+'</strong><br>'+html.escape(item['description'])+'</li>'
body+='</ul><h2>Scope and evidence</h2><p>'+html.escape(report['scope'])+'</p><p>No real API key, paid request, production project change or public release was used.</p><p><a href="report.json">Detailed report</a> · <a href="dependency-applicability.json">Dependency applicability</a> · <a href="browser_release_results.json">Browser results</a> · <a href="workflow-results.json">Workflow results</a></p></html>'
(dest/'report.html').write_text(body)
files=[p for p in dest.rglob('*') if p.is_file() and p.name!='SHA256SUMS.txt']
(dest/'SHA256SUMS.txt').write_text(''.join(hashlib.sha256(p.read_bytes()).hexdigest()+'  '+p.relative_to(dest).as_posix()+'\n' for p in sorted(files)))
print(json.dumps({'report':str(dest/'report.html'),'rust_passed':225,'frontend_passed':108,'browser_checks':len(browser['checks']),'focused_checks':len(focused['checks']),'protected_unchanged':len(protected),'workflow':dict(collections.Counter(x['status'] for x in workflow))},indent=2))
