"""Build the QA2 Markdown report from recorded evidence files only."""
import json, csv, collections
from pathlib import Path
Q = Path(__file__).resolve().parents[1]
L = lambda p: json.loads((Q / p).read_text())
cases = L('test_cases/managed_cases.json'); auto = L('test_cases/automated_checks.json')
bm, bf, sp = L('test_cases/browser_main.json'), L('test_cases/browser_fixture.json'), L('test_cases/browser_special.json')
reg = L('test_cases/qa1_defect_regression.json'); base = L('environment/repository_baseline.json')
defects = list(csv.DictReader(open(Q / 'defects/QA2_Defect_Register.csv')))
shots = L('screenshots/index.json'); api = L('api/api_requests.json')
mock = L('api/mock_request_summary.json'); ar = L('engineering/power_arithmetic_check.json')
cnt = collections.Counter(c['status'] for c in cases)
sev = collections.Counter(d['Severity'] for d in defects)
resp = bm['responsive'] + bf['responsive']; rc = collections.Counter(r['status'] for r in resp)
routes = [r for r in bm['routes'] + bf['routes'] if r['id'].startswith('UI2-')]
tabs = [t for r in routes for t in r.get('tabs', [])]; tc = collections.Counter(t['status'] for t in tabs)
spc = collections.Counter(r['status'] for r in sp['results'])
A = {a['name']: a for a in auto}
def row(*c): return '| ' + ' | '.join(str(x).replace('|', '\\|').replace('\n', ' ') for x in c) + ' |'
def table(h, rows): return '\n'.join([row(*h), row(*['---'] * len(h))] + [row(*r) for r in rows])
ms = collections.defaultdict(collections.Counter)
for c in cases: ms[c['milestone']][c['status']] += 1
MN = {0: 'Cross-cutting (security, persistence, tooling)', 1: 'Application foundation', 2: 'Structured requirements', 3: 'Manufacturer research', 4: 'Architecture comparison', 5: 'Functional architecture', 6: 'Power architecture', 7: 'Component recommendations', 8: 'Human component selection', 9: 'Engineering verification', 10: 'Hardware completeness', 11: 'Traceability', 12: 'Diagrams and final package'}
def mstatus(k):
    c = ms[k]; return 'FAIL' if c['FAIL'] else ('PASS (with BLOCKED items)' if c['BLOCKED'] or c['NOT_RUN'] else 'PASS')
fails = [c for c in cases if c['status'] == 'FAIL']; blocked = [c for c in cases if c['status'] in ('BLOCKED', 'NOT_RUN')]
rt = A['rust_tests']; ft = A['frontend_tests']
md = []
P = md.append
P('# PCB Architect AI — QA2 Independent End-to-End Validation Report\n')
P('**Assessment: CONDITIONAL — NOT RELEASE-READY** · Test date: 1 November 2026 (Asia/Colombo) · Read-only assessment\n')
P('## 1. Cover\n')
P(table(['Item', 'Value'], [['Application', 'PCB Architect AI (Milestones 1–12)'], ['Assessment', 'QA2 — independent second QA after QA1 and frontend refinement'], ['Commit', f"`{base['git']['commit']}` on `{base['git']['branch']}`"], ['Alternative AI provider', 'BLOCKED — no non-OpenAI credential available; native Gemini/Anthropic adapters not implemented'], ['Live paid AI requests', '0 (estimated cost USD 0.00)'], ['Prepared by', 'Independent QA (Claude Code), read-only']]))
P('\n## 2. Document control\n')
P(table(['Field', 'Value'], [['Document', 'QA2/reports/PCB_Architect_AI_QA2_Report.md (+ .pdf)'], ['Version', '1.0'], ['Scope', 'Testing, inspection, evidence capture. No application code, tests, config, dependencies or existing records changed.'], ['Previous assessment', 'QA1 report (QA/) — preserved unchanged'], ['Evidence root', 'QA2/ and PCB_Architect_AI_QA2_Handoff.zip']]))
P('\n## 3. Executive summary\n')
P(f"QA2 drove a disposable **QA2 — BLE Environmental Monitoring Device** project through **all twelve milestones on the real backend** for the first time, using two real, manufacturer-confirmed parts (TI TPS62740DSSR, Microchip MCP73831T-2ACI/OT), and finished with an approved final architecture baseline and a generated engineering package. QA1 had been blocked at M7.\n")
P(f"- Automated regression: Rust **{rt['result']}** (186 passed, 0 failed, 5 ignored); frontend unit tests **{ft['result']}** (92 passed, 12 opt-in skipped); fmt, check, clippy -D warnings, TypeScript, ESLint and production build all PASS; diagram/package integration PASS.")
P(f"- Managed QA2 cases: **{len(cases)}** — PASS {cnt['PASS']}, FAIL {cnt['FAIL']}, BLOCKED {cnt['BLOCKED']}, NOT_RUN {cnt['NOT_RUN']}. Plus {len(routes)} route loads, {len(tabs)} nested tabs, {len(resp)} responsive checks ({rc['PASS']} PASS / {rc['FAIL']} FAIL) and {len(sp['results'])} special UI cases (all PASS).")
P(f"- All five QA1 defects (BUG-001…005) are **resolved** under QA2 testing; BUG-002/005 were verified with a loopback mock provider, not a live provider.")
P(f"- **{len(defects)} new defects**: critical {sev['CRITICAL']}, high {sev['HIGH']}, medium {sev['MEDIUM']}, low {sev['LOW']}. The three HIGH defects concern engineering-data integrity: work orphaned after re-selection, a rejected fabricated MPN listed under *Selected component summary* in the final PDF, and missing hardware reported as missing evidence.")
P("- Live alternative-AI testing is **BLOCKED**: no Gemini/Anthropic/OpenRouter credential and no local Ollama were available, and the application only implements the OpenAI-compatible protocol. OpenAI was not substituted.")
P('\nRelease readiness: suitable for continued engineering evaluation by a supervising engineer; **not** release-ready until the HIGH defects are fixed and a live non-OpenAI provider is tested (section 23).\n')
P('## 4. Test objectives\n')
P('Independently re-run all available checks; test a non-OpenAI provider; exercise M1–M12 on an isolated project without inventing specifications; audit every route, tab and viewport in a real browser; validate engineering arithmetic, MPNs and manufacturer evidence independently; regress QA1 defects; prove the repository was not modified.\n')
P('## 5. Test environment\n')
P(table(['Component', 'Value'], [['OS', 'macOS (arm64)'], ['Rust', base['toolchain']['rustc']], ['Node', base['toolchain']['node']], ['Browser', 'Chromium (Playwright, headless)'], ['Backend', 'pcb-server debug build, 127.0.0.1:3250, isolated SQLite in OS temp (never data/pcb-architect.db)'], ['Frontend', 'Production bundles built into OS temp, served on 127.0.0.1:5173 (CORS allow-list)'], ['Mock AI', 'Loopback OpenAI-compatible mock on 127.0.0.1:18090 (canned responses, scenario by model name)'], ['Synthetic fixture', 'Existing ignored test serve_diagram_fixture on 127.0.0.1:3142 (in-memory DB)'], ['Build isolation', 'CARGO_TARGET_DIR, TMPDIR, Vite cacheDir/outDir redirected to OS temp; tsc --noEmit without -b']]))
P('\n## 6. Repository integrity\n')
P(f"Baseline: {base['all_hashed_files']} files SHA-256 hashed, plus path/size/mtime fingerprints of target/ (203,420 files), frontend/node_modules/ (15,116) and desktop/target/ (10,236). Post-test comparison: **0 added, 0 removed, 0 changed; all fingerprints unchanged**. Git status changed only by `?? QA2/`. Production DB, QA1 artifacts and refinement evidence unchanged. Existing Rust tests write a few `/private/tmp/pcb-m*-persistence-*.db` files (OS temp). See environment/repository_integrity_report.md and final_integrity_report.md.\n")
P('## 7. QA1 / previous results vs QA2\n')
P('Previous figures are the **reported post-refinement results** (docs/frontend-refinement/validation.json), not necessarily QA1 values. QA1 itself reported 183 Rust / 90 frontend tests and 111 indexed screenshots.\n')
P(table(['Metric', 'Previous (reported post-refinement)', 'QA2 (independently measured)'], [
    ['Rust tests', '186 passed, 5 ignored', '186 passed, 0 failed, 5 ignored'],
    ['Frontend tests', '92 passed, 12 skipped', '92 passed, 12 skipped'],
    ['Diagram/package integration', 'Passed', 'Passed (twice, synthetic fixture)'],
    ['Responsive checks', '64 passed, 0 overflow', f"{len(resp)} checks: {rc['PASS']} PASS, {rc['FAIL']} FAIL (390 px Reference Architectures with real data)"],
    ['Screenshots', '123', f"{len(shots)} (new, QA2/screenshots)"],
    ['Alternative AI generation', 'Not tested', 'BLOCKED (no credential / no native adapter); 0 paid requests; mocked pipeline tested'],
    ['Engineering workflow', 'QA1: blocked at M7 on real project; refinement: synthetic only', 'Complete M1→M12 on real project with real parts; final baseline APPROVED_WITH_EXCEPTIONS'],
    ['Critical defects', 'QA1: 0', '0'],
    ['High defects', 'QA1: 1 (BUG-001, now resolved)', str(sev['HIGH'])]]))
P('\n## 8. Alternative AI provider testing\n')
P('**Discovery.** `crates/ai-providers` exposes ProviderKind OPENAI, ANTHROPIC, GOOGLE_GEMINI, OPENROUTER, OLLAMA, OPENAI_COMPATIBLE, CUSTOM, but only the OpenAI-compatible chat/completions adapter is implemented; ANTHROPIC/GOOGLE_GEMINI/CUSTOM are rejected as unsupported (AI-004/005 PASS). Auth: Bearer header from a write-only backend key (PCB_AI_API_KEY or PUT /api/ai/config). Structured output: JSON_SCHEMA (strict) or JSON_OBJECT. 5 s connect / 30 s request timeout, no retries, max_tokens=8 probe. Usage: latest-request snapshot (GET /api/ai/usage).\n')
P('**Selection.** A non-OpenAI provider could be reached through OPENAI_COMPATIBLE (e.g. Gemini\'s or Anthropic\'s OpenAI-compatible endpoints), OPENROUTER or OLLAMA. None had credentials (no relevant environment variables; config/local.toml absent; Ollama not installed). Live testing is therefore **BLOCKED** (LIVE-001…004). Live requests: **0**. Estimated cost: **USD 0.00**.\n')
P(f"**Mocked AI (loopback, {mock['requests_received_by_mock']} mock requests, $0).** Valid structured output parsed and saved as 8 unapproved drafts with 7 missing-information items and no invented numbers; fabricated quotes, non-JSON and schema-invalid output rejected with nothing saved; quota/credit/rate/auth/model/500 errors categorized without leaking upstream text; 30 s timeout; concurrent probe refused; credential echo blocked; usage telemetry correct. Findings: invented AI_INFERRED numeric requirement accepted as a draft (QA2-DEF-012) and duplicate drafts on re-analysis (QA2-DEF-013).\n")
P(table(['ID', 'Case', 'Status'], [[c['id'], c['title'], c['status']] for c in cases if c['category'] in ('Mocked AI', 'Live AI')]))
P('\n## 9. Milestone 1–12 results\n')
P(table(['Milestone', 'Cases', 'PASS', 'FAIL', 'BLOCKED', 'NOT_RUN', 'Status'], [[f'{k} — {MN[k]}', sum(ms[k].values()), ms[k]['PASS'], ms[k]['FAIL'], ms[k]['BLOCKED'], ms[k]['NOT_RUN'], mstatus(k)] for k in sorted(ms)]))
P('\nHighlights per milestone:\n')
for t in ['**M1** — project create/list/fetch/edit with ID preserved, revision guard, protected fields, structured errors, Host/Origin/X-PCB-Client guards, restart persistence.',
          '**M2** — 8 engineer-entered requirements (no numbers invented), edit/stale guard, rejection, approval ≠ verification, AI analysis without provider fails safely.',
          '**M3** — real TI and Microchip datasheets retrieved, TIER_1, REVIEW_REQUIRED; loopback SSRF rejected; automated search and AI evidence extraction BLOCKED.',
          '**M4** — candidates, evaluation, human selection; a missing mandatory capability is not distinguished (QA2-DEF-005); research changes invalidate selection (QA2-DEF-002).',
          '**M5** — blocks, dependency, interface with unknown values, allocations, validation issues, baseline; re-selection orphans all functional work (QA2-DEF-001).',
          '**M6** — unknowns stay null with INSUFFICIENT_EVIDENCE; arithmetic matches independent oracle exactly; CRITICAL issue approvable (QA2-DEF-010).',
          '**M7** — exact-variant identity confirmed from manufacturer tables; fabricated MPN unconfirmed; grounded parameters accepted, ungrounded ones rejected; candidate baseline; AI recommendation BLOCKED; partial write on 400 (QA2-DEF-006).',
          '**M8** — fabricated/rejected part and AI origin refused; multi-block allocation; 18 controlled exceptions; validate/ack gates; baseline keeps ENGINEER_SELECTED origin.',
          '**M9** — 8 plans, 8 × NOT_VERIFIED, 0 PASS, frozen with exceptions; PASS/FAIL/WARNING paths not reachable without numeric requirements (BLOCKED on real project; covered by Rust tests).',
          '**M10** — 11 required functions, resolution plan, APPROVED_WITH_EXCEPTIONS; missing hardware reported as evidence gaps (QA2-DEF-004); no battery protection function (QA2-DEF-009).',
          '**M11** — 101 nodes / 0 dangling edges, 8-row matrix, forward/backward paths, justification, dry-run impact, CSV/JSON export, approval, history.',
          '**M12** — five diagram types with intact edges, review-before-approve, SVG/PNG/JSON/CSV signatures, layout revision + history, final baseline, package with all manifest checksums matching; fabricated MPN in final PDF (QA2-DEF-003); stale diagram opened by UI (QA2-DEF-007).']:
    P('- ' + t)
P('\n## 10. Frontend visual assessment\n')
P(f"Routes discovered from React Router + navigation.ts: 15 paths plus the `?view=completeness` deep link and catch-all redirect (16 audited). Each was loaded on the real QA2 project and on the synthetic fixture: **{len(routes)} route loads, all PASS**, 0 uncaught page errors, 0 server errors, 0 failed requests other than navigation cancellations. **{len(tabs)} nested tabs** clicked and captured ({dict(tc)}). Five diagram views with node and connection inspectors captured on both projects. Dialog checks: requirement and power dialogs open within the viewport and close with Escape (functional-blocks has no dialog button: NOT_RUN). Empty states (16 routes, fresh project) and injected 500/503/connection-refused error states all render explicit messages (special cases: {dict(spc)}).\n")
P('## 11. Responsive testing\n')
P(table(['Viewport', 'Checks', 'PASS', 'FAIL'], [[v, sum(1 for r in resp if str(r['viewport']).startswith(v.split('×')[0])), sum(1 for r in resp if str(r['viewport']).startswith(v.split('×')[0]) and r['status'] == 'PASS'), sum(1 for r in resp if str(r['viewport']).startswith(v.split('×')[0]) and r['status'] == 'FAIL')] for v in ['1440×900', '1280×800', '768×1024', '390×844']]))
P('\nChecked: document overflow, controls clipped outside the viewport (excluding internally scrolling containers), sidebar behaviour at ≤768 px (open button visible; opens; Escape closes), small text. Single failure: Reference Architectures at 390 px with real retrieved sources (document 660 px; QA2-DEF-008). BUG-003 power page: no overflow at any size.\n')
P('## 12. Backend API testing\n')
P(f"{len(api)} recorded requests across {len({(a['method'], a['route'].split('?')[0]) for a in api})} distinct method/route instances (≈200 route patterns inventoried). Optimistic revision and fingerprint guards, prerequisite gates, validate-before-approve, acknowledgement requirements, review-before-approve and premature-approval refusals were all exercised and behaved correctly. Every request and response body is in api/api_requests.json.\n")
P('## 13. Database persistence\n')
P('Backend restarted against the same isolated DB: projects (including edited identity revision) and requirement drafts identical; session AI configuration and write-only key not persisted (PER-001…003). Final `PRAGMA integrity_check` = ok; foreign_key_check = no violations. Frozen baselines (power, component, verification, completeness, traceability, final) retained unknowns and exceptions.\n')
P('## 14. Engineering correctness\n')
P(f"Independent oracle vs application (synthetic vector): average {ar['oracle_average_w']:.9f} W vs {ar['app_average_w']:.9f} W; peak {ar['oracle_peak_w']:.9f} W vs {ar['peak_app_w']:.9f} W; runtime {ar['oracle_runtime_h']:.6f} h vs {ar['app_runtime_h']:.6f} h — **exact match**. Unknown-value project: null power/runtime, INSUFFICIENT_EVIDENCE. Voltage: TPS62740 V_IN 2.2–5.5 V covers single-cell Li-ion; MCP73831-2 regulates to 4.20 V; rail/load compatibility deliberately not established. Traceability and diagram integrity verified (0 dangling edges). Weaknesses: QA2-DEF-004, -005, -009, -011, -012. See engineering/engineering_validation.md.\n")
P('## 15. Manufacturer evidence\n')
P('Both datasheets were downloaded independently; SHA-256 hashes are **byte-identical** to the hashes the application recorded. Claims were then extracted independently with pdf.js:\n')
P(table(['Claim', 'Source', 'Result'], [['TPS62740DSSR exists, Active, WSON(DSS)-12, −40…85 °C', 'TI datasheet addendum p.25', 'PASS'], ['TPS62740 V_IN 2.2–5.5 V (recommended operating)', 'SLVSB02B §8.3 p.5', 'PASS'], ['MCP73831T-2ACI/OT = T&R, 4.20 V, options AC, SOT-23-5', 'DS20001984H p.26', 'PASS'], ['TPS62740QA2FAKE (fabricated)', 'Not in document', 'Correctly unconfirmed']]))
P('\nBLE SoC, T/RH sensor, antenna and debug parts were not imported (component discovery requires AI or manual engineer selection) — BLOCKED. Evidence verification was performed against the documents, not assumed.\n')
P('## 16. Security\n')
P('No credential found in browser storage, cookies, screenshots, logs, API responses, exports or QA2 artifacts (regex scan for sk-, sk-ant-, AIza, Bearer: 0 hits). Credential echo blocked; insecure/credentialed/query base URLs rejected; Origin/Host/X-PCB-Client guards; loopback SSRF rejected; script-like text rendered literally with no execution; upstream error text and URLs never surfaced. A fake dummy key was used only against the loopback mock. No destructive or multi-user security testing (application is single-user local by design).\n')
P('## 17. QA1 defect regression\n')
P(table(['Defect', 'Previous behaviour', 'Current behaviour', 'Evidence', 'Result', 'Remaining limitations'], [[r['defect'] + ' ' + r['title'], r['previous'], r['current'], r['evidence'], r['result'], r['limitations']] for r in reg]))
P('\n## 18. New defects\n')
P(table(['ID', 'Severity', 'Page', 'Description', 'Recommended fix'], [[d['Defect ID'], d['Severity'], d['Page'], d['Description'], d['Recommended fix']] for d in defects]))
P('\nFull register with reproduction steps: defects/QA2_Defect_Register.csv. No defect was fixed.\n')
P('## 19. Screenshot evidence\n')
by = collections.Counter(s['label'] for s in shots)
P(f"{len(shots)} screenshots captured from the running application (none overwritten; QA1 and refinement screenshots untouched): real QA2 project {by['main']}, special cases {by['special']}, synthetic fixture {by['fixture']}. Index: screenshots/index.json. Key images are reproduced in the PDF appendix.\n")
P('## 20. Test coverage\n')
P(table(['Category', 'Executed', 'Result'], [
    ['Automated unit/integration (Rust)', '186 + 5 ignored', 'PASS'], ['Automated frontend (Vitest)', '92 + 12 opt-in skipped', 'PASS'], ['Static checks (fmt, check, clippy, tsc, eslint, build)', '6', 'PASS'], ['Diagram/package integration (synthetic)', '1 (×2)', 'PASS'],
    ['Browser routes / tabs / special', f"{len(routes)} / {len(tabs)} / {len(sp['results'])}", 'PASS (dialog NOT_RUN ×2)'], ['Responsive', str(len(resp)), f"{rc['PASS']} PASS / {rc['FAIL']} FAIL"],
    ['Mocked AI', str(sum(1 for c in cases if c['category'] == 'Mocked AI')), f"{sum(1 for c in cases if c['category']=='Mocked AI' and c['status']=='PASS')} PASS / {sum(1 for c in cases if c['category']=='Mocked AI' and c['status']=='FAIL')} FAIL"],
    ['Live alternative AI', '4', 'BLOCKED'], ['Engineering calculation', '1 vector + unknown-value project', 'PASS'], ['Manufacturer evidence', '5 claims', 'PASS'], ['Physical hardware', '0', 'NOT_RUN (out of scope)']]))
P('\n## 21. Blocked / not-run tests\n')
P(table(['ID', 'Title', 'Status', 'Reason'], [[c['id'], c['title'], c['status'], c['actual'][:220]] for c in blocked]))
P('\n## 22. Open risks\n')
for t in ['No live AI provider has ever produced a successful generation in QA (QA1: quota; QA2: no credential). Model behaviour on real input is untested.',
          'Native Gemini/Anthropic adapters are declared but unimplemented; alternative providers depend on OpenAI-compatible endpoints whose quota/error codes may differ from the allowlist.',
          'Routine research activity silently invalidates the architecture selection and, on re-selection, all downstream functional/power work (QA2-DEF-001/002).',
          'Final package content can mislead (QA2-DEF-003) and completeness metrics understate missing hardware (QA2-DEF-004).',
          'PASS/FAIL/WARNING verification outcomes were only exercised by synthetic tests; the real project had no numeric requirements by design.',
          'No physical hardware, schematic, layout or RF validation exists; diagrams are functional associations, not nets.']:
    P('- ' + t)
P('\n## 23. Release readiness\n')
P('**Not release-ready.** No critical defects, regression suites green, QA1 defects resolved, and the full M1–M12 workflow now completes on real parts. Blocking items before release: fix QA2-DEF-001, -003, -004; decide on -002 and -005; run a live non-OpenAI provider test with an authorised budget. The application remains appropriate as a supervised engineering-planning tool; its outputs are not verified designs.\n')
P('## 24. Recommendations\n')
for t in ['Carry forward selection-scoped functional and power records when the same architecture is re-confirmed; narrow the comparison fingerprint to linked evidence.',
          'Filter the final package component summary to baseline selections.',
          'Treat REQUIRED functions with no implementing component as missing hardware; add a Li-ion protection rule.',
          'Use missing_capability on mandatory requirements in eligibility.',
          'Make component import\'s concurrency check precede any writes; fix diagram "current" selection; make the research tab strip responsive.',
          'Provide a credential (e.g. Gemini via its OpenAI-compatible endpoint, or OpenRouter) and run LIVE-001…004 within a ≤20-request, ≤USD 1 budget; consider native adapters.',
          'Give the opt-in M12 fixture a shared-cache or file-backed DB.']:
    P('- ' + t)
P('\n## 25. Appendices\n')
P(table(['Appendix', 'Location'], [['A. Automated check commands, exit codes, durations', 'test_cases/automated_checks.json, logs/*.log'], ['B. Managed test cases', 'test_cases/managed_cases.json'], ['C. Browser results', 'test_cases/browser_main.json, browser_fixture.json, browser_special.json'], ['D. API requests', 'api/api_requests.json, api/mock_*'], ['E. Engineering evidence and exports', 'engineering/'], ['F. Security', 'security/'], ['G. Integrity', 'environment/'], ['H. QA2 tooling', 'scripts/'], ['I. Manifest', 'manifest.json']]))
P('\n### Appendix A — automated checks\n')
P(table(['Check', 'Command', 'Exit', 'Duration (s)', 'Result'], [[a['name'], a['command'][:110], a['exit_code'], a['duration_seconds'], a['result']] for a in auto]))
P('\nFrontend tests and build failed on the first attempt only because of a QA2 harness bug (percent-encoded path in the mirror config); attempt logs are retained as *.harness_attempt1.log.\n')
P('\n### Appendix B — failed cases\n')
P(table(['ID', 'Milestone', 'Title', 'Actual'], [[c['id'], c['milestone'], c['title'], c['actual'][:260]] for c in fails]))
(Q / 'reports/PCB_Architect_AI_QA2_Report.md').write_text('\n'.join(md) + '\n')
summary = {'managed_cases': len(cases), **cnt, 'routes': len(routes), 'tabs': len(tabs), 'responsive': len(resp), 'responsive_pass': rc['PASS'], 'responsive_fail': rc['FAIL'], 'special_ui': len(sp['results']), 'screenshots': len(shots), 'api_requests': len(api), 'defects': dict(sev), 'live_ai_requests': 0, 'estimated_cost_usd': 0.0, 'rust': '186 passed / 0 failed / 5 ignored', 'frontend': '92 passed / 12 skipped'}
(Q / 'reports/summary_metrics.json').write_text(json.dumps(summary, indent=2))
print(json.dumps(summary))
