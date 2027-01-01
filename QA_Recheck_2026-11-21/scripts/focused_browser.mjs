import {chromium} from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
const out='/private/tmp/pcb-recheck-20261121';
const address=fs.readFileSync(out+'/backend-address.txt','utf8').trim();
const project=JSON.parse(fs.readFileSync(out+'/databases/main_project.json')).project_id;
const browser=await chromium.launch(); const page=await browser.newPage(); const errors=[];const checks=[];
page.on('pageerror',e=>errors.push(e.message));
await page.addInitScript(address=>{Object.defineProperty(window,'__PCB_DESKTOP__',{value:{apiBaseUrl:'http://'+address,sessionToken:'recheck-fixture-session',version:'0.1.0',firstRun:false}})},address);
function check(name,ok,details){checks.push({name,status:ok?'PASS':'FAIL',details});if(!ok)throw new Error(name);}
try {
 await page.goto('http://127.0.0.1:5173/#/components',{waitUntil:'networkidle'});
 await page.locator('#project-switch').selectOption(project);
 await page.locator('.component-candidate-grid article').nth(1).waitFor({timeout:30000});
 check('Actual synthetic component data loaded',true,{cards:await page.locator('.component-candidate-grid article').count(),project});
 for (const width of [390,1440]) {
  await page.setViewportSize({width,height:900});
  check('Loaded candidate layout at '+width,await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
  if(width===390){
   const box=await page.getByRole('heading',{name:'Component recommendations',exact:true}).last().boundingBox();
   check('Mobile panel title retains a readable width',box.width>=200 && box.height<100,box);
  }
  await page.screenshot({path:out+'/components-'+width+'.png',fullPage:true});
 }
 await page.goto('http://127.0.0.1:5173/#/system-diagram',{waitUntil:'networkidle'});
 await page.getByRole('button',{name:/Open current revision/}).first().click();
 await page.locator('.react-flow__node').first().waitFor();
 check('Approved system diagram opens with actual nodes',(await page.locator('.react-flow__node').count())>0,{nodes:await page.locator('.react-flow__node').count()});
 await page.screenshot({path:out+'/diagram-1440.png',fullPage:true});
 await page.goto('http://127.0.0.1:5173/#/ai-settings',{waitUntil:'networkidle'});
 await page.getByLabel(/API base URL/).fill('https://api.openai.com/v1');
 await page.getByLabel('Model name').fill('gpt-5.5-pro');
 let saves=0;page.on('request',r=>{if(r.method()==='PUT'&&r.url().endsWith('/api/ai/config'))saves++});
 await page.getByRole('button',{name:'Save configuration'}).click();
 await page.getByRole('alert').filter({hasText:'Re-enter the API key before saving'}).waitFor();
 check('Blank OpenAI key rejected before any save request',saves===0);
 await page.screenshot({path:out+'/blank-key-validation.png',fullPage:true});
 const base='http://'+address;
 check('Desktop health rejects missing session token',(await page.request.get(base+'/api/health')).status()===401);
 check('Desktop health accepts fixture session token',(await page.request.get(base+'/api/health',{headers:{Authorization:'Bearer recheck-fixture-session','X-PCB-Client':'desktop-v1'}})).status()===200);
 check('Desktop endpoint rejects untrusted origin',(await page.request.get(base+'/api/projects',{headers:{Authorization:'Bearer recheck-fixture-session','X-PCB-Client':'desktop-v1',Origin:'https://untrusted.test'}})).status()===403);
} finally {
 await browser.close();fs.writeFileSync(out+'/focused-browser-results.json',JSON.stringify({checks,errors},null,2));
}
console.log(JSON.stringify({checks:checks.length,failed:checks.filter(x=>x.status==='FAIL').length,errors}));
if(errors.length||checks.some(x=>x.status==='FAIL'))process.exit(1);
