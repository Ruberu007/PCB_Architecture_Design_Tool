// Uses the disposable serve_diagram_fixture after diagrams.integration.test.tsx.
// Appends an adversarial stale entry to the browser response; detail remains live Rust API data.
import { chromium } from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
const {project_id:project}=JSON.parse(fs.readFileSync('/private/tmp/pcb-m12-fixture.json'));
const out='docs/qa2-remediation';
const b=await chromium.launch();const p=await b.newPage({viewport:{width:1440,height:900}});
const errors=[],opened=[];let expected;
p.on('pageerror',e=>errors.push(e.message));
await p.route('http://127.0.0.1:3251/api/**',async route=>{
 const request=route.request();const url=request.url().replace('http://127.0.0.1:3251','http://127.0.0.1:3142');
 const response=await route.fetch({url});
 if(url.endsWith(`/projects/${project}/diagrams`)){
  const w=await response.json();expected=w.diagrams.find(d=>d.diagram_type==='SYSTEM_OVERVIEW'&&d.source_fingerprint===w.fingerprint&&d.lifecycle_status!=='STALE');
  w.diagrams.push({...expected,id:'ZZZ-adversarial-stale',revision:999,lifecycle_status:'STALE',source_fingerprint:'old'});
  await route.fulfill({response,json:w});
 }else{if(url.includes(`/projects/${project}/diagrams/`))opened.push(url);await route.fulfill({response});}
});
await p.goto('http://127.0.0.1:5173/#/system-diagram',{waitUntil:'networkidle'});
await p.locator('#project-switch').selectOption(project);
await p.getByRole('button',{name:/Open current revision/}).click();
await p.locator('.react-flow__node').first().waitFor();
const nodes=await p.locator('.react-flow__node').count();
const correct=opened.some(url=>url.endsWith(`/diagrams/${expected.id}`))&&!opened.some(url=>url.includes('ZZZ-adversarial-stale'));
await p.screenshot({path:`${out}/screenshots/current-diagram.png`,fullPage:true});
const result={status:correct&&nodes>0&&errors.length===0?'PASS':'FAIL',expected:expected.id,opened,nodes,errors,scope:'Live synthetic Rust fixture with stale-last browser response injection'};
fs.writeFileSync(`${out}/diagram-browser-results.json`,JSON.stringify(result,null,2));console.log(JSON.stringify(result));await b.close();
