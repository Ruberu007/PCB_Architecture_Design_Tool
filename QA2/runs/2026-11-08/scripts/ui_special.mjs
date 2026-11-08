// QA2 special browser cases on the live bundle: AI settings (mock provider), escaping, empty and error states.
import { chromium } from '/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core/index.mjs';
import fs from 'node:fs';
import path from 'node:path';
const ROOT = path.resolve(path.dirname(new URL(import.meta.url).pathname.replace(/%20/g, ' ')), '../../../..');
const Q = path.join(ROOT, 'QA2/runs/2026-11-08');
const P = JSON.parse(fs.readFileSync(path.join(Q, 'environment/browser_projects.json'), 'utf8'));
const KEY = 'qa2-dummy-credential-not-a-secret-7Q2';
const APP = 'http://127.0.0.1:5173/';
const shotsFile = path.join(Q, 'screenshots/index.json'); const shots = JSON.parse(fs.readFileSync(shotsFile, 'utf8'));
const out = []; const errors = [];
const browser = await chromium.launch(); const ctx = await browser.newContext({ viewport: { width: 1440, height: 900 } }); const page = await ctx.newPage();
page.on('pageerror', (e) => errors.push(e.message));
async function shot(name, id, full = true) { const file = `screenshots/${String(shots.length + 1).padStart(3, '0')}_special_${name}.png`; await page.screenshot({ path: path.join(Q, file), fullPage: full }); shots.push({ id: `SS2-${shots.length + 1}`, label: 'special', test_case_id: id, file: 'QA2/runs/2026-11-08/' + file }); return 'QA2/runs/2026-11-08/' + file; }
async function go(route, project) { await page.goto(APP + '#' + route, { waitUntil: 'networkidle' }); if (project) { await page.locator('#project-switch').selectOption(project); await page.waitForTimeout(700); await page.goto(APP + '#' + route, { waitUntil: 'networkidle' }); } await page.waitForTimeout(800); }
const rec = (id, title, status, evidence, actual) => out.push({ id, title, status, evidence, actual });

// ---- AI settings with loopback mock (BUG-002 / BUG-005 UI)
async function configure(model) {
  await go('/ai-settings', P.main);
  const main = page.locator('main');
  await main.locator('select').first().selectOption('OPENAI_COMPATIBLE');
  await main.getByPlaceholder(/Full HTTPS API root/).fill('http://127.0.0.1:18090/v1');
  await main.getByPlaceholder(/Exact model identifier/).fill(model);
  await page.locator('#provider-api-key').fill(KEY);
  await main.getByRole('button', { name: /Save configuration/ }).click(); await page.waitForTimeout(800);
}
await configure('qa2-mock-quota');
await page.locator('main').getByRole('button', { name: /Test connection/ }).click(); await page.waitForTimeout(1500);
let txt = await page.locator('main').innerText();
let f = await shot('ai_settings_quota_error', 'BUG002-UI');
rec('BUG002-UI', 'BUG-002 UI: quota exhaustion shown as billing/quota, not rate limit', /quota|credit|billing/i.test(txt) && !/rate limit reached/i.test(txt) ? 'PASS' : 'FAIL', f, (txt.match(/.{0,120}(quota|credit|PROVIDER_[A-Z_]+).{0,160}/i) || [''])[0]);
rec('SEC-UI-01', 'API key field cleared/not displayed after save; key absent from page text', !txt.includes(KEY) && (await page.locator('#provider-api-key').inputValue()) !== KEY ? 'PASS' : 'FAIL', f, `field value length=${(await page.locator('#provider-api-key').inputValue()).length}`);
await configure('qa2-mock-rate');
await page.locator('main').getByRole('button', { name: /Test connection/ }).click(); await page.waitForTimeout(1500);
txt = await page.locator('main').innerText(); f = await shot('ai_settings_rate_limit_error', 'BUG002-UI-RATE');
rec('BUG002-UI-RATE', 'Transient rate limit shown distinctly from quota', /rate limit/i.test(txt) ? 'PASS' : 'FAIL', f, (txt.match(/.{0,80}rate limit.{0,120}/i) || [''])[0]);
await configure('qa2-mock-ok');
await page.locator('main').getByRole('button', { name: /Test connection/ }).click(); await page.waitForTimeout(1500);
txt = await page.locator('main').innerText(); f = await shot('ai_settings_usage_tokens', 'BUG005-UI');
rec('BUG005-UI', 'BUG-005 UI: latest-request token usage displayed (123/45/168) after success', /123/.test(txt) && /45/.test(txt) && /168/.test(txt) ? 'PASS' : 'FAIL', f, (txt.match(/.{0,60}(token|usage).{0,200}/i) || [''])[0]);
await configure('qa2-mock-nousage');
await page.locator('main').getByRole('button', { name: /Test connection/ }).click(); await page.waitForTimeout(1500);
txt = await page.locator('main').innerText(); f = await shot('ai_settings_usage_unavailable', 'BUG005-UI-NA');
rec('BUG005-UI-NA', 'Absent usage shown as NOT_AVAILABLE (not 0)', /NOT_AVAILABLE|not available|unavailable/i.test(txt) ? 'PASS' : 'FAIL', f, (txt.match(/.{0,60}(token|usage).{0,200}/i) || [''])[0]);
const storage = await page.evaluate(() => JSON.stringify({ l: { ...localStorage }, s: { ...sessionStorage } }));
rec('SEC-UI-02', 'Credential not present in localStorage/sessionStorage after UI configuration', storage.includes(KEY) ? 'FAIL' : 'PASS', 'QA2/runs/2026-11-08/security/browser_storage_special.json', `storage bytes=${storage.length}`);
fs.writeFileSync(path.join(Q, 'security/browser_storage_special.json'), JSON.stringify({ contains_dummy_key: storage.includes(KEY), keys: Object.keys(JSON.parse(storage).l).concat(Object.keys(JSON.parse(storage).s)) }, null, 2));
// footer (BUG-004)
const footer = await page.locator('footer').innerText().catch(() => '');
f = await shot('footer_bug004', 'BUG004-UI', false);
rec('BUG004-UI', 'BUG-004: footer no longer shows obsolete milestone text', /Milestone 5/i.test(footer + (await page.locator('body').innerText())) ? 'FAIL' : 'PASS', f, footer.slice(0, 200));

// ---- Escaping probe
await go('/engineering-requirements', P.xss);
const xss = await page.evaluate(() => window.__qa2xss);
const literal = (await page.locator('main').innerText()).includes('<img src=x');
f = await shot('xss_probe_engineering_requirements', 'SEC-UI-03');
rec('SEC-UI-03', 'Script-like requirement title/project text rendered literally; no execution', xss === undefined && literal ? 'PASS' : 'FAIL', f, `window.__qa2xss=${xss}; literal_text_visible=${literal}`);
await go('/project-settings', P.xss); f = await shot('xss_probe_project_settings', 'SEC-UI-04');
rec('SEC-UI-04', 'Escaping on project settings/description', (await page.evaluate(() => window.__qa2xss)) === undefined ? 'PASS' : 'FAIL', f, '');

// ---- Empty states (fresh empty project)
const nav = fs.readFileSync(path.join(ROOT, 'frontend/src/routes/navigation.ts'), 'utf8');
const routes = [...nav.matchAll(/path: '([^']+)',/g)].map((m) => m[1]);
for (const r of routes) {
  const e0 = errors.length; await go(r, r === routes[0] ? P.empty : null);
  const t = await page.locator('main').innerText();
  f = await shot(`empty_${r.replace(/[^a-z]+/gi, '-').replace(/^-|-$/g, '') || 'dashboard'}`, `EMPTY-${r}`);
  rec(`EMPTY-${r}`, `Empty state renders for ${r}`, errors.length > e0 ? 'FAIL' : 'PASS', f, t.replace(/\s+/g, ' ').slice(0, 220));
}
// ---- Error states via request interception (backend untouched)
for (const [route, pattern, kind] of [['/power-architecture', '**/power-workspace', 500], ['/components', '**/component-workspace', 'abort'], ['/traceability', '**/traceability/workspace', 503]]) {
  await page.route(pattern, (rt) => (kind === 'abort' ? rt.abort('connectionrefused') : rt.fulfill({ status: kind, contentType: 'application/json', body: JSON.stringify({ error: { code: 'QA2_INJECTED', message: 'QA2 injected failure' } }) })));
  const e0 = errors.length; await go(route, P.main);
  const t = await page.locator('main').innerText();
  f = await shot(`error_state_${route.slice(1)}_${kind}`, `ERR-${route}`);
  rec(`ERR-${route}`, `Error state on ${route} (${kind}) is explicit and non-crashing`, errors.length === e0 && /(error|unavailable|could not|failed|QA2 injected|retry)/i.test(t) ? 'PASS' : 'FAIL', f, (t.match(/.{0,100}(error|unavailable|could not|failed|injected|retry).{0,140}/i) || [t.slice(0, 200)])[0]);
  await page.unroute(pattern);
}
// ---- Project switching and identity edit preview (no save)
await go('/project-settings', P.main); f = await shot('project_settings_identity_editable', 'BUG001-UI');
const editable = await page.locator('main input:not([disabled]), main textarea:not([disabled])').count();
rec('BUG001-UI', 'BUG-001 UI: identity fields editable on existing project', editable > 0 ? 'PASS' : 'FAIL', f, `editable fields=${editable}`);
fs.writeFileSync(path.join(Q, 'test_cases/browser_special.json'), JSON.stringify({ results: out, page_errors: errors }, null, 2));
fs.writeFileSync(shotsFile, JSON.stringify(shots, null, 2));
console.log(out.map((o) => `[${o.status}] ${o.id} ${o.title} :: ${String(o.actual).slice(0, 140)}`).join('\n'), '\npage errors', errors.length);
await browser.close();
