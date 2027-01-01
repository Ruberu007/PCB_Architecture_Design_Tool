// QA3 DEF-007: which diagram does "Open current revision" load? Disposable QA3 backend only.
// Usage: node def007_browser.mjs <projectId> <api_base> [app_url]
import { chromium } from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
import path from 'node:path';
const ROOT = path.resolve(decodeURIComponent(path.dirname(new URL(import.meta.url).pathname)), '../..');
const Q = path.join(ROOT, 'QA3');
const [P, API, appArg] = process.argv.slice(2);
const APP = appArg || 'http://127.0.0.1:5173/';
const manifestFile = path.join(Q, 'screenshots/screenshot_index.json');
const shots = JSON.parse(fs.readFileSync(manifestFile, 'utf8'));
const H = { 'X-PCB-Client': 'desktop-v1', 'Content-Type': 'application/json' };
const api = async (m, p, b) => { const r = await fetch(`${API}/api/projects/${P}/${p}`, { method: m, headers: H, body: b ? JSON.stringify(b) : undefined }); return [r.status, await r.json().catch(() => null)]; };
const ws = async () => (await api('GET', 'diagrams'))[1];
const gen = async (type) => { const w = await ws(); return api('POST', 'diagrams/generate', { actor: 'QA3 engineer', expected_fingerprint: w.fingerprint, expected_revision: null, input: { diagram_type: type, diagram_id: null } }); };
const results = [];
const browser = await chromium.launch({ headless: true });
const page = await (await browser.newContext({ viewport: { width: 1440, height: 900 } })).newPage();
let opened = [];
page.on('request', (r) => { const m = r.url().match(/\/diagrams\/(DIAG-[0-9a-f-]+)(\?|$)/); if (m && r.method() === 'GET') opened.push(m[1]); });
let shuffle = null;
await page.route(/\/api\/projects\/[^/]+\/diagrams$/, async (route) => {
  const resp = await route.fetch(); const body = await resp.json();
  if (shuffle && Array.isArray(body.diagrams)) body.diagrams = shuffle(body.diagrams);
  await route.fulfill({ response: resp, json: body });
});
async function shot(name, tc, status, desc) {
  const file = `screenshots/${String(shots.length + 1).padStart(3, '0')}_def007r2_${name}_1440x900.png`;
  await page.screenshot({ path: path.join(Q, file), fullPage: true });
  shots.push({ id: `SS3-${String(shots.length + 1).padStart(3, '0')}`, file, page: 'System Diagram', route: '/system-diagram', viewport: '1440x900', test_case: tc, result: status, description: desc });
  fs.writeFileSync(manifestFile, JSON.stringify(shots, null, 1));
}
async function openCurrent(type) {
  opened = [];
  await page.goto('about:blank');
  await page.goto(APP + '#/system-diagram', { waitUntil: 'networkidle' });
  await page.locator('#project-switch').selectOption(P).catch(() => {});
  await page.waitForTimeout(1200);
  await page.getByLabel('Diagram type').first().selectOption(type).catch(() => {});
  await page.waitForTimeout(500);
  const btn = page.getByRole('button', { name: /Open current revision/i });
  if (!(await btn.count())) return { button: null, opened: null };
  const text = await btn.first().innerText(); opened = [];
  await btn.first().click(); await page.waitForTimeout(1500);
  return { button: text, opened: opened.at(-1) || null, header: ((await page.locator('main').innerText()).match(/revision \d+[^\n]{0,60}/i) || [null])[0] };
}
const summary = (w, type) => w.diagrams.filter((d) => d.diagram_type === type).map((d) => ({ id: d.id, rev: d.revision, lifecycle: d.lifecycle_status, current_fp: d.source_fingerprint === w.fingerprint, created_at: d.created_at }));
const t_ = (x) => x.includes('since Unix epoch') ? parseFloat(x) * 1000 : Date.parse(x);
const expectNewest = (w, type) => { const c = summary(w, type).filter((d) => d.lifecycle !== 'STALE' && d.current_fp); return c.sort((a, b) => t_(b.created_at) - t_(a.created_at) || b.rev - a.rev)[0]; };
function rec(id, title, expected, actual, ok, note = '') { results.push({ test_id: id, title, expected_result: expected, actual_result: actual, status: ok === null ? 'INFO' : ok ? 'PASS' : 'FAIL', notes: note, related_qa2_defect: 'DEF-007', milestone: 12, category: 'Defect', execution_type: 'BROWSER (real Chromium + real pcb-server, disposable DB)' }); console.log(ok ? 'PASS' : 'FAIL', id, title); }

// 1-2. Prepared state (QA3-DEF007-PREP): approved overview now STALE + one newly generated current overview.
let w = await ws();
const d1 = expectNewest(w, 'SYSTEM_OVERVIEW');
let o = await openCurrent('SYSTEM_OVERVIEW');
await shot('01_current_plus_stale', 'QA3-DEF007-01', o.opened === d1?.id ? 'PASS' : 'FAIL', 'Stale approved SYSTEM_OVERVIEW + newly generated current overview');
rec('QA3-DEF007-01', 'Current diagram opened, not the stale approved baseline', d1?.id, { ...o, diagrams: summary(w, 'SYSTEM_OVERVIEW') }, !!d1 && o.opened === d1.id);
// 3. Shuffled backend order (reverse and stale-last).
for (const [k, fn] of [['reverse', (a) => [...a].reverse()], ['stale_last', (a) => [...a.filter((d) => d.source_fingerprint === w.fingerprint), ...a.filter((d) => d.source_fingerprint !== w.fingerprint)]], ['stale_first', (a) => [...a.filter((d) => d.source_fingerprint !== w.fingerprint), ...a.filter((d) => d.source_fingerprint === w.fingerprint)]]]) {
  shuffle = fn; o = await openCurrent('SYSTEM_OVERVIEW'); shuffle = null;
  await shot(`03_shuffled_${k}`, 'QA3-DEF007-03', o.opened === d1?.id ? 'PASS' : 'FAIL', `Workspace response order intercepted: ${k}`);
  rec(`QA3-DEF007-03-${k}`, `Selection independent of backend array order (${k})`, d1?.id, o, o.opened === d1?.id);
}
// 4. Multiple current revisions: generate another overview > 1 s later; newest must win.
await new Promise((r) => setTimeout(r, 1500));
const [g2, d2] = await gen('SYSTEM_OVERVIEW');
o = await openCurrent('SYSTEM_OVERVIEW');
await shot('04_two_current_newest', 'QA3-DEF007-04', o.opened === d2?.id ? 'PASS' : 'FAIL', 'Two current overviews; newest expected');
rec('QA3-DEF007-04', 'Newest of several current diagrams is opened', d2?.id, { generate: g2, ...o }, o.opened === d2?.id);
// 5. Same-second generation (created_at has 1 s resolution; revision equal; tie broken by random UUID?).
let tie = []; for (let i = 0; i < 4; i++) { const [, d] = await gen('SYSTEM_OVERVIEW'); tie.push(d?.id); }
w = await ws();
const tieSummary = summary(w, 'SYSTEM_OVERVIEW').filter((d) => tie.includes(d.id));
const sameSecond = new Set(tieSummary.map((d) => d.created_at)).size < tieSummary.length;
o = await openCurrent('SYSTEM_OVERVIEW');
await shot('05_same_second_tie', 'QA3-DEF007-05', o.opened === tie.at(-1) ? 'PASS' : 'FAIL', 'Four overviews generated back-to-back; last generated expected');
rec('QA3-DEF007-05', 'Back-to-back generations (same-second created_at) open the most recently generated diagram', tie.at(-1), { generated_in_order: tie, created_at: tieSummary, same_second_collision: sameSecond, ...o }, o.opened === tie.at(-1),
  'Frontend sort: created_at (1-second resolution) desc, revision desc, then id.localeCompare on a random UUID.');
// 6. Different diagram type with no valid current diagram (all stale).
o = await openCurrent('FUNCTIONAL_ARCHITECTURE');
const txt = await page.locator('main').innerText();
await shot('06_no_current', 'QA3-DEF007-06', o.button === null ? 'PASS' : 'FAIL', 'FUNCTIONAL_ARCHITECTURE: only stale diagrams exist');
rec('QA3-DEF007-06', 'No valid current diagram: no stale baseline offered as current', 'no Open current revision button', { ...o, stale_mentioned: /STALE/i.test(txt) }, o.button === null);
await browser.close();
fs.writeFileSync(path.join(Q, 'frontend/def007_browser_results.json'), JSON.stringify(results, null, 1));
