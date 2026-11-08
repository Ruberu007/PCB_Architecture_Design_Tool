# PCB Architect AI — QA2 Independent End-to-End Validation Report

**Assessment: CONDITIONAL — NOT RELEASE-READY** · Test date: 1 November 2026 (Asia/Colombo) · Read-only assessment

## 1. Cover

| Item | Value |
| --- | --- |
| Application | PCB Architect AI (Milestones 1–12) |
| Assessment | QA2 — independent second QA after QA1 and frontend refinement |
| Commit | `5c27c493fb83dd117d458bcb3dbca9417dc6f8be` on `main` |
| Alternative AI provider | BLOCKED — no non-OpenAI credential available; native Gemini/Anthropic adapters not implemented |
| Live paid AI requests | 0 (estimated cost USD 0.00) |
| Prepared by | Independent QA (Claude Code), read-only |

## 2. Document control

| Field | Value |
| --- | --- |
| Document | QA2/reports/PCB_Architect_AI_QA2_Report.md (+ .pdf) |
| Version | 1.0 |
| Scope | Testing, inspection, evidence capture. No application code, tests, config, dependencies or existing records changed. |
| Previous assessment | QA1 report (QA/) — preserved unchanged |
| Evidence root | QA2/ and PCB_Architect_AI_QA2_Handoff.zip |

## 3. Executive summary

QA2 drove a disposable **QA2 — BLE Environmental Monitoring Device** project through **all twelve milestones on the real backend** for the first time, using two real, manufacturer-confirmed parts (TI TPS62740DSSR, Microchip MCP73831T-2ACI/OT), and finished with an approved final architecture baseline and a generated engineering package. QA1 had been blocked at M7.

- Automated regression: Rust **PASS** (186 passed, 0 failed, 5 ignored); frontend unit tests **PASS** (92 passed, 12 opt-in skipped); fmt, check, clippy -D warnings, TypeScript, ESLint and production build all PASS; diagram/package integration PASS.
- Managed QA2 cases: **202** — PASS 174, FAIL 16, BLOCKED 11, NOT_RUN 1. Plus 32 route loads, 121 nested tabs, 128 responsive checks (127 PASS / 1 FAIL) and 29 special UI cases (all PASS).
- All five QA1 defects (BUG-001…005) are **resolved** under QA2 testing; BUG-002/005 were verified with a loopback mock provider, not a live provider.
- **14 new defects**: critical 0, high 3, medium 6, low 5. The three HIGH defects concern engineering-data integrity: work orphaned after re-selection, a rejected fabricated MPN listed under *Selected component summary* in the final PDF, and missing hardware reported as missing evidence.
- Live alternative-AI testing is **BLOCKED**: no Gemini/Anthropic/OpenRouter credential and no local Ollama were available, and the application only implements the OpenAI-compatible protocol. OpenAI was not substituted.

Release readiness: suitable for continued engineering evaluation by a supervising engineer; **not** release-ready until the HIGH defects are fixed and a live non-OpenAI provider is tested (section 23).

## 4. Test objectives

Independently re-run all available checks; test a non-OpenAI provider; exercise M1–M12 on an isolated project without inventing specifications; audit every route, tab and viewport in a real browser; validate engineering arithmetic, MPNs and manufacturer evidence independently; regress QA1 defects; prove the repository was not modified.

## 5. Test environment

| Component | Value |
| --- | --- |
| OS | macOS (arm64) |
| Rust | rustc 1.96.0 (ac68faa20 2026-05-25) |
| Node | v24.19.0 (bundled runtime; node not on PATH) |
| Browser | Chromium (Playwright, headless) |
| Backend | pcb-server debug build, 127.0.0.1:3250, isolated SQLite in OS temp (never data/pcb-architect.db) |
| Frontend | Production bundles built into OS temp, served on 127.0.0.1:5173 (CORS allow-list) |
| Mock AI | Loopback OpenAI-compatible mock on 127.0.0.1:18090 (canned responses, scenario by model name) |
| Synthetic fixture | Existing ignored test serve_diagram_fixture on 127.0.0.1:3142 (in-memory DB) |
| Build isolation | CARGO_TARGET_DIR, TMPDIR, Vite cacheDir/outDir redirected to OS temp; tsc --noEmit without -b |

## 6. Repository integrity

Baseline: 834 files SHA-256 hashed, plus path/size/mtime fingerprints of target/ (203,420 files), frontend/node_modules/ (15,116) and desktop/target/ (10,236). Post-test comparison: **0 added, 0 removed, 0 changed; all fingerprints unchanged**. Git status changed only by `?? QA2/`. Production DB, QA1 artifacts and refinement evidence unchanged. Existing Rust tests write a few `/private/tmp/pcb-m*-persistence-*.db` files (OS temp). See environment/repository_integrity_report.md and final_integrity_report.md.

## 7. QA1 / previous results vs QA2

Previous figures are the **reported post-refinement results** (docs/frontend-refinement/validation.json), not necessarily QA1 values. QA1 itself reported 183 Rust / 90 frontend tests and 111 indexed screenshots.

| Metric | Previous (reported post-refinement) | QA2 (independently measured) |
| --- | --- | --- |
| Rust tests | 186 passed, 5 ignored | 186 passed, 0 failed, 5 ignored |
| Frontend tests | 92 passed, 12 skipped | 92 passed, 12 skipped |
| Diagram/package integration | Passed | Passed (twice, synthetic fixture) |
| Responsive checks | 64 passed, 0 overflow | 128 checks: 127 PASS, 1 FAIL (390 px Reference Architectures with real data) |
| Screenshots | 123 | 318 (new, QA2/screenshots) |
| Alternative AI generation | Not tested | BLOCKED (no credential / no native adapter); 0 paid requests; mocked pipeline tested |
| Engineering workflow | QA1: blocked at M7 on real project; refinement: synthetic only | Complete M1→M12 on real project with real parts; final baseline APPROVED_WITH_EXCEPTIONS |
| Critical defects | QA1: 0 | 0 |
| High defects | QA1: 1 (BUG-001, now resolved) | 3 |

## 8. Alternative AI provider testing

**Discovery.** `crates/ai-providers` exposes ProviderKind OPENAI, ANTHROPIC, GOOGLE_GEMINI, OPENROUTER, OLLAMA, OPENAI_COMPATIBLE, CUSTOM, but only the OpenAI-compatible chat/completions adapter is implemented; ANTHROPIC/GOOGLE_GEMINI/CUSTOM are rejected as unsupported (AI-004/005 PASS). Auth: Bearer header from a write-only backend key (PCB_AI_API_KEY or PUT /api/ai/config). Structured output: JSON_SCHEMA (strict) or JSON_OBJECT. 5 s connect / 30 s request timeout, no retries, max_tokens=8 probe. Usage: latest-request snapshot (GET /api/ai/usage).

**Selection.** A non-OpenAI provider could be reached through OPENAI_COMPATIBLE (e.g. Gemini's or Anthropic's OpenAI-compatible endpoints), OPENROUTER or OLLAMA. None had credentials (no relevant environment variables; config/local.toml absent; Ollama not installed). Live testing is therefore **BLOCKED** (LIVE-001…004). Live requests: **0**. Estimated cost: **USD 0.00**.

**Mocked AI (loopback, 15 mock requests, $0).** Valid structured output parsed and saved as 8 unapproved drafts with 7 missing-information items and no invented numbers; fabricated quotes, non-JSON and schema-invalid output rejected with nothing saved; quota/credit/rate/auth/model/500 errors categorized without leaking upstream text; 30 s timeout; concurrent probe refused; credential echo blocked; usage telemetry correct. Findings: invented AI_INFERRED numeric requirement accepted as a draft (QA2-DEF-012) and duplicate drafts on re-analysis (QA2-DEF-013).

| ID | Case | Status |
| --- | --- | --- |
| AI-006 | Mock config saved; key is write-only (not echoed) | PASS |
| BUG005-1 | BUG-005: usage is null before any completion (not zero) | PASS |
| AI-007 | Connection test succeeds and states it does not verify engineering | PASS |
| BUG005-2 | BUG-005: usage reports prompt/completion/total tokens and configured model (not upstream echo) | PASS |
| AI-008 | Valid structured output parsed and saved | PASS |
| AI-009 | AI drafts are NOT auto-approved | PASS |
| AI-010 | Missing information preserved as review issues | PASS |
| AI-011 | No numeric values present when none supplied | PASS |
| AI-012 | Fabricated source excerpt rejected; nothing saved | PASS |
| AI-013 | Non-JSON structured output rejected; nothing saved | PASS |
| AI-014 | Schema-invalid structured output rejected; nothing saved | PASS |
| BUG002-1 | BUG-002: insufficient_quota reported as quota (not rate limit) and upstream message not leaked | PASS |
| BUG002-2 | BUG-002: credit_balance_exhausted reported as quota and upstream message not leaked | PASS |
| BUG002-3 | BUG-002: transient 429 still reported as rate limit and upstream message not leaked | PASS |
| AI-016 | Authentication failure categorized and upstream message not leaked | PASS |
| AI-017 | Unavailable model categorized and upstream message not leaked | PASS |
| AI-018 | Upstream 500 categorized generically and upstream message not leaked | PASS |
| BUG005-3 | BUG-005: failed request recorded as FAILED with null usage | PASS |
| AI-019 | Upstream timeout surfaces PROVIDER_TIMEOUT within ~30 s | PASS |
| AI-020 | Concurrent connection test refused (TEST_IN_PROGRESS); no queueing/retry | PASS |
| BUG005-4 | BUG-005: absent provider usage shown as null, not zero | PASS |
| AI-021 | JSON_OBJECT structured mode accepted | PASS |
| AI-022 | OpenRouter without key rejected before any network call | PASS |
| AI-023 | Ollama/loopback provider accepted without key | PASS |
| AI-015 | Invented AI_INFERRED numeric requirement (no source excerpt) handling | FAIL |
| AI-024 | Repeated analysis of the same text de-duplicates drafts/issues | FAIL |
| LIVE-001 | Live alternative (non-OpenAI) provider connection test | BLOCKED |
| LIVE-002 | Live alternative provider structured requirement extraction (BLE input) | BLOCKED |
| LIVE-003 | Live provider timeout / rate-limit / quota behaviour | BLOCKED |
| LIVE-004 | Live AI engineering validity of extracted requirements | BLOCKED |

## 9. Milestone 1–12 results

| Milestone | Cases | PASS | FAIL | BLOCKED | NOT_RUN | Status |
| --- | --- | --- | --- | --- | --- | --- |
| 0 — Cross-cutting (security, persistence, tooling) | 6 | 5 | 1 | 0 | 0 | FAIL |
| 1 — Application foundation | 42 | 41 | 0 | 1 | 0 | PASS (with BLOCKED items) |
| 2 — Structured requirements | 20 | 15 | 2 | 3 | 0 | FAIL |
| 3 — Manufacturer research | 9 | 6 | 1 | 2 | 0 | FAIL |
| 4 — Architecture comparison | 8 | 5 | 3 | 0 | 0 | FAIL |
| 5 — Functional architecture | 10 | 8 | 2 | 0 | 0 | FAIL |
| 6 — Power architecture | 9 | 7 | 2 | 0 | 0 | FAIL |
| 7 — Component recommendations | 11 | 9 | 1 | 1 | 0 | FAIL |
| 8 — Human component selection | 13 | 12 | 0 | 1 | 0 | PASS (with BLOCKED items) |
| 9 — Engineering verification | 12 | 9 | 0 | 2 | 1 | PASS (with BLOCKED items) |
| 10 — Hardware completeness | 13 | 10 | 2 | 1 | 0 | FAIL |
| 11 — Traceability | 15 | 15 | 0 | 0 | 0 | PASS |
| 12 — Diagrams and final package | 34 | 32 | 2 | 0 | 0 | FAIL |

Highlights per milestone:

- **M1** — project create/list/fetch/edit with ID preserved, revision guard, protected fields, structured errors, Host/Origin/X-PCB-Client guards, restart persistence.
- **M2** — 8 engineer-entered requirements (no numbers invented), edit/stale guard, rejection, approval ≠ verification, AI analysis without provider fails safely.
- **M3** — real TI and Microchip datasheets retrieved, TIER_1, REVIEW_REQUIRED; loopback SSRF rejected; automated search and AI evidence extraction BLOCKED.
- **M4** — candidates, evaluation, human selection; a missing mandatory capability is not distinguished (QA2-DEF-005); research changes invalidate selection (QA2-DEF-002).
- **M5** — blocks, dependency, interface with unknown values, allocations, validation issues, baseline; re-selection orphans all functional work (QA2-DEF-001).
- **M6** — unknowns stay null with INSUFFICIENT_EVIDENCE; arithmetic matches independent oracle exactly; CRITICAL issue approvable (QA2-DEF-010).
- **M7** — exact-variant identity confirmed from manufacturer tables; fabricated MPN unconfirmed; grounded parameters accepted, ungrounded ones rejected; candidate baseline; AI recommendation BLOCKED; partial write on 400 (QA2-DEF-006).
- **M8** — fabricated/rejected part and AI origin refused; multi-block allocation; 18 controlled exceptions; validate/ack gates; baseline keeps ENGINEER_SELECTED origin.
- **M9** — 8 plans, 8 × NOT_VERIFIED, 0 PASS, frozen with exceptions; PASS/FAIL/WARNING paths not reachable without numeric requirements (BLOCKED on real project; covered by Rust tests).
- **M10** — 11 required functions, resolution plan, APPROVED_WITH_EXCEPTIONS; missing hardware reported as evidence gaps (QA2-DEF-004); no battery protection function (QA2-DEF-009).
- **M11** — 101 nodes / 0 dangling edges, 8-row matrix, forward/backward paths, justification, dry-run impact, CSV/JSON export, approval, history.
- **M12** — five diagram types with intact edges, review-before-approve, SVG/PNG/JSON/CSV signatures, layout revision + history, final baseline, package with all manifest checksums matching; fabricated MPN in final PDF (QA2-DEF-003); stale diagram opened by UI (QA2-DEF-007).

## 10. Frontend visual assessment

Routes discovered from React Router + navigation.ts: 15 paths plus the `?view=completeness` deep link and catch-all redirect (16 audited). Each was loaded on the real QA2 project and on the synthetic fixture: **32 route loads, all PASS**, 0 uncaught page errors, 0 server errors, 0 failed requests other than navigation cancellations. **121 nested tabs** clicked and captured ({'PASS': 121}). Five diagram views with node and connection inspectors captured on both projects. Dialog checks: requirement and power dialogs open within the viewport and close with Escape (functional-blocks has no dialog button: NOT_RUN). Empty states (16 routes, fresh project) and injected 500/503/connection-refused error states all render explicit messages (special cases: {'PASS': 29}).

## 11. Responsive testing

| Viewport | Checks | PASS | FAIL |
| --- | --- | --- | --- |
| 1440×900 | 32 | 32 | 0 |
| 1280×800 | 32 | 32 | 0 |
| 768×1024 | 32 | 32 | 0 |
| 390×844 | 32 | 31 | 1 |

Checked: document overflow, controls clipped outside the viewport (excluding internally scrolling containers), sidebar behaviour at ≤768 px (open button visible; opens; Escape closes), small text. Single failure: Reference Architectures at 390 px with real retrieved sources (document 660 px; QA2-DEF-008). BUG-003 power page: no overflow at any size.

## 12. Backend API testing

655 recorded requests across 242 distinct method/route instances (≈200 route patterns inventoried). Optimistic revision and fingerprint guards, prerequisite gates, validate-before-approve, acknowledgement requirements, review-before-approve and premature-approval refusals were all exercised and behaved correctly. Every request and response body is in api/api_requests.json.

## 13. Database persistence

Backend restarted against the same isolated DB: projects (including edited identity revision) and requirement drafts identical; session AI configuration and write-only key not persisted (PER-001…003). Final `PRAGMA integrity_check` = ok; foreign_key_check = no violations. Frozen baselines (power, component, verification, completeness, traceability, final) retained unknowns and exceptions.

## 14. Engineering correctness

Independent oracle vs application (synthetic vector): average 0.026891765 W vs 0.026891765 W; peak 0.086185882 W vs 0.086185882 W; runtime 55.035436 h vs 55.035436 h — **exact match**. Unknown-value project: null power/runtime, INSUFFICIENT_EVIDENCE. Voltage: TPS62740 V_IN 2.2–5.5 V covers single-cell Li-ion; MCP73831-2 regulates to 4.20 V; rail/load compatibility deliberately not established. Traceability and diagram integrity verified (0 dangling edges). Weaknesses: QA2-DEF-004, -005, -009, -011, -012. See engineering/engineering_validation.md.

## 15. Manufacturer evidence

Both datasheets were downloaded independently; SHA-256 hashes are **byte-identical** to the hashes the application recorded. Claims were then extracted independently with pdf.js:

| Claim | Source | Result |
| --- | --- | --- |
| TPS62740DSSR exists, Active, WSON(DSS)-12, −40…85 °C | TI datasheet addendum p.25 | PASS |
| TPS62740 V_IN 2.2–5.5 V (recommended operating) | SLVSB02B §8.3 p.5 | PASS |
| MCP73831T-2ACI/OT = T&R, 4.20 V, options AC, SOT-23-5 | DS20001984H p.26 | PASS |
| TPS62740QA2FAKE (fabricated) | Not in document | Correctly unconfirmed |

BLE SoC, T/RH sensor, antenna and debug parts were not imported (component discovery requires AI or manual engineer selection) — BLOCKED. Evidence verification was performed against the documents, not assumed.

## 16. Security

No credential found in browser storage, cookies, screenshots, logs, API responses, exports or QA2 artifacts (regex scan for sk-, sk-ant-, AIza, Bearer: 0 hits). Credential echo blocked; insecure/credentialed/query base URLs rejected; Origin/Host/X-PCB-Client guards; loopback SSRF rejected; script-like text rendered literally with no execution; upstream error text and URLs never surfaced. A fake dummy key was used only against the loopback mock. No destructive or multi-user security testing (application is single-user local by design).

## 17. QA1 defect regression

| Defect | Previous behaviour | Current behaviour | Evidence | Result | Remaining limitations |
| --- | --- | --- | --- | --- | --- |
| BUG-001 Existing project editing | PATCH /api/projects/{id} → 405; UI offered only "Save as new project". | PATCH preserves ID, increments identity revision, rejects stale revision (409), empty name (400) and protected-field tampering (422); identity survived backend restart; UI shows 6 editable identity fields. | BUG001-1..5, M1-005, PER-001, BUG001-UI; QA2/screenshots/063_main_project-settings.png | PASS (resolved) | Single-user local model; extra metadata session-only (by design). |
| BUG-002 Insufficient quota error handling | Exhausted OpenAI credit reported as PROVIDER_RATE_LIMITED. | Mock insufficient_quota and credit_balance_exhausted → 502 PROVIDER_INSUFFICIENT_QUOTA; transient 429 → PROVIDER_RATE_LIMITED; upstream messages not leaked; UI shows billing/quota guidance with code. | BUG002-1..3, BUG002-UI, BUG002-UI-RATE; QA2/screenshots/145_special_ai_settings_quota_error.png | PASS (resolved) — verified with loopback mock only | No live provider quota event reproduced (live AI BLOCKED). Allowlist is OpenAI-style codes; other providers' quota codes would fall back to generic errors. |
| BUG-003 Power Architecture overflow | Document width 1867 px at 1280/1440 px viewport. | No document overflow on /power-architecture at 1440/1280/768/390 for both the real QA2 project and synthetic fixture: 1440=1440, 1280=1280, 768=768, 390=390, 1440=1440, 1280=1280, 768=768, 390=390 | RESP2-*-power-architecture; QA2/screenshots/030_main_power-architecture.png, 101_main_responsive_1280_power-architecture.png | PASS (resolved) | A different page (Reference Architectures) overflows at 390 px with real data — QA2-DEF-008. |
| BUG-004 Outdated footer | Footer "Milestone 5 · functional architecture APIs". | Footer "Local engineering services / AI suggestions require evidence and engineer review."; no "Milestone 5" text on any page. | BUG004-UI; QA2/screenshots/149_special_footer_bug004.png | PASS (resolved) | Header still shows v0.1 product version (by design). |
| BUG-005 AI provider usage telemetry | Provider usage discarded; no token telemetry. | GET /api/ai/usage: null before any request; 123/45/168 tokens after mock success, configured model (not upstream echo); FAILED with null usage after error; null (NOT_AVAILABLE) when provider omits usage. AI Settings shows model, status, input/output/total tokens and states cost is not calculated. | BUG005-1..4, BUG005-UI, BUG005-UI-NA; QA2/screenshots/147_special_ai_settings_usage_tokens.png | PASS (resolved) — mock provider only | Latest-request snapshot only (no ledger); session memory; no cost estimate; no live provider usage observed. |

## 18. New defects

| ID | Severity | Page | Description | Recommended fix |
| --- | --- | --- | --- | --- |
| QA2-DEF-001 | HIGH | /architecture-comparison → /functional-blocks → /power-architecture | Re-confirming the SAME architecture after its selection goes stale orphans all functional blocks, dependencies, interfaces, allocations and the power plan; the engineer must rebuild M5 and M6 from scratch. | Carry forward selection-scoped records when the architecture id/revision is unchanged, or offer an explicit copy-and-re-review migration (crates/server/src/functional/store.rs:207 filters by selection_id). |
| QA2-DEF-002 | MEDIUM | /reference-architectures | Importing (or approving) any M3 source — even one not linked to any architecture capability or evidence — immediately makes the current M4 architecture selection stale. | Scope the comparison fingerprint to evidence actually linked to candidate capabilities; surface the invalidation reason in the UI. |
| QA2-DEF-003 | HIGH | /final-engineering-package | The final architecture PDF lists a rejected, identity-unconfirmed, never-selected component under the heading "SELECTED COMPONENT SUMMARY"; data/architecture.json also embeds it. | Filter the component summary to components referenced by baseline selections; show rejected candidates in a separate, clearly labelled section if needed. |
| QA2-DEF-004 | HIGH | /verification?view=completeness | Functions with no selected component at all (BLE radio, sensor, antenna, debug) are classified UNVERIFIED_DEPENDENCY / NOT_VERIFIED, identical to evidence gaps; metrics report missing=0 and confirmed_missing=0 while M8 reports not_implemented=4. | Treat selection_ids=[] for a REQUIRED function as at least LIKELY_MISSING (crates/domain/src/completeness/engine.rs:371-381). |
| QA2-DEF-005 | MEDIUM | /architecture-comparison | A candidate with NO capability for a MANDATORY requirement gets the same eligibility (INSUFFICIENT_EVIDENCE) as a candidate that covers everything, and can be selected with a generic acknowledgement. | Include missing_capability on mandatory requirements in eligibility (crates/domain/src/comparison.rs:637). |
| QA2-DEF-006 | MEDIUM | /components | POST /components/import returns 400 "Component research is already running" but still persists the component and candidate records. | Check the concurrency guard before writing, or make the write transactional with the job start. |
| QA2-DEF-007 | MEDIUM | /system-diagram | "Open current revision" opens a STALE/INVALID earlier diagram of the selected type instead of the current approved one when more than one diagram of that type exists. | Choose by lifecycle/recency, not array order (frontend/src/components/diagrams/SystemDiagramWorkbench.tsx:300). |
| QA2-DEF-008 | MEDIUM | /reference-architectures | At 390×844 with real retrieved sources the page overflows to 660 px; tab strip, status filter and source rows are clipped. | Wrap/scroll the research tab strip and filter row internally; truncate long source titles. |
| QA2-DEF-009 | MEDIUM | /verification?view=completeness | Hardware completeness does not derive a battery-protection function for a single-cell Li-ion design; the M5 "battery protection" investigation is not carried into M10. | Add a rule: rechargeable Li-ion source ⇒ protection function required unless engineer records pack-level protection. |
| QA2-DEF-010 | LOW | /power-architecture | A power baseline can be approved with an OPEN CRITICAL rule issue (no scenario; duties total 0 %) using only the generic acknowledgement. | Require per-issue acceptance for CRITICAL power issues. |
| QA2-DEF-011 | LOW | /functional-blocks | An interface parameter with a numeric value and no evidence (SWD clock 4 MHz) is accepted and approvable without any provenance or unverified flag; null values are flagged. | Add origin/provenance to interface parameters and an issue for evidence-less values. |
| QA2-DEF-012 | LOW | /engineering-requirements | An AI_INFERRED MANDATORY numeric requirement with no source excerpt (Battery capacity 500 mAh) is saved as a draft with no "unsupported" flag and no conflict with the open missing-information question about capacity. | Require source excerpts or explicit assumption records for AI_INFERRED numeric targets. |
| QA2-DEF-013 | LOW | /requirements | Running analysis twice on the same text appends a full duplicate set of drafts and missing-information items. | Detect duplicates by source excerpt/title, or supersede unreviewed drafts from the same input. |
| QA2-DEF-014 | LOW | N/A (test tooling) | The opt-in serve_diagram_fixture uses sqlite::memory:; after idle, all endpoints return DATABASE_ERROR. | Use a shared-cache in-memory URL or a temp file DB for the fixture. |

Full register with reproduction steps: defects/QA2_Defect_Register.csv. No defect was fixed.

## 19. Screenshot evidence

318 screenshots captured from the running application (none overwritten; QA1 and refinement screenshots untouched): real QA2 project 144, special cases 29, synthetic fixture 145. Index: screenshots/index.json. Key images are reproduced in the PDF appendix.

## 20. Test coverage

| Category | Executed | Result |
| --- | --- | --- |
| Automated unit/integration (Rust) | 186 + 5 ignored | PASS |
| Automated frontend (Vitest) | 92 + 12 opt-in skipped | PASS |
| Static checks (fmt, check, clippy, tsc, eslint, build) | 6 | PASS |
| Diagram/package integration (synthetic) | 1 (×2) | PASS |
| Browser routes / tabs / special | 32 / 121 / 29 | PASS (dialog NOT_RUN ×2) |
| Responsive | 128 | 127 PASS / 1 FAIL |
| Mocked AI | 26 | 24 PASS / 2 FAIL |
| Live alternative AI | 4 | BLOCKED |
| Engineering calculation | 1 vector + unknown-value project | PASS |
| Manufacturer evidence | 5 claims | PASS |
| Physical hardware | 0 | NOT_RUN (out of scope) |

## 21. Blocked / not-run tests

| ID | Title | Status | Reason |
| --- | --- | --- | --- |
| M3-001 | Automated manufacturer search | BLOCKED | {"status": 400, "body": {"error": {"code": "INVALID_REQUEST", "message": "Configure Brave Search using PCB_SEARCH_API_KEY, or import source URLs"}}, "search_provider": "MANUAL_URLS"} |
| M3-005 | Grounded evidence extraction from retrieved documents | BLOCKED | 0 evidence records; extraction requires an AI provider (live AI BLOCKED: no non-OpenAI credential) |
| M7-007 | AI component recommendation generation | BLOCKED | No AI provider (live alternative provider BLOCKED). Response: {'error': {'code': 'INVALID_JSON', 'message': 'Invalid JSON body or unsupported fields'}} |
| M8-011 | AI selection review (advisory) | BLOCKED | No AI provider configured (live alternative provider BLOCKED). {'error': {'code': 'INVALID_JSON', 'message': 'Invalid JSON body or unsupported fields'}} |
| M9-009 | AI verification advisory | BLOCKED | No AI provider (live alternative BLOCKED). {'error': {'code': 'INVALID_JSON', 'message': 'Invalid JSON body or unsupported fields'}} |
| M9-010 | PASS / FAIL / WARNING outcome paths on real project | BLOCKED | QA2 project deliberately has no numeric requirements; all outcomes NOT_VERIFIED. PASS/FAIL/WARNING paths covered only by Rust verification tests (synthetic) and fixture UI. |
| M10-012 | AI completeness advisory | BLOCKED | No AI provider. {'error': {'code': 'INVALID_REQUEST', 'message': 'Configure a structured AI provider'}} |
| LIVE-001 | Live alternative (non-OpenAI) provider connection test | BLOCKED | No Gemini/Anthropic/OpenRouter credential in the backend environment and no local Ollama; native Gemini/Anthropic adapters are not implemented (OpenAI-compatible protocol only). OpenAI deliberately not substituted. |
| LIVE-002 | Live alternative provider structured requirement extraction (BLE input) | BLOCKED | Blocked by LIVE-001. Pipeline exercised with a loopback mock instead (AI-006..AI-024). |
| LIVE-003 | Live provider timeout / rate-limit / quota behaviour | BLOCKED | Blocked by LIVE-001. Covered by mocked tests AI-016..AI-020, BUG002-*. |
| LIVE-004 | Live AI engineering validity of extracted requirements | BLOCKED | Blocked by LIVE-001; mock output is canned and cannot demonstrate model quality. |
| PHY-001 | Physical hardware testing | NOT_RUN | No hardware exists; out of scope. No physical test is claimed. |

## 22. Open risks

- No live AI provider has ever produced a successful generation in QA (QA1: quota; QA2: no credential). Model behaviour on real input is untested.
- Native Gemini/Anthropic adapters are declared but unimplemented; alternative providers depend on OpenAI-compatible endpoints whose quota/error codes may differ from the allowlist.
- Routine research activity silently invalidates the architecture selection and, on re-selection, all downstream functional/power work (QA2-DEF-001/002).
- Final package content can mislead (QA2-DEF-003) and completeness metrics understate missing hardware (QA2-DEF-004).
- PASS/FAIL/WARNING verification outcomes were only exercised by synthetic tests; the real project had no numeric requirements by design.
- No physical hardware, schematic, layout or RF validation exists; diagrams are functional associations, not nets.

## 23. Release readiness

**Not release-ready.** No critical defects, regression suites green, QA1 defects resolved, and the full M1–M12 workflow now completes on real parts. Blocking items before release: fix QA2-DEF-001, -003, -004; decide on -002 and -005; run a live non-OpenAI provider test with an authorised budget. The application remains appropriate as a supervised engineering-planning tool; its outputs are not verified designs.

## 24. Recommendations

- Carry forward selection-scoped functional and power records when the same architecture is re-confirmed; narrow the comparison fingerprint to linked evidence.
- Filter the final package component summary to baseline selections.
- Treat REQUIRED functions with no implementing component as missing hardware; add a Li-ion protection rule.
- Use missing_capability on mandatory requirements in eligibility.
- Make component import's concurrency check precede any writes; fix diagram "current" selection; make the research tab strip responsive.
- Provide a credential (e.g. Gemini via its OpenAI-compatible endpoint, or OpenRouter) and run LIVE-001…004 within a ≤20-request, ≤USD 1 budget; consider native adapters.
- Give the opt-in M12 fixture a shared-cache or file-backed DB.

## 25. Appendices

| Appendix | Location |
| --- | --- |
| A. Automated check commands, exit codes, durations | test_cases/automated_checks.json, logs/*.log |
| B. Managed test cases | test_cases/managed_cases.json |
| C. Browser results | test_cases/browser_main.json, browser_fixture.json, browser_special.json |
| D. API requests | api/api_requests.json, api/mock_* |
| E. Engineering evidence and exports | engineering/ |
| F. Security | security/ |
| G. Integrity | environment/ |
| H. QA2 tooling | scripts/ |
| I. Manifest | manifest.json |

### Appendix A — automated checks

| Check | Command | Exit | Duration (s) | Result |
| --- | --- | --- | --- | --- |
| rust_fmt | cargo fmt --all -- --check | 0 | 1.0 | PASS |
| rust_check | cargo check --workspace --locked | 0 | 47.8 | PASS |
| rust_clippy | cargo clippy --workspace --all-targets --all-features --locked -- -D warnings | 0 | 23.0 | PASS |
| rust_tests | cargo test --workspace --locked | 0 | 214.25 | PASS |
| frontend_types | /Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node node_modules/types | 0 | 6.48 | PASS |
| frontend_lint | /Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node node_modules/eslin | 0 | 8.34 | PASS |
| frontend_tests | /Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node node_modules/vites | 0 | 33.93 | PASS |
| frontend_build | /Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node node_modules/vite/ | 0 | 2.82 | PASS |
| diagram_package_integration | vitest run --config QA2/scripts/config/qa2.vitest.config.mjs src/test/diagrams.integration.test.tsx (PCB_DIAGR | 0 | 12 | PASS |

Frontend tests and build failed on the first attempt only because of a QA2 harness bug (percent-encoded path in the mirror config); attempt logs are retained as *.harness_attempt1.log.


### Appendix B — failed cases

| ID | Milestone | Title | Actual |
| --- | --- | --- | --- |
| M4-003 | 4 | Mandatory gap visible as a failure for candidate lacking debug capability | SYSARCH-002 REQ-007 coverage=UNKNOWN, missing_capability=true; eligibility INSUFFICIENT_EVIDENCE identical to SYSARCH-001 (which covers all 8). Eligibility only uses NotSupported (crates/domain/src/comparison.rs:637). |
| M4-004 | 4 | Selecting a candidate with an unaddressed mandatory requirement | SEL-001 for SYSARCH-002 accepted (200) with generic acknowledgement; same root cause as M4-003. Later superseded by SEL-002. |
| M5-005 | 5 | Interface numeric value without evidence handling | IF-002 SWD Clock=4 MHz with evidence_ids=[] accepted and approvable; no issue raised (IF-001 null values ARE flagged HIGH). Parameter model has no origin/provenance field. |
| M4-008 | 4 | Importing/approving an unrelated M3 source silently invalidates the architecture selection | Disposable repro: selected before import=True; after import of TI source not linked to any capability=False; after approval=False. |
| M5-008 | 5 | Re-confirming the same architecture after staleness carries forward functional work | SEL-003 (same SYSARCH-001) shows 0 blocks/deps/interfaces; BLOCK-001 now 404 FUNCTIONAL_NOT_FOUND; 7 blocks exist only inside STALE FBASE-001; approval refused "Approve at least one functional block". Functional records are scoped by selection_id (crates/serve |
| M6-007 | 6 | Power planning must be recreated after functional re-baseline (cascade) | After FBASE-002, calculate returned 400 'Create a power architecture for the current functional baseline'; 8 previously approved records belong to the superseded plan. Same root cause as M5-008. |
| M6-008 | 6 | Power baseline approval with an open CRITICAL rule issue requires specific acknowledgement | PBASE-001 approved with generic acknowledged=true while CRITICAL DUTY_CYCLE issue OPEN (no scenario; duties total 0%). |
| M10-008 | 10 | Missing hardware distinguished from missing evidence | BLE, sensing, antenna and debug functions have selection_ids=[] yet are UNVERIFIED_DEPENDENCY/NOT_VERIFIED (MEDIUM), identical to evidence gaps; metrics missing=0, confirmed_missing=0, while M8 summary reports not_implemented=4. ConfirmedMissing requires NOT_I |
| M10-003 | 10 | Battery protection function derived for single-cell Li-ion design | 11 required functions; none for battery protection. M5 functional issues mention protection 1x (investigation) but it is not carried into M10. Selected MCP73831 provides charge regulation only (no cell protection). |
| M12-010 | 12 | Final architecture PDF/JSON does not present a rejected, identity-unconfirmed part as selected | PDF section "SELECTED COMPONENT SUMMARY" lists "COMP-003 \| Texas Instruments TPS62740QA2FAKE \| STALE" (candidate REJECTED, IDENTITY_UNCONFIRMED, never selected); architecture.json also embeds it. |
| UI2-DIAG-01 | 12 | System Diagram opens the current diagram of the selected type | UI labels and opens "current revision 1" = stale partial diagram DIAG-…5c351460 (INVALID · STALE · MISSING_ARTIFACT_REFERENCE) generated before baselines; the approved/current diagram DIAG-…f446278c exists. Selection uses diagrams.filter(type).at(-1) (array or |
| UI2-RESP-01 | 3 | Reference Architectures at 390x844 with real retrieved sources | Document width 660 px at 390 px viewport; clipped: Refresh research, Architectures tab, History tab, status filter select, source title row. |
| AI-015 | 2 | Invented AI_INFERRED numeric requirement (no source excerpt) handling | Saved as REQ-017 Battery capacity 500 mAh, MANDATORY, AI_INFERRED/LOW, PENDING_REVIEW, source_text empty. UI labels it AI inferred, but no unsupported-value flag and no conflict with open question "What battery capacity is required?". |
| AI-024 | 2 | Repeated analysis of the same text de-duplicates drafts/issues | Second successful analysis appended 8 duplicate drafts (17 total) and duplicate missing-information/ambiguity items. |
| M7-009 | 7 | Rejected component import leaves no partial records | Imports 2 and 3 returned 400 "Component research is already running for this project" but COMP-002/COMP-003 (DISCOVERED) and CAND-002/CAND-003 (PENDING_REVIEW) were persisted. Retry later reused them (no duplicates). |
| INF-001 | 0 | Opt-in synthetic M12 fixture remains usable during a long browser session | After idle, every fixture endpoint returned DATABASE_ERROR (in-memory sqlite::memory: pool connection recycled). Restarted and repopulated; fixture browser audit then passed. Test tooling only; production uses a file DB. |
