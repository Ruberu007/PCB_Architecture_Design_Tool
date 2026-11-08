import { chromium } from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import { marked } from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/marked/lib/marked.esm.js';
import fs from 'node:fs';
const Q = '/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/QA2';
const md = fs.readFileSync(Q + '/reports/PCB_Architect_AI_QA2_Report.md', 'utf8');
const keys = [['078_main_diagram_SYSTEM_OVERVIEW.png','QA2-DEF-007: System Diagram opens stale revision'],['132_main_responsive_390_reference-architectures.png','QA2-DEF-008: 390 px overflow, Reference Architectures'],['145_special_ai_settings_quota_error.png','BUG-002: quota error (mock)'],['147_special_ai_settings_usage_tokens.png','BUG-005: token usage (mock)'],['149_special_footer_bug004.png','BUG-004: footer'],['063_main_project-settings.png','BUG-001: editable project identity'],['030_main_power-architecture.png','BUG-003: Power Architecture (no overflow)'],['173_special_mock_ai_drafts_invented_numeric.png','QA2-DEF-012/013: invented numeric draft and duplicates (mock)'],['172_special_xss_probe_requirement_visible.png','Escaping probe rendered literally']];
const imgs = keys.filter(([f]) => fs.existsSync(`${Q}/screenshots/${f}`)).map(([f, c]) => `<figure><img src="data:image/png;base64,${fs.readFileSync(`${Q}/screenshots/${f}`).toString('base64')}"><figcaption>${c} — QA2/screenshots/${f}</figcaption></figure>`).join('');
const html = `<!doctype html><html><head><meta charset="utf-8"><title>PCB Architect AI QA2 Report</title><style>
body{font:9.5pt/1.45 -apple-system,Helvetica,Arial,sans-serif;color:#1d2b38;margin:0}
h1{font-size:22pt;color:#183248;border-bottom:3px solid #087d89;padding-bottom:8px}h2{font-size:14pt;color:#087d89;margin-top:22px;break-after:avoid}h3{font-size:11pt}
table{border-collapse:collapse;width:100%;margin:8px 0;font-size:8pt;break-inside:auto}th,td{border:1px solid #cdd9e1;padding:4px 5px;vertical-align:top;text-align:left;word-break:break-word}th{background:#edf3f7}tr{break-inside:avoid}
code{font-size:8pt;background:#f1f4f7;padding:0 2px}figure{break-inside:avoid;margin:10px 0}figure img{max-width:100%;max-height:230mm;border:1px solid #cdd9e1}figcaption{font-size:8pt;color:#536577}
</style></head><body>${marked.parse(md)}<h2>Appendix — key screenshots</h2>${imgs}</body></html>`;
const b = await chromium.launch(); const p = await b.newPage();
await p.setContent(html, { waitUntil: 'load' });
await p.pdf({ path: Q + '/reports/PCB_Architect_AI_QA2_Report.pdf', format: 'A4', margin: { top: '16mm', bottom: '16mm', left: '14mm', right: '14mm' }, printBackground: true, displayHeaderFooter: true, headerTemplate: '<div></div>', footerTemplate: '<div style="font-size:7pt;width:100%;padding:0 14mm;color:#536577;display:flex;justify-content:space-between"><span>PCB Architect AI · QA2 independent validation · 1 Nov 2026</span><span><span class="pageNumber"></span>/<span class="totalPages"></span></span></div>' });
await b.close(); console.log('pdf ok');
