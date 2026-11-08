import {chromium} from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
const out='QA3_Remediation';const project=JSON.parse(fs.readFileSync('/private/tmp/pcb-qa3-remediation-final/main_project.json')).project_id;
const browser=await chromium.launch();const results=[];
for(const state of ['final','stale']){
 const context=await browser.newContext({viewport:{width:1440,height:900}});const page=await context.newPage();
 if(state==='stale')await context.route('http://127.0.0.1:3252/api/**',async r=>{const response=await r.fetch({url:r.request().url().replace(':3252',':3253')});await r.fulfill({response});});
 await page.goto('http://127.0.0.1:5173/#/system-diagram',{waitUntil:'networkidle'});await page.locator('#project-switch').selectOption(project);
 await page.getByLabel('Diagram type').waitFor();const button=page.getByRole('button',{name:/Open current revision/});
 if(state==='final'){
  await button.waitFor();await button.click();await page.locator('.react-flow__node').first().waitFor();
  const nodes=await page.locator('.react-flow__node').count();const header=await page.getByRole('heading',{name:/SYSTEM_OVERVIEW · revision/}).innerText();
  await page.screenshot({path:out+'/screenshots/final-current-diagram-loaded.png',fullPage:true});results.push({state,status:nodes>0?'PASS':'FAIL',nodes,header});
 }else results.push({state,status:await button.count()===0?'PASS':'FAIL',note:'Stale-only workspace offers no current diagram'});
 if(state==='stale')await context.unrouteAll({behavior:'ignoreErrors'});await context.close();
}
await browser.close();fs.writeFileSync(out+'/regression/current_diagram_browser_results.json',JSON.stringify(results,null,2));
const main=JSON.parse(fs.readFileSync(out+'/regression/browser_test_results.json'));fs.copyFileSync(out+'/regression/browser_test_results.json',out+'/logs/attempts/browser-before-ready-wait.json');main.diagrams=results;main.notes=['Initial supplemental current-diagram probe queried button count before workspace loading finished; rerun waits for the Diagram type control. The 160 completed layout checks were unchanged.'];fs.writeFileSync(out+'/regression/browser_test_results.json',JSON.stringify(main,null,2));console.log(JSON.stringify(results));
