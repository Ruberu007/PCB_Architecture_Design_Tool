import {chromium} from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
const root=process.cwd(),out=root+'/QA3_Remediation';
const project=JSON.parse(fs.readFileSync('/private/tmp/pcb-qa3-remediation-final/main_project.json')).project_id;
const nav=fs.readFileSync(root+'/frontend/src/routes/navigation.ts','utf8');
const routes=[...nav.matchAll(/\{\s*path: '([^']+)',[\s\S]*?label: '([^']+)',\s*title: '([^']+)'/g)].map(m=>({path:m[1],title:m[3]}));
const viewports=[{width:390,height:844},{width:768,height:1024},{width:1280,height:800},{width:1440,height:900},{width:1920,height:1080}];
const browser=await chromium.launch();const checks=[],events=[],diagrams=[];
for(const state of ['final','stale']) {
 const context=await browser.newContext();const page=await context.newPage();let route='';
 if(state==='stale') await context.route('http://127.0.0.1:3252/api/**',async r=>{const response=await r.fetch({url:r.request().url().replace(':3252',':3253')});await r.fulfill({response});});
 const active=new Set();let activity=Date.now();
 page.on('request',r=>{if(r.url().includes('/api/')){active.add(r);activity=Date.now();}});
 for(const event of ['requestfinished','requestfailed'])page.on(event,r=>{active.delete(r);activity=Date.now();});
 async function ready(){
  const start=Date.now();activity=Date.now();
  while(Date.now()-start<60000){
   const loading=await page.locator('main').innerText().then(t=>/\bLoading\b|Connecting to the backend/i.test(t));
   if(!loading&&active.size===0&&Date.now()-activity>600)return;
   await page.waitForTimeout(100);
  }
  throw new Error('Workspace data did not finish loading');
 }
 page.on('pageerror',e=>events.push({state,route,kind:'pageerror',message:e.message}));
 page.on('console',m=>{if(m.type()==='error')events.push({state,route,kind:'console',message:m.text()});});
 page.on('response',r=>{if(r.status()>=500)events.push({state,route,kind:'http5xx',status:r.status(),url:r.url()});});
 await page.goto('http://127.0.0.1:5173/',{waitUntil:'networkidle'});await page.locator('#project-switch').selectOption(project);
 for(const viewport of viewports) {
  await page.setViewportSize(viewport);
  for(const r of routes) {
   route=r.path;const before=events.length;
   await page.goto('http://127.0.0.1:5173/#'+route,{waitUntil:'networkidle'});
   await page.getByRole('heading',{name:r.title,exact:true}).first().waitFor({timeout:10000});
   await ready();
   if(route==='/components'&&state==='final')await page.locator('.component-candidate-grid article').nth(1).waitFor();
   const metrics=await page.evaluate(()=>{
    const scrollContainer=e=>{for(let p=e.parentElement;p&&p!==document.body;p=p.parentElement){if(/auto|scroll|hidden/.test(getComputedStyle(p).overflowX))return true;}return false;};
    const clipped=[...document.querySelectorAll('main button,main a,main select,[role=tab]')].filter(e=>{const r=e.getBoundingClientRect();return r.width&&r.height&&(r.right>innerWidth+1||r.left<-1)&&!scrollContainer(e);}).map(e=>e.textContent.trim().slice(0,70));
    const escaped=[...document.querySelectorAll('.component-candidate-grid article')].flatMap(a=>[...a.querySelectorAll('button')].filter(b=>{const x=b.getBoundingClientRect(),y=a.getBoundingClientRect();return x.width&&(x.left<y.left-1||x.right>y.right+1);}).map(b=>b.textContent.trim()));
    return {loaded:! /\bLoading\b/.test(document.querySelector('main')?.innerText||''),candidate_cards:document.querySelectorAll('.component-candidate-grid article').length,viewport:innerWidth,document_width:document.documentElement.scrollWidth,clipped,escaped_candidate_actions:escaped,raw_epoch_visible:/\d+\s+s since Unix epoch UTC/.test(document.querySelector('main')?.innerText||'')};
   });
   const status=metrics.loaded&&metrics.document_width<=viewport.width+1&&!metrics.clipped.length&&!metrics.escaped_candidate_actions.length&&!metrics.raw_epoch_visible&&events.length===before?'PASS':'FAIL';
   const result={state,route,...viewport,...metrics,status};checks.push(result);
   fs.writeFileSync(out+'/regression/browser_test_results.partial.json',JSON.stringify({checks,events},null,2));
   if(['/components','/verification?view=completeness','/component-selection','/system-diagram','/engineering-requirements'].includes(route)||status==='FAIL') {
    const file=`screenshots/${state}-${viewport.width}-${route.replace(/[^a-zA-Z0-9]/g,'_')||'dashboard'}.png`;await page.screenshot({path:out+'/'+file,fullPage:true});result.screenshot=file;
   }
  }
 }
 route='/system-diagram';await page.setViewportSize({width:1440,height:900});await page.goto('http://127.0.0.1:5173/#/system-diagram',{waitUntil:'networkidle'});
 await page.getByLabel('Diagram type').waitFor();
 const open=page.getByRole('button',{name:/Open current revision/});
 if(await open.count()){await open.click();await page.locator('.react-flow__node').first().waitFor();diagrams.push({state,status:'PASS',nodes:await page.locator('.react-flow__node').count()});}
 else diagrams.push({state,status:state==='stale'?'PASS':'FAIL',note:'No current snapshot offered'});
 if(state==='stale') await context.unrouteAll({behavior:'ignoreErrors'});
 await context.close();
}
await browser.close();const result={routes:routes.length,viewports,states:['final','stale'],checks,events,diagrams,summary:{passed:checks.filter(r=>r.status==='PASS').length,failed:checks.filter(r=>r.status==='FAIL').length}};
fs.writeFileSync(out+'/regression/browser_test_results.json',JSON.stringify(result,null,2));console.log(JSON.stringify({summary:result.summary,events,diagrams}));
