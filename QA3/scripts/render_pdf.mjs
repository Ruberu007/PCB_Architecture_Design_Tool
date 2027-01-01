// QA3: render the Markdown report to PDF with Chromium (no external converter available).
// Usage: node render_pdf.mjs <report.md> <out.pdf>
import { chromium } from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
import path from 'node:path';
import { pathToFileURL } from 'node:url';
const [src, out] = process.argv.slice(2);
const md = fs.readFileSync(src, 'utf8');
const esc = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;');
const inline = (s) => esc(s).replace(/`([^`]+)`/g, '<code>$1</code>').replace(/\*\*([^*]+)\*\*/g, '<b>$1</b>').replace(/\[([^\]]+)\]\(([^)]+)\)/g, '$1');
const base = path.dirname(path.resolve(src));
let html = '', i = 0; const L = md.split('\n');
while (i < L.length) {
  const l = L[i];
  if (/^#{1,4} /.test(l)) { const n = l.match(/^#+/)[0].length; html += `<h${n}>${inline(l.slice(n + 1))}</h${n}>`; i++; continue; }
  if (/^!\[/.test(l)) { const m = l.match(/!\[([^\]]*)\]\(([^)]+)\)/); html += `<figure><img src="${pathToFileURL(path.resolve(base, m[2])).href}"><figcaption>${esc(m[1])}</figcaption></figure>`; i++; continue; }
  if (/^\|/.test(l)) { const rows = []; while (i < L.length && /^\|/.test(L[i])) rows.push(L[i++]); const cells = (r) => r.replace(/^\||\|$/g, '').split('|').map((c) => c.trim());
    html += '<table><tr>' + cells(rows[0]).map((c) => `<th>${inline(c)}</th>`).join('') + '</tr>' + rows.slice(2).map((r) => '<tr>' + cells(r).map((c) => `<td>${inline(c)}</td>`).join('') + '</tr>').join('') + '</table>'; continue; }
  if (/^\s*[*-] /.test(l)) { html += '<ul>'; while (i < L.length && /^\s*[*-] /.test(L[i])) { const ind = /^\s{2,}/.test(L[i]); html += `<li${ind ? ' class="sub"' : ''}>${inline(L[i].replace(/^\s*[*-] /, ''))}</li>`; i++; } html += '</ul>'; continue; }
  if (/^\d+\. /.test(l)) { html += '<ol>'; while (i < L.length && /^\d+\. /.test(L[i])) html += `<li>${inline(L[i++].replace(/^\d+\. /, ''))}</li>`; html += '</ol>'; continue; }
  if (/^---/.test(l)) { html += '<hr>'; i++; continue; }
  if (l.trim() === '') { i++; continue; }
  html += `<p>${inline(l)}</p>`; i++;
}
const page = `<!doctype html><html><head><meta charset="utf-8"><style>
body{font-family:-apple-system,Helvetica,Arial,sans-serif;font-size:10.5px;color:#1a1a1a;line-height:1.45;margin:0}
h1{font-size:22px;border-bottom:3px solid #1f3a5f;padding-bottom:6px;color:#1f3a5f}h2{font-size:15px;color:#1f3a5f;margin-top:18px;border-bottom:1px solid #ccd}h3{font-size:12px}
table{border-collapse:collapse;width:100%;margin:6px 0;page-break-inside:auto}th,td{border:1px solid #bbc;padding:3px 5px;vertical-align:top;text-align:left}th{background:#e8edf4}tr{page-break-inside:avoid}
code{font-family:Menlo,monospace;font-size:9.5px;background:#f1f3f6;padding:0 2px}figure{margin:8px 0;page-break-inside:avoid}img{max-width:100%;max-height:520px;border:1px solid #ccd}figcaption{font-size:9px;color:#555}
li.sub{margin-left:16px}</style></head><body>${html}</body></html>`;
const tmp = out.replace(/\.pdf$/, '.render.html');
fs.writeFileSync(tmp, page);
const b = await chromium.launch(); const p = await b.newPage();
await p.goto(pathToFileURL(tmp).href, { waitUntil: 'load' });
await p.pdf({ path: out, format: 'A4', margin: { top: '16mm', bottom: '16mm', left: '14mm', right: '14mm' }, printBackground: true,
  displayHeaderFooter: true, headerTemplate: '<div style="font-size:7px;width:100%;text-align:center;color:#777">PCB Architect AI — QA3 Independent Post-Remediation QA Report — commit d6f0cfe</div>',
  footerTemplate: '<div style="font-size:7px;width:100%;text-align:center;color:#777">Page <span class="pageNumber"></span> / <span class="totalPages"></span></div>' });
await b.close(); fs.unlinkSync(tmp);
console.log('pdf', fs.statSync(out).size);
