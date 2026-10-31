import { chromium } from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
const phase=process.argv[2]||'after';
const base=phase==='before'?'http://127.0.0.1:5174/':'http://127.0.0.1:5173/';
const root='docs/frontend-refinement';
const routes=['/','/requirements','/engineering-requirements','/reference-architectures','/architecture-comparison','/functional-blocks','/power-architecture','/components','/component-selection','/verification','/traceability','/system-diagram','/ai-settings','/project-settings',...(phase==='after'?['/verification?view=completeness','/final-engineering-package']:[])];
const browser=await chromium.launch({headless:true});
const page=await browser.newPage(); const errors=[];page.on('pageerror',e=>errors.push(e.message));
if(phase==='before') await page.route('http://127.0.0.1:3150/**',async route=>{const response=await route.fetch({headers:{...route.request().headers(),origin:'http://127.0.0.1:5173'}});await route.fulfill({response,headers:{...response.headers(),'access-control-allow-origin':'http://127.0.0.1:5174'}});});
const response=await page.request.post('http://127.0.0.1:3150/api/projects',{headers:{'x-pcb-client':'desktop-v1'},data:{name:'Frontend refinement QA fixture',description:'Isolated UI regression fixture; no engineering approvals.',natural_language_requirements:'User intent: battery-powered monitoring device. Electrical values unknown.'}});
if(!response.ok())throw Error('Project fixture failed '+response.status());const project=await response.json();
await page.goto(base,{waitUntil:'networkidle'});await page.locator('#project-switch').selectOption(project.id);
const results=[];
for(const size of (phase==='before'?[{width:1440,height:900}]:[{width:1440,height:900},{width:1280,height:800},{width:768,height:1024},{width:390,height:844}])){
 await page.setViewportSize(size);
 for(const route of routes){await page.goto(base+'#'+route,{waitUntil:'networkidle'});await page.locator('main h1').first().waitFor();await page.waitForTimeout(150);const file=`screenshots/${phase}-${size.width}-${route==='/'?'dashboard':route.slice(1).replaceAll(/[^\w-]/g,'_')}.png`;await page.screenshot({path:`${root}/${file}`,fullPage:true});const overflow=await page.evaluate(()=>({viewport:innerWidth,width:document.documentElement.scrollWidth}));results.push({route,size,file,overflow,pass:overflow.width<=overflow.viewport});}
}
fs.writeFileSync(`${root}/${phase}-browser.json`,JSON.stringify({project:project.id,results,errors},null,2));await browser.close();console.log(JSON.stringify({phase,captures:results.length,overflow:results.filter(r=>!r.pass),errors}));
