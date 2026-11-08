import {chromium} from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
const out='docs/qa2-remediation';
const b=await chromium.launch();const p=await b.newPage();const results=[];const errors=[];p.on('pageerror',e=>errors.push(e.message));
await p.goto('http://127.0.0.1:5173/#/reference-architectures',{waitUntil:'networkidle'});
await p.locator('#project-switch').selectOption('28a44e03-7fe9-47e8-adb0-d6f4505df8ad');
await p.locator('.research-card').first().waitFor();
for(const width of [390,768,1440,1920]){
 await p.setViewportSize({width,height:900});
 await p.getByRole('tab',{name:/Sources/}).click();
 await p.waitForTimeout(150);
 const m=await p.evaluate(()=>({width:innerWidth,document:document.documentElement.scrollWidth,cards:document.querySelectorAll('.research-card').length,overflow:[...document.querySelectorAll('main *')].filter(e=>e.getBoundingClientRect().right>innerWidth+1).map(e=>({tag:e.tagName,cls:e.className,text:e.textContent.slice(0,100),right:e.getBoundingClientRect().right})).slice(0,15)}));
 await p.screenshot({path:`${out}/screenshots/research-${width}.png`,fullPage:true});results.push({test:'populated-research',...m,status:m.document<=width?'PASS':'FAIL'});
}
fs.writeFileSync(`${out}/browser-results.json`,JSON.stringify({results,errors},null,2));console.log(JSON.stringify({results,errors}));await b.close();
