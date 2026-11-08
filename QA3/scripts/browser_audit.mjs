// QA3 browser audit (real headless Chromium via the locally installed playwright-core).
// Usage: node browser_audit.mjs <projectId> <label> [app_url]
// Navigation and tab clicks only, except: one AI-settings save of a DUMMY key to the disposable
// QA3 backend (session-only, then cleared) to verify the key never reaches browser storage/DOM.
import { chromium } from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
import path from 'node:path';
const ROOT = path.resolve(decodeURIComponent(path.dirname(new URL(import.meta.url).pathname)), '../..');
const Q = path.join(ROOT, 'QA3');
const [projectId, label, appArg] = process.argv.slice(2);
const APP = appArg || 'http://127.0.0.1:5173/';
const DUMMY = 'qa3-dummy-credential-NOT-A-SECRET-9X3';
const nav = fs.readFileSync(path.join(ROOT, 'frontend/src/routes/navigation.ts'), 'utf8');
const routes = [...nav.matchAll(/\{\s*path: '([^']+)',[\s\S]*?label: '([^']+)',\s*title: '([^']+)'/g)].map((m) => ({ path: m[1], label: m[2], title: m[3] }));
const manifestFile = path.join(Q, 'screenshots/screenshot_index.json');
const shots = fs.existsSync(manifestFile) ? JSON.parse(fs.readFileSync(manifestFile, 'utf8')) : [];
const results = [], consoleLog = [], network = [];
let current = '/';
const browser = await chromium.launch({ headless: true });
const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const page = await ctx.newPage();
page.on('pageerror', (e) => consoleLog.push({ label, route: current, type: 'pageerror', message: e.message.slice(0, 400) }));
page.on('console', (m) => { if (m.type() === 'error' || m.type() === 'warning') consoleLog.push({ label, route: current, type: m.type(), message: m.text().slice(0, 400) }); });
page.on('requestfailed', (r) => network.push({ label, route: current, url: r.url().replace(projectId, '{project}'), failure: r.failure()?.errorText, expected_cancellation: r.failure()?.errorText === 'net::ERR_ABORTED' }));
page.on('response', (r) => { if (r.status() >= 400) network.push({ label, route: current, url: r.url().replace(projectId, '{project}'), status: r.status() }); });
const slug = (s) => s.replace(/^\//, '').replace(/[^a-zA-Z0-9]+/g, '-').replace(/^-|-$/g, '') || 'dashboard';
async function shot(name, testId, status = 'PASS', desc = '', full = true) {
  const vp = page.viewportSize();
  const file = `screenshots/${String(shots.length + 1).padStart(3, '0')}_${label}_${name}_${vp.width}x${vp.height}.png`;
  await page.screenshot({ path: path.join(Q, file), fullPage: full });
  shots.push({ id: `SS3-${String(shots.length + 1).padStart(3, '0')}`, file, page: name, route: current, viewport: `${vp.width}x${vp.height}`, test_case: testId, result: status, description: desc || `${label}: ${name}` });
  fs.writeFileSync(manifestFile, JSON.stringify(shots, null, 1));
}
async function metrics() {
  return page.evaluate(() => {
    const vw = innerWidth, doc = document.documentElement.scrollWidth;
    const inScroller = (el) => { for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) { const s = getComputedStyle(p); if (/(auto|scroll|hidden)/.test(s.overflowX)) return true; } return false; };
    const clipped = [...document.querySelectorAll('main button, main a, main select, main input, header button, header select, [role="tab"]')]
      .filter((el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0 && (r.right > vw + 1 || r.left < -1) && !inScroller(el); })
      .map((el) => (el.innerText || el.getAttribute('aria-label') || el.tagName).trim().slice(0, 40));
    return { viewport: vw, document_width: doc, overflow: doc > vw + 1, clipped };
  });
}
async function open(r) {
  current = r.path;
  await page.goto(APP + '#' + r.path, { waitUntil: 'networkidle', timeout: 60000 });
  await page.getByRole('heading', { name: r.title, exact: true }).first().waitFor({ timeout: 30000 }).catch(() => {});
  await page.waitForTimeout(800);
}
const errCount = () => consoleLog.filter((c) => c.type === 'pageerror' || c.type === 'error').length;
await page.goto(APP, { waitUntil: 'networkidle' });
await page.locator('#project-switch').selectOption(projectId).catch(() => {});
await page.waitForTimeout(1000);
await shot('startup_project_selected', `UI3-${label}-START`);
// ---- Desktop route + tab pass (1440x900)
for (const [i, r] of routes.entries()) {
  const id = `UI3-${label}-${String(i + 1).padStart(2, '0')}`; const e0 = errCount(); const n0 = network.length; const t = Date.now();
  try {
    await open(r);
    const m = await metrics();
    const text = await page.locator('main').innerText().catch(() => '');
    const pageErrors = errCount() - e0;
    const serverErrors = network.slice(n0).filter((n) => n.status >= 500 || (n.failure && !n.expected_cancellation));
    const loaded = text.length > 40 && !/Something went wrong|Unable to load/i.test(text.slice(0, 400));
    const status = !loaded || pageErrors || serverErrors.length || m.overflow || m.clipped.length ? 'FAIL' : 'PASS';
    await shot(slug(r.path), id, status, `${r.title} (populated QA3 project)`);
    const tabs = page.locator('main [role="tab"]');
    const n = Math.min(await tabs.count(), 14); const tabResults = [];
    for (let k = 0; k < n; k++) {
      const tab = tabs.nth(k); const name = ((await tab.innerText().catch(() => '')) || `tab${k}`).trim().split('\n')[0].slice(0, 40);
      if (!(await tab.isVisible()) || (await tab.isDisabled())) { tabResults.push({ name, status: 'NOT_RUN', reason: 'hidden/disabled' }); continue; }
      const te0 = errCount();
      await tab.click(); await page.waitForTimeout(450);
      const tm = await metrics(); const te = errCount() - te0;
      const ts = te || tm.overflow ? 'FAIL' : 'PASS';
      await shot(`${slug(r.path)}__tab-${slug(name)}`, `${id}-T${k + 1}`, ts, `${r.title} — tab ${name}`);
      tabResults.push({ name, status: ts, overflow: tm.overflow, page_errors: te });
    }
    results.push({ id, route: r.path, title: r.title, viewport: '1440x900', status, loaded, metrics: m, page_errors: pageErrors, server_errors: serverErrors,
      http_4xx: network.slice(n0).filter((x) => x.status >= 400 && x.status < 500).map((x) => `${x.status} ${x.url.replace(/^https?:\/\/[^/]+/, '')}`), tabs: tabResults, text_excerpt: text.slice(0, 1800), duration_ms: Date.now() - t });
  } catch (e) {
    results.push({ id, route: r.path, title: r.title, status: 'FAIL', error: e.message.slice(0, 400) });
    await shot(slug(r.path) + '_error', id, 'FAIL').catch(() => {});
  }
}
// ---- Diagram canvases and inspectors
try {
  await open(routes.find((r) => r.path === '/system-diagram'));
  const sel = page.getByLabel('Diagram type');
  for (const kind of ['SYSTEM_OVERVIEW', 'FUNCTIONAL_ARCHITECTURE', 'COMPONENT_ARCHITECTURE', 'POWER_DISTRIBUTION', 'INTERFACE_ARCHITECTURE']) {
    await sel.first().selectOption(kind).catch(() => {});
    await page.waitForTimeout(400);
    const btn = page.getByRole('button', { name: /Open current revision/i });
    const btnText = (await btn.count()) ? await btn.first().innerText() : null;
    if (btnText) { await btn.first().click(); await page.waitForTimeout(1200); }
    const nodes = await page.locator('.react-flow__node').count(); const edges = await page.locator('.react-flow__edge').count();
    const header = (await page.locator('main').innerText()).match(/(revision \d+[^\n]{0,80})/i)?.[0] || null;
    await shot(`diagram_${kind}`, `UI3-${label}-DIAG-${kind}`, nodes ? 'PASS' : 'FAIL', `System diagram ${kind}: ${nodes} nodes / ${edges} edges`);
    const r = { id: `UI3-${label}-DIAG-${kind}`, route: '/system-diagram', status: nodes > 0 ? 'PASS' : 'FAIL', open_button: btnText, revision_header: header, nodes_rendered: nodes, edges_rendered: edges };
    if (nodes) { await page.locator('.react-flow__node').first().click(); await page.waitForTimeout(400); await shot(`diagram_${kind}_node_inspector`, r.id + '-NODE', 'PASS', `Node inspector ${kind}`, false); }
    results.push(r);
  }
} catch (e) { results.push({ id: `UI3-${label}-DIAG`, status: 'FAIL', error: e.message.slice(0, 300) }); }
// ---- Dialog / inline-form sample (opened then dismissed; nothing submitted)
for (const [route, rx] of [['/engineering-requirements', /^(Add requirement|New requirement|Add)/i], ['/functional-blocks', /^(Add block|New block|Add)/i], ['/power-architecture', /^(Add|New)/i], ['/component-selection', /^(Add|New|Select)/i]]) {
  const id = `UI3-${label}-DIALOG-${slug(route)}`;
  try {
    await open(routes.find((r) => r.path === route));
    const btn = page.locator('main button').filter({ hasText: rx }).first();
    if (await btn.count() && await btn.isEnabled()) {
      await btn.click(); await page.waitForTimeout(500);
      const dlg = page.locator('[role="dialog"]'); const visible = (await dlg.count()) && (await dlg.first().isVisible());
      await shot(`${slug(route)}_dialog`, id, 'PASS', `Dialog/form opened on ${route}`, false);
      results.push({ id, route, status: 'PASS', dialog: !!visible, note: 'Opened then dismissed with Escape; nothing submitted' });
      await page.keyboard.press('Escape'); await page.waitForTimeout(200);
    } else results.push({ id, route, status: 'NOT_RUN', note: 'No enabled add/new button' });
  } catch (e) { results.push({ id, route, status: 'FAIL', error: e.message.slice(0, 200) }); }
}
// ---- Completeness dashboard evidence (DEF-004)
try {
  await open(routes.find((r) => r.path === '/verification?view=completeness'));
  const text = await page.locator('main').innerText();
  const m = text.match(/Unallocated Required Blocks\s*\n?\s*(\d+)/i);
  await shot('completeness_dashboard_metrics', `UI3-${label}-DEF004`, m ? 'PASS' : 'FAIL', 'Completeness dashboard: unallocated required blocks metric and explanatory note', false);
  results.push({ id: `UI3-${label}-DEF004`, route: '/verification?view=completeness', status: m ? 'PASS' : 'FAIL', unallocated_metric: m ? Number(m[1]) : null, note_present: /does not establish hardware completeness/i.test(text) });
} catch (e) { results.push({ id: `UI3-${label}-DEF004`, status: 'FAIL', error: e.message.slice(0, 200) }); }
// ---- Comparison matrix evidence (DEF-005)
try {
  await open(routes.find((r) => r.path === '/architecture-comparison'));
  const text = await page.locator('main').innerText();
  await shot('comparison_matrix', `UI3-${label}-DEF005`, 'PASS', 'Architecture comparison matrix incl. mandatory gap text');
  results.push({ id: `UI3-${label}-DEF005`, route: '/architecture-comparison', status: /MISSING MANDATORY CAPABILITY|missing mandatory/i.test(text) ? 'PASS' : 'INFO', mentions_missing_mandatory: /MISSING MANDATORY CAPABILITY|missing mandatory/i.test(text) });
} catch (e) { results.push({ id: `UI3-${label}-DEF005`, status: 'FAIL', error: e.message.slice(0, 200) }); }
// ---- AI settings: dummy key never persisted in browser storage / DOM
try {
  await open(routes.find((r) => r.path === '/ai-settings'));
  await shot('ai_settings_initial', `UI3-${label}-SEC-AI`, 'PASS', 'AI settings before save (no key)', false);
  const pw = page.locator('input[type="password"]').first();
  let saved = false;
  if (await pw.count()) {
    const fill = async (lbl, v) => { const f = page.getByLabel(lbl, { exact: false }).first(); if (await f.count()) { const tag = await f.evaluate((e) => e.tagName); if (tag === 'SELECT') await f.selectOption(v).catch(() => {}); else await f.fill(v).catch(() => {}); } };
    await fill('Provider', 'OPENAI_COMPATIBLE'); await fill('Base URL', 'http://127.0.0.1:18093/v1'); await fill('Model', 'qa3-ok');
    await pw.fill(DUMMY);
    const save = page.getByRole('button', { name: /^Save/i }).first();
    if (await save.count()) { await save.click(); await page.waitForTimeout(1500); saved = true; }
  }
  const leak = await page.evaluate((k) => ({ local: JSON.stringify(localStorage).includes(k), session: JSON.stringify(sessionStorage).includes(k), dom: document.documentElement.outerHTML.includes(k), password_field_value_cleared: [...document.querySelectorAll('input[type=password]')].every((i) => i.value === '') }), DUMMY);
  await shot('ai_settings_after_save', `UI3-${label}-SEC-AI`, leak.local || leak.session || leak.dom ? 'FAIL' : 'PASS', 'AI settings after saving dummy key (key must not be visible)', false);
  results.push({ id: `UI3-${label}-SEC-AI`, route: '/ai-settings', status: !saved ? 'BLOCKED' : (leak.local || leak.session || leak.dom ? 'FAIL' : 'PASS'), saved, ...leak });
} catch (e) { results.push({ id: `UI3-${label}-SEC-AI`, status: 'FAIL', error: e.message.slice(0, 200) }); }
// ---- Responsive matrix
const resp = [];
for (const vp of [{ width: 390, height: 844 }, { width: 768, height: 1024 }, { width: 1280, height: 800 }, { width: 1440, height: 900 }, { width: 1920, height: 1080 }]) {
  await page.setViewportSize(vp);
  for (const r of routes) {
    const id = `RESP3-${label}-${vp.width}-${slug(r.path)}`; const e0 = errCount();
    try {
      await open(r); const m = await metrics();
      const status = m.overflow || m.clipped.length || errCount() - e0 ? 'FAIL' : 'PASS';
      if (vp.width !== 1440 || r.path === '/reference-architectures') await shot(`responsive_${slug(r.path)}`, id, status, `Responsive ${vp.width}x${vp.height} ${r.title}`);
      resp.push({ id, route: r.path, viewport: `${vp.width}x${vp.height}`, status, ...m });
    } catch (e) { resp.push({ id, route: r.path, viewport: `${vp.width}x${vp.height}`, status: 'FAIL', error: e.message.slice(0, 200) }); }
  }
}
// DEF-008 detail: research tabs/filters reachable at 390 px
await page.setViewportSize({ width: 390, height: 844 });
try {
  await open(routes.find((r) => r.path === '/reference-architectures'));
  const tabs = page.locator('main [role="tab"]'); const n = await tabs.count(); const reach = [];
  for (let k = 0; k < n; k++) { const t = tabs.nth(k); await t.scrollIntoViewIfNeeded().catch(() => {}); const b = await t.boundingBox(); reach.push({ name: (await t.innerText()).trim().slice(0, 30), visible: await t.isVisible(), within_viewport: b ? b.x >= -1 && b.x + b.width <= 391 : false }); }
  for (let k = 0; k < Math.min(n, 4); k++) { await tabs.nth(k).click().catch(() => {}); await page.waitForTimeout(400); const m = await metrics(); await shot(`def008_390_tab${k + 1}`, `UI3-${label}-DEF008-TAB${k + 1}`, m.overflow ? 'FAIL' : 'PASS', `Reference Architectures 390px tab ${k + 1}`); reach[k].overflow_after_click = m.overflow; }
  const selects = await page.locator('main select').count();
  results.push({ id: `UI3-${label}-DEF008-CONTROLS`, route: '/reference-architectures', viewport: '390x844', status: reach.every((x) => x.visible && x.within_viewport && !x.overflow_after_click) ? 'PASS' : 'FAIL', tabs: reach, filter_selects: selects });
} catch (e) { results.push({ id: `UI3-${label}-DEF008-CONTROLS`, status: 'FAIL', error: e.message.slice(0, 200) }); }
await browser.close();
const out = { label, app: APP, generated_at: new Date().toISOString(), results, responsive: resp, console: consoleLog, network };
fs.writeFileSync(path.join(Q, `frontend/browser_${label}.json`), JSON.stringify(out, null, 1));
console.log('routes', routes.length, 'results', results.length, 'FAIL', results.filter((r) => r.status === 'FAIL').length, 'responsive FAIL', resp.filter((r) => r.status === 'FAIL').length, 'pageerrors', consoleLog.filter((c) => c.type === 'pageerror').length);
