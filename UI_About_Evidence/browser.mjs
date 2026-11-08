import {chromium} from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
const out=process.argv[2];const browser=await chromium.launch();const page=await browser.newPage();const errors=[];page.on('pageerror',e=>errors.push(e.message));page.on('console',m=>{if(m.type()==='error')errors.push(m.text())});const results=[];
for(const [width,height] of [[390,844],[768,1024],[1280,800],[1440,900],[1920,1080]]){
 await page.setViewportSize({width,height});await page.goto('http://127.0.0.1:5184/#/');const trigger=page.getByRole('button',{name:'About & Acknowledgements'});await trigger.scrollIntoViewIfNeeded();
 if(width===390||width===1440)await page.screenshot({path:`${out}/footer-${width}.png`});
 await trigger.focus();await page.keyboard.press('Enter');const dialog=page.getByRole('dialog',{name:'About PCB Architect AI'});await dialog.waitFor();
 const box=await dialog.boundingBox();const overflow=await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth);const close=dialog.getByRole('button',{name:'Close details'});const cb=await close.boundingBox();
 for(const url of ['https://github.com/Ruberu007','https://protonest.co']){const a=dialog.getByRole('link',{name:url});if(await a.getAttribute('href')!==url||await a.getAttribute('rel')!=='noopener noreferrer'||await a.getAttribute('target')!=='_blank')throw Error('link');}
 await page.keyboard.press('Shift+Tab');const trapped=await dialog.evaluate(el=>el.contains(document.activeElement));
 if(width===390||width===1440)await page.screenshot({path:`${out}/about-${width}.png`});
 const scrollable=await dialog.locator('.detail-body').evaluate(el=>({client:el.clientHeight,scroll:el.scrollHeight,overflow:getComputedStyle(el).overflowY}));
 await page.keyboard.press('Escape');await dialog.waitFor({state:'hidden'});const restored=await trigger.evaluate(el=>el===document.activeElement);
 await trigger.click();await close.click();await dialog.waitFor({state:'hidden'});
 const pass=!overflow&&box.x>=0&&box.y>=0&&box.x+box.width<=width+1&&box.y+box.height<=height+1&&cb.y>=0&&cb.y+cb.height<=height&&restored&&trapped;
 results.push({width,height,status:pass?'PASS':'FAIL',dialog:box,scrollable,focus_restored:restored,focus_trapped:trapped,document_overflow:overflow});
}
const routes=['requirements','engineering-requirements','reference-architectures','architecture-comparison','functional-blocks','power-architecture','components','component-selection','verification','verification?view=completeness','traceability','system-diagram'];const navigation=[];
for(const route of routes){await page.goto(`http://127.0.0.1:5184/#/${route}`);await page.getByRole('button',{name:'About & Acknowledgements'}).waitFor();await page.waitForTimeout(250);navigation.push({route,heading:await page.locator('h1').innerText(),status:await page.locator('main').isVisible()?'PASS':'FAIL'});}
await page.setViewportSize({width:390,height:844});await page.getByRole('button',{name:'Open navigation',exact:true}).click();const mobile=await page.getByRole('navigation',{name:'Engineering navigation',exact:true}).isVisible();await page.keyboard.press('Escape');
await browser.close();const result={responsive:results,navigation,mobile_navigation:mobile,console_errors:errors};fs.writeFileSync(`${out}/browser_results.json`,JSON.stringify(result,null,2));console.log(JSON.stringify(result));if(results.some(x=>x.status!=='PASS')||errors.length||!mobile)process.exit(1);
