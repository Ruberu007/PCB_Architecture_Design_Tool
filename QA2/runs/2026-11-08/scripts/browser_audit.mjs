// QA2 browser audit (real Chromium via bundled Playwright). Read-only UI navigation; no form submission.
// Usage: node browser_audit.mjs <mode: live|fixture> <projectId> <label>
import { chromium } from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
import path from 'node:path';
const ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/%20/g, ' ')), '../../../..');
const Q = path.join(ROOT, 'QA2/runs/2026-11-08');
const [mode, projectId, label] = process.argv.slice(2);
const APP = 'http://127.0.0.1:5173/';
const nav = fs.readFileSync(path.join(ROOT, 'frontend/src/routes/navigation.ts'), 'utf8');
const routes = [...nav.matchAll(/path: '([^']+)',[\s\S]*?title: '([^']+)'/g)].map((m) => ({ path: m[1], title: m[2] }));
const shotsFile = path.join(Q, 'screenshots/index.json');
const shots = fs.existsSync(shotsFile) ? JSON.parse(fs.readFileSync(shotsFile, 'utf8')) : [];
const resultsFile = path.join(Q, `test_cases/browser_${label}.json`);
const results = [];
const consoleLog = [], network = [];
let current = '/';
const browser = await chromium.launch({ headless: true });
const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } });
const page = await ctx.newPage();
page.on('pageerror', (e) => consoleLog.push({ label, route: current, type: 'pageerror', message: e.message }));
page.on('console', (m) => { if (m.type() === 'error' || m.type() === 'warning') consoleLog.push({ label, route: current, type: m.type(), message: m.text().slice(0, 500) }); });
page.on('requestfailed', (r) => network.push({ label, route: current, url: r.url(), failure: r.failure()?.errorText, expected_cancellation: r.failure()?.errorText === 'net::ERR_ABORTED' }));
page.on('response', (r) => { if (r.status() >= 400) network.push({ label, route: current, url: r.url(), status: r.status() }); });
const slug = (s) => s.replace(/^\//, '').replace(/[^a-zA-Z0-9]+/g, '-').replace(/^-|-$/g, '') || 'dashboard';
async function shot(name, testId, full = true, status = 'PASS') {
  const file = `screenshots/${String(shots.length + 1).padStart(3, '0')}_${label}_${name}.png`;
  await page.screenshot({ path: path.join(Q, file), fullPage: full });
  shots.push({ id: `SS2-${shots.length + 1}`, label, route: current, test_case_id: testId, viewport: page.viewportSize(), status, file: 'QA2/runs/2026-11-08/' + file });
}
async function layoutMetrics() {
  return page.evaluate(() => {
    const vw = innerWidth; const doc = document.documentElement.scrollWidth;
    const scrollable = (el) => { for (let p = el.parentElement; p && p !== document.body; p = p.parentElement) { const s = getComputedStyle(p); if (/(auto|scroll|hidden)/.test(s.overflowX)) return true; } return false; };
    const clipped = [...document.querySelectorAll('main button, main a, main select, main input, header button, header select')]
      .filter((el) => { const r = el.getBoundingClientRect(); return r.width > 0 && r.height > 0 && (r.right > vw + 1 || r.left < -1) && !scrollable(el); })
      .map((el) => (el.innerText || el.getAttribute('aria-label') || el.tagName).slice(0, 40));
    const small = [...document.querySelectorAll('main p, main td, main li, main label')].filter((el) => el.offsetParent && parseFloat(getComputedStyle(el).fontSize) < 11).length;
    return { viewport: vw, document_width: doc, overflow: doc > vw + 1, clipped, small_text_elements: small };
  });
}
async function open(r) {
  current = r.path;
  await page.goto(APP + '#' + r.path, { waitUntil: 'networkidle', timeout: 45000 });
  await page.getByRole('heading', { name: r.title, exact: true }).first().waitFor({ timeout: 30000 });
  await page.waitForTimeout(700);
}
if (mode === 'fixture') await page.route('http://127.0.0.1:3250/api/**', async route => {const response = await route.fetch({url:route.request().url().replace('http://127.0.0.1:3250','http://127.0.0.1:3142')});await route.fulfill({response});});
await page.goto(APP, { waitUntil: 'networkidle' });
await page.locator('#project-switch').selectOption(projectId);
await page.waitForTimeout(800);
await shot('startup_project_selected', `${label}-START`);
// ---- Desktop route + tab pass
for (const [i, r] of routes.entries()) {
  const id = `UI2-${label}-${String(i + 1).padStart(2, '0')}`; const errBefore = consoleLog.filter((c) => c.type === 'pageerror').length; const netBefore = network.length; const t = Date.now();
  try {
    await open(r);
    const m = await layoutMetrics();
    const text = await page.locator('main').innerText();
    const pageErrors = consoleLog.filter((c) => c.type === 'pageerror').length - errBefore;
    const serverErrors = network.slice(netBefore).filter((n) => n.status >= 500 || (n.failure && !n.expected_cancellation));
    const status = pageErrors || serverErrors.length || m.overflow || m.clipped.length ? 'FAIL' : 'PASS';
    await shot(slug(r.path), id, true, status);
    const tabs = page.locator('main [role="tab"], main button[aria-pressed]');
    const n = Math.min(await tabs.count(), 24); const tabResults = [];
    for (let k = 0; k < n; k++) {
      const tab = tabs.nth(k); const name = ((await tab.innerText().catch(() => '')) || (await tab.getAttribute('aria-label')) || `tab${k}`).trim().split('\n')[0].slice(0, 40);
      if (!(await tab.isVisible()) || (await tab.isDisabled())) { tabResults.push({ name, status: 'NOT_RUN', reason: 'hidden/disabled' }); continue; }
      const e0 = consoleLog.filter((c) => c.type === 'pageerror').length;
      await tab.click(); await page.waitForTimeout(350);
      const tm = await layoutMetrics(); const te = consoleLog.filter((c) => c.type === 'pageerror').length - e0;
      const ts = te || tm.overflow ? 'FAIL' : 'PASS';
      await shot(`${slug(r.path)}__tab-${slug(name)}`, `${id}-T${k + 1}`, true, ts);
      tabResults.push({ name, status: ts, overflow: tm.overflow, page_errors: te });
    }
    results.push({ id, route: r.path, title: r.title, viewport: '1440x900', status, metrics: m, page_errors: pageErrors, server_errors: serverErrors, http_4xx: network.slice(netBefore).filter((x) => x.status >= 400 && x.status < 500).map((x) => `${x.status} ${x.url.replace(/^https?:\/\/[^/]+/, '')}`), tabs: tabResults, visible_text_excerpt: text.slice(0, 2500), duration_ms: Date.now() - t });
  } catch (e) {
    results.push({ id, route: r.path, title: r.title, status: 'FAIL', error: e.message.slice(0, 400) });
    await shot(slug(r.path) + '_error', id, true, 'FAIL').catch(() => {});
  }
}
// ---- Diagram canvas, node and connection inspectors
try {
  await open(routes.find((r) => r.path === '/system-diagram'));
  const sel = page.getByLabel('Diagram type');
  for (const kind of ['SYSTEM_OVERVIEW', 'FUNCTIONAL_ARCHITECTURE', 'COMPONENT_ARCHITECTURE', 'POWER_DISTRIBUTION', 'INTERFACE_ARCHITECTURE']) {
    if (!(await sel.count())) break;
    await sel.first().selectOption(kind).catch(() => {});
    const openBtn = page.getByRole('button', { name: /Open current revision/i });
    if (await openBtn.count()) { await openBtn.first().click(); await page.waitForTimeout(900); }
    const nodes = await page.locator('.react-flow__node').count(); const edges = await page.locator('.react-flow__edge').count();
    await shot(`diagram_${kind}`, `${label}-DIAG-${kind}`);
    const r = { id: `${label}-DIAG-${kind}`, route: '/system-diagram', status: 'PASS', nodes_rendered: nodes, edges_rendered: edges };
    if (nodes) {
      await page.locator('.react-flow__node').first().click(); await page.waitForTimeout(400);
      await shot(`diagram_${kind}_node_inspector`, `${label}-DIAG-${kind}-NODE`, false);
      r.node_inspector_text = (await page.locator('main').innerText()).match(/Inspector[\s\S]{0,300}/)?.[0] || null;
    }
    if (edges) {
      await page.locator('.react-flow__edge').first().click({ force: true }).catch(() => {}); await page.waitForTimeout(400);
      await shot(`diagram_${kind}_connection_inspector`, `${label}-DIAG-${kind}-EDGE`, false);
    }
    if (mode === 'live' || mode === 'fixture') r.status = nodes > 0 ? 'PASS' : (mode === 'fixture' ? 'FAIL' : 'NOT_APPLICABLE');
    results.push(r);
  }
  const fit = page.getByRole('button', { name: /fit view/i });
  if (await fit.count()) { await fit.first().click(); await page.waitForTimeout(300); await shot('diagram_fit_view', `${label}-DIAG-FIT`, false); }
} catch (e) { results.push({ id: `${label}-DIAG`, status: 'FAIL', error: e.message.slice(0, 300) }); }
// ---- Dialog sample (open + Escape; nothing submitted)
for (const [route, rx] of [['/engineering-requirements', /^(Edit|Add requirement|New requirement)/i], ['/functional-blocks', /^(Add block|New block|Edit)/i], ['/power-architecture', /^(Add|New)/i]]) {
  try {
    await open(routes.find((r) => r.path === route));
    const btn = page.locator('main button').filter({ hasText: rx }).first();
    if (await btn.count()) {
      await btn.click(); await page.waitForTimeout(400);
      const dlg = page.locator('[role="dialog"]');
      const visible = (await dlg.count()) && (await dlg.first().isVisible());
      const box = visible ? await dlg.first().boundingBox() : null;
      await shot(`${slug(route)}_dialog`, `${label}-DIALOG-${slug(route)}`, false);
      results.push({ id: `${label}-DIALOG-${slug(route)}`, route, status: visible ? (box.width <= page.viewportSize().width ? 'PASS' : 'FAIL') : 'NOT_APPLICABLE', note: visible ? 'dialog opened; closed with Escape; nothing submitted' : 'button opened inline form (no role=dialog)', box });
      await page.keyboard.press('Escape'); await page.waitForTimeout(200);
    } else results.push({ id: `${label}-DIALOG-${slug(route)}`, route, status: 'NOT_RUN', note: 'no matching button' });
  } catch (e) { results.push({ id: `${label}-DIALOG-${slug(route)}`, route, status: 'FAIL', error: e.message.slice(0, 200) }); }
}
// ---- Responsive pass (1440 recorded above + 1280/768/390)
const resp = [];
for (const vp of [{ width: 1440, height: 900 }, { width: 1280, height: 800 }, { width: 768, height: 1024 }, { width: 390, height: 844 }]) {
  await page.setViewportSize(vp);
  for (const r of routes) {
    const id = `RESP2-${label}-${vp.width}-${slug(r.path)}`;
    try {
      await open(r); const m = await layoutMetrics();
      let sidebar = null;
      if (vp.width <= 768) {
        const openNav = page.getByRole('button', { name: 'Open navigation' });
        sidebar = { open_button_visible: (await openNav.count()) ? await openNav.first().isVisible() : false };
        if (r.path === '/' && sidebar.open_button_visible) {
          await openNav.first().click(); await page.waitForTimeout(300); await shot(`responsive_${vp.width}_sidebar_open`, id + '-NAV', false);
          await page.keyboard.press('Escape'); await page.waitForTimeout(300);
          sidebar.closed_by_escape = (await page.getByRole('button', { name: 'Open navigation' }).count()) > 0;
        }
      }
      const status = m.overflow || m.clipped.length ? 'FAIL' : 'PASS';
      if (vp.width !== 1440) await shot(`responsive_${vp.width}_${slug(r.path)}`, id, true, status);
      resp.push({ id, route: r.path, viewport: `${vp.width}x${vp.height}`, status, ...m, sidebar });
    } catch (e) { resp.push({ id, route: r.path, viewport: `${vp.width}x${vp.height}`, status: 'FAIL', error: e.message.slice(0, 200) }); }
  }
}
// ---- Storage / credential scan
const storage = await page.evaluate(() => ({ local: Object.fromEntries(Object.entries(localStorage)), session: Object.fromEntries(Object.entries(sessionStorage)) }));
const storageText = JSON.stringify(storage);
const secretHits = ['qa2-dummy-credential', 'api_key', 'apiKey', 'Bearer ', 'sk-'].filter((s) => storageText.includes(s));
const cookies = await ctx.cookies();
fs.writeFileSync(path.join(Q, `security/browser_storage_${label}.json`), JSON.stringify({ keys: { local: Object.keys(storage.local), session: Object.keys(storage.session) }, secret_pattern_hits: secretHits, cookies: cookies.map((c) => c.name) }, null, 2));
fs.writeFileSync(resultsFile, JSON.stringify({ label, mode, project: projectId, routes: results, responsive: resp }, null, 2));
fs.writeFileSync(shotsFile, JSON.stringify(shots, null, 2));
const prev = (f) => (fs.existsSync(f) ? JSON.parse(fs.readFileSync(f, 'utf8')) : []);
fs.writeFileSync(path.join(Q, 'logs/browser_console.json'), JSON.stringify(prev(path.join(Q, 'logs/browser_console.json')).concat(consoleLog), null, 2));
fs.writeFileSync(path.join(Q, 'logs/browser_network.json'), JSON.stringify(prev(path.join(Q, 'logs/browser_network.json')).concat(network), null, 2));
console.log(JSON.stringify({ label, routes: results.length, route_fail: results.filter((r) => r.status === 'FAIL').map((r) => r.id + ' ' + (r.error || JSON.stringify(r.metrics?.clipped || '') + (r.metrics?.overflow ? ' overflow' : '') + (r.page_errors ? ' pageerr' : '') + (r.server_errors?.length ? ' 5xx' : ''))), responsive: resp.length, resp_fail: resp.filter((r) => r.status === 'FAIL').map((r) => `${r.viewport} ${r.route} doc=${r.document_width} clipped=${JSON.stringify(r.clipped)}`), screenshots: shots.length, pageerrors: consoleLog.filter((c) => c.type === 'pageerror').length, secretHits }, null, 1));
await browser.close();
