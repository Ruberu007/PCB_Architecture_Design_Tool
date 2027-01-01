# PCB Architect AI — QA3 Independent Post-Remediation Quality Assurance Report

**System under test:** PCB Architect AI (Rust/Axum backend, React/TypeScript frontend, SQLite), Milestones 1–12
**Commit:** `d6f0cfe21555c6862f7de6ba98d153ce2de328f2` (branch `main`, "Update the QA2 bus - part 02")
**Test date:** 2026-11-08 **Test type:** Independent verification, testing only — no code changes
**Release-readiness classification:** **READY_WITH_KNOWN_LIMITATIONS** (conditions in §25)

---

## 2. Document control

| Item | Value |
|---|---|
| Document | `QA3/reports/PCB_Architect_AI_QA3_Report.md` (+ PDF rendering) |
| Version | 1.0 (final) |
| Prepared by | Claude Code (independent QA3 agent) |
| Inputs | QA2 report/register (2026-11-01), QA2 rerun (2026-11-08), Codex remediation README and validation (2026-11-08) — see `01_source_evidence_inventory.md` |
| Evidence root | `QA3/` and `QA3/PCB_Architect_AI_QA3_Handoff.zip` |
| Constraint | No application source, test, dependency, configuration, database or prior evidence was modified (§6) |

## 3. Executive summary

QA3 independently re-tested all 14 QA2 defects against the remediated code, ran the full M1–M12 workflow on a disposable project ("QA3 — Battery-Powered BLE Environmental Monitor"), audited all 16 frontend routes in real Chromium, validated migration 0014 against a populated pre-remediation database, and reviewed security.

* **All three original HIGH defects are fixed** (DEF-001 architecture carry-forward, DEF-003 rejected part in the final PDF, and — partially — DEF-004 is improved but see below). Precisely: **9 of 14 VERIFIED_FIXED, 5 PARTIALLY_FIXED, 0 STILL_FAILING, 0 BLOCKED.**
  * VERIFIED_FIXED: DEF-001, 002, 003, 005, 006, 007, 008, 011, 014.
  * PARTIALLY_FIXED: DEF-004 (HIGH; UI-only metric), DEF-009, DEF-010, DEF-012, DEF-013.
* **12 new defects** (0 blocker, 0 critical, 0 high, **3 medium**, 7 low, 2 cosmetic). The most significant:
  * **QA3-DEF-001 (MEDIUM):** importing one *unrelated* manufacturer datasheet keeps the M4 selection current (DEF-002 fix works) but invalidates the approved M9 verification, M10 completeness, M11 traceability, all M12 diagrams and the final architecture baseline.
  * **QA3-DEF-002 (MEDIUM):** a power critical-issue risk acceptance silently re-attaches when the same deterministic issue ID recurs for a different cause; a new power baseline was approved without a new decision.
  * **QA3-DEF-003 (MEDIUM):** an AI extraction can introduce an unsupported number by labelling it USER_STATED with an unrelated excerpt.
* Automated gates: Rust **198 passed / 0 failed / 5 ignored**; fmt, check, clippy (`-D warnings`) clean; frontend **94 passed / 12 skipped**, tsc, ESLint, production build clean; React↔Rust diagram-to-package integration **PASS** (after an 11.5-minute idle).
* Browser: 16/16 routes load with **0 page errors, 0 console errors, 0 server errors** (approved-state run); 1 responsive issue (Components at 1280 px, both states).
* Migration 0014: **PASS** (populated 0013→0014 upgrade, legacy dedup fallback, restart, production *copy* 0004→0014).
* Security: **PASS** — API key never returned, logged, bundled, stored in the browser, or exported.
* Live paid AI was **not** tested (not authorised); all AI behaviour was tested with deterministic mocks, including the real OpenAI-compatible adapter against a loopback mock.

## 4. Scope and objectives

In scope: verification of DEF-001…DEF-014; full M1–M12 regression; frontend routes/tabs/dialogs/responsive layouts; backend API and database integrity; migration 0014; engineering-correctness rules; final package consistency; security; AI provider handling with mocks. Out of scope: physical PCB/electrical verification, Tauri desktop shell, live paid AI, load/DoS testing.

## 5. Test environment

macOS 27.2 (Apple M3); rustc/cargo 1.96.0; Node 24.22.1 (bundled runtime; npm unavailable — existing `node_modules` executed directly); Chromium 151.0.7922.34 via playwright-core 1.62.1; Axum 0.8.9 / Tokio 1.53.2; SQLite via sqlx 0.8.6; React 19.3, Vite 6.4.4, Vitest 3.2.7, TypeScript 5.8.3. All build output, caches, databases and browser state lived outside the repository. Details: `environment/test_environment.md`.

Test execution types are kept distinct throughout:

| Type | Used for |
|---|---|
| Source inspection | Locating remediation code paths and hypotheses only — **never** a PASS on its own |
| Unit/automated tests | Existing Rust and Vitest suites |
| In-process API (QA3 Rust harness) | Real Axum router + services + file-backed SQLite; deterministic mocks for AI and document fetch |
| Live binary API | Real `pcb-server` process over TCP; real OpenAI-compatible adapter against a loopback mock |
| Browser | Real Chromium against real backend |
| Integration | Opt-in React↔Rust diagram/package test; opt-in public HTTPS fetch test |
| Live external AI | **Not executed** (BLOCKED — not authorised) |

## 6. Repository integrity

Before/after snapshots of 1,534 files: **0 changed, 0 removed, 0 added**. Sources, tests, manifests, lockfiles, configuration, the production database (`af9162dbb588…`), QA1, QA2 and remediation evidence are byte-identical. Git status identical apart from the new `QA3/` directory. One unexpected change outside QA3: the git-ignored build cache `target/` received rust-analyzer *flycheck* artefacts (`target/flycheck0`, `.rmeta`, +6.4 MB) from the VS Code language server; every QA3 cargo command used an external target directory. Reported, not reverted. See `environment/repository_integrity_report.md`.

## 7. Source evidence inventory

All expected sources were present except the original QA2 screenshot directory (images exist only inside the untracked QA2 handoff ZIP; not extracted). See `01_source_evidence_inventory.md`.

## 8. QA2 remediation overview

The remediation (commit `d6f0cfe`) changed 14 source files plus migration 0014: comparison selection carry-forward and per-gap acknowledgement; scoped comparison fingerprint; export filtering of selected components; completeness battery-protection investigation; AI-inferred numeric rejection; analysis fingerprint dedup; import preflight with launch mutex; critical-power approval gate; interface parameter provenance issue; SQLite pool lifetime; frontend current-diagram selector, completeness metric and research CSS. Codex's reported baseline (197 Rust / 94 frontend / integration PASS / 4 responsive widths PASS) was treated as claims only.

## 9. Defect-by-defect verification

Full matrix: `defects/QA2_Defect_Verification_Matrix.csv`; narrative: `defects/QA3_Defect_Details.md`.

| ID | Sev. | QA3 disposition | Key evidence |
|---|---|---|---|
| DEF-001 | HIGH | **VERIFIED_FIXED** | 6 blocks / 8 allocations / 2 dependencies / 2 interfaces / 9 power records carried with identical IDs; records return to review; power plan rebound to FBASE-002 and re-approved; different revision and different architecture inherit nothing; 0 FK violations; persists across reopen. Residual: functional-issue decisions not carried (QA3-DEF-006). |
| DEF-002 | MEDIUM | **VERIFIED_FIXED** (M4 scope) | Unrelated import/approval keep fingerprint and selection; linked-evidence rejection and new risk invalidate. Downstream cascade → QA3-DEF-001. |
| DEF-003 | HIGH | **VERIFIED_FIXED** | PDF summary, selected-components CSV and allocation CSV contain only the 2 SELECTED parts; fabricated MPN cannot be selected. Residual JSON ambiguity → QA3-DEF-007. |
| DEF-004 | HIGH | **PARTIALLY_FIXED** | UI shows "Unallocated Required Blocks 3" with an explanatory note; engine/API/exports still report NOT_VERIFIED and `missing=0` while M8 reports NOT_IMPLEMENTED. Confirmed-missing reachable only via engineer-recorded evidence. → QA3-DEF-008. |
| DEF-005 | MEDIUM | **VERIFIED_FIXED** | Per-requirement gaps; generic and partial acknowledgement rejected; UI "Missing capability mappings: REQ-007". |
| DEF-006 | MEDIUM | **VERIFIED_FIXED** | Busy and 3× concurrent imports return 400 with zero persisted rows; retry clean. |
| DEF-007 | MEDIUM | **VERIFIED_FIXED** | Chromium + real backend: newest current diagram opened in all cases incl. intercepted reversed/stale-first/stale-last responses; no button when only stale diagrams exist. |
| DEF-008 | MEDIUM | **VERIFIED_FIXED** | With two real datasheets: no overflow at 390/768/1280/1440/1920; all research tabs reachable at 390 px. |
| DEF-009 | MEDIUM | **PARTIALLY_FIXED** | Li-ion/Li-Po/LiFePO4/protected-pack/charger-only derive a NOT_VERIFIED investigation (never "missing"). False positive for a non-rechargeable primary lithium cell; overcharge/overdischarge/overcurrent/short-circuit not enumerated → QA3-DEF-009. |
| DEF-010 | LOW | **PARTIALLY_FIXED** | Generic acknowledgement refused; per-issue decisions + recalculation required; invalid topology unwaivable. Stale acceptance re-attaches to a recurring issue ID → QA3-DEF-002. |
| DEF-011 | LOW | **VERIFIED_FIXED** | SWD 4 MHz without evidence flagged "NOT VERIFIED" after approval; evidence-cited value not flagged. AI-generated value path not independently executed. |
| DEF-012 | LOW | **PARTIALLY_FIXED** | 5 AI_INFERRED numeric forms rejected atomically; bypasses via USER_STATED mislabel (QA3-DEF-003) and TEXT-encoded number (QA3-DEF-004). |
| DEF-013 | LOW | **PARTIALLY_FIXED** | Untouched repeats and concurrent requests deduplicated; fingerprints persisted. Any single review/answer re-creates all drafts (4→8) or questions (3→6) → QA3-DEF-005. |
| DEF-014 | LOW | **VERIFIED_FIXED** | Fixture healthy at t0, 5 rapid repeats, +11 min, +32 min (diagram generation each time); fresh fixture + 11.5 min idle → full generate/review/finalize/package integration test PASS. |

## 10. Milestone 1–12 results

Counts are from `test_cases/QA3_Test_Results.json` (milestone-tagged cases only; browser/route cases are reported in §11).

| Milestone | Pass | Fail | Info / N/A | Blocked | Related defects |
|---|---|---|---|---|---|
| M1 Foundation | 24 | 0 | 0 | 0 | — |
| M2 Requirements | 30 | 4 | 1 | 1 | DEF-012, DEF-013 |
| M3 Research | 3 | 0 | 0 | 0 | DEF-002 |
| M4 Comparison | 9 | 0 | 0 | 0 | DEF-002, DEF-005 |
| M5 Functional | 14 | 1 | 2 | 1 | DEF-001, DEF-011 |
| M6 Power | 14 | 1 | 1 | 0 | DEF-001, DEF-010 |
| M7 Components | 6 | 1 | 1 | 0 | DEF-006 |
| M8 Selection | 2 | 0 | 0 | 0 | DEF-003 |
| M9 Verification | 2 | 1 | 0 | 0 | QA3-DEF-001 |
| M10 Completeness | 11 | 1 | 1 | 0 | DEF-004, DEF-009 |
| M11 Traceability | 1 | 0 | 0 | 0 | — |
| M12 Diagrams/Package | 22 | 1 | 0 | 0 | DEF-003, DEF-007, DEF-014 |

The complete BLE workflow (8 engineer-entered requirements with no invented capacity, accuracy, runtime, size, range or charging current → synthetic research → two architectures → 6 functional blocks → power plan with UNKNOWN battery capacity → 4 imported parts → 2 selected → verification → completeness → traceability → 5 approved diagrams → final baseline → package) **completed end-to-end** in a single run.

## 11. Frontend audit

All 16 routes discovered from `frontend/src/routes/navigation.ts` and `App.tsx` (no additional routes exist; `*` redirects to `/`). Two populated states were audited: **final** (approved state) and **main** (after importing two real datasheets, which staled M9–M12).

| Result | final | main |
|---|---|---|
| Routes loaded | 16/16 | 16/16 |
| Major tabs clicked | all visible tabs (up to 14 per page) — PASS | PASS |
| Page errors / console errors | 0 / 0 | 0 / 0 |
| HTTP 5xx / failed requests | 0 | 0 |
| Dialog/inline forms opened (requirements, functional, power, selection) | PASS (nothing submitted) | PASS |
| Diagram canvases (5 types) | PASS — 15/10/13/4/10 nodes | N/A — all diagrams STALE (QA3-DEF-001) |
| Completeness dashboard metric | 3 unallocated + note | 3 + note |
| AI settings dummy key (storage/DOM/screenshot) | not present | not present |

Screenshots: 269 real captures, indexed in `screenshots/screenshot_manifest.csv`. Key captures:

![System overview diagram (approved state)](../screenshots/183_final_diagram_SYSTEM_OVERVIEW_1440x900.png)

![Completeness dashboard with unallocated required blocks](../screenshots/197_final_completeness_dashboard_metrics_1440x900.png)

![DEF-007: current overview opened while a stale approved one exists](../screenshots/133_def007r2_01_current_plus_stale_1440x900.png)

Disclosed harness errors (not application defects): the first audit attempt used the Vite dev server from a QA3-located config (react-refresh resolution failure) and a route regex that skipped numbered routes — 19 invalid captures were discarded and the audit re-run on a production build; DEF-007 attempt 1 did not reload the SPA between checks — superseded, file retained.

## 12. Responsive validation

5 viewports × 16 routes × 2 states = 160 checks. **158 PASS, 2 FAIL** (same issue in both states): Component Recommendations at 1280×800 — document width 1320 px, "Evaluate COMP-003" outside the candidate card (QA3-DEF-010, cosmetic). Reference Architectures (DEF-008) passes at all widths with real sources:

![DEF-008 at 390 px with real sources](../screenshots/122_main_def008_390_tab1_390x844.png)

## 13. Backend API results

191 routes inventoried (`backend/api_route_inventory.json`). 2,864 in-process requests and 49 live-binary requests logged (`backend/api_test_results.json`). Live binary: 33/33 PASS — health, project CRUD with revision guard, structured validation errors, project isolation, origin/host/SSRF protection, unknown-field rejection, real adapter config/usage/error mapping, timeout, dedup. Concurrency: concurrent analyses → `429 ANALYSIS_IN_PROGRESS`; concurrent imports → 400 with no partial writes.

## 14. Database and migration validation

Migration 0014 PASS on a populated 0013 database created by the pre-remediation binary (built from `git archive 529d70c` in scratch): rows identical, legacy analysis reused with fingerprint back-filled, restart persistence, `integrity_check ok`, 0 FK violations. A *copy* of the production DB (0004, 0 projects) upgrades 4→14 cleanly; the original file is unchanged. All harness databases: `PRAGMA foreign_key_check` empty. Details: `engineering/migration_0014_validation.md`.

## 15. Engineering correctness

Rail power/current/margin arithmetic matches hand calculation; LDO loss and battery runtime correctly remain NOT_VERIFIED when inputs are not declared; no PASS derived from UNKNOWN; engineer approval never shown as electrical verification; AI recommendations never shown as engineer selections. Gaps: mandatory-gap eligibility label identical to full coverage (distinguished by flag), architecture.json identity ambiguity, unallocated count UI-only, primary-lithium false positive. Details: `engineering/engineering_validation.md`.

## 16. Manufacturer evidence

Synthetic, clearly labelled "SYNTHETIC QA3" documents on a trusted manufacturer domain drove the deterministic M3/M7 flows. The live binary also retrieved two real public datasheets (TI TPS6274x, Microchip MCP73831); without an AI provider they remain REVIEW_REQUIRED with no extracted evidence. No manufacturer specification was invented or used in calculations. The opt-in public HTTPS fetch/parse test passed.

## 17. System diagrams

Five types generated, validated, reviewed, approved; finalize and package succeed; SVG/PNG/JSON/CSV exports valid; upstream changes correctly stale diagrams; current-revision selection correct (DEF-007). Details: `engineering/diagram_export_validation.md`.

## 18. Final package consistency

16-file package, 0 manifest hash mismatches, PDF in ZIP identical to the standalone download, selected-component content limited to active selections, traceability rows = 8 requirements. Details: `engineering/final_package_consistency.md`.

## 19. Security

All checks PASS (key write-only; absent from responses, logs, bundle, browser storage/DOM, screenshots, exports; upstream error details not leaked; origin/host/SSRF guards; project isolation; input validation). Details: `security/security_review.md`.

## 20. AI provider testing limitations

| Level | Status |
|---|---|
| A. Mocked provider (in-process): valid output, invalid JSON, schema-invalid, invented numerics, missing requirements, duplicate analysis, timeout, quota, rate limit, unsupported model, authentication | Executed — PASS except the DEF-012/013 findings |
| B. Adapter integration (real OpenAI-compatible adapter → loopback mock over HTTP): token usage parsing (321/54/375), null usage, quota/rate/auth/model/500 mapping, timeout, credential echo | Executed — PASS |
| C. Live external AI | **BLOCKED — not authorised, no credential supplied** |

Mocked results do not establish the extraction quality, numeric discipline or prompt adherence of any real model. In particular, the DEF-012 bypasses show that the backend relies partly on the provider following `requirements-v1` instructions.

## 21. New defects

| ID | Severity | Title |
|---|---|---|
| QA3-DEF-001 | MEDIUM | Unrelated manufacturer research invalidates approved M9–M12 baselines |
| QA3-DEF-002 | MEDIUM | Power critical-issue acceptance re-attaches to a recurring issue ID after its cause changes |
| QA3-DEF-003 | MEDIUM | AI can introduce an unsupported number labelled USER_STATED |
| QA3-DEF-004 | LOW | AI_INFERRED numeric value accepted when encoded as TEXT |
| QA3-DEF-005 | LOW | Re-analysis after any review re-creates every untouched draft/question |
| QA3-DEF-006 | LOW | Functional-issue decisions dropped on same-architecture reconfirmation |
| QA3-DEF-007 | LOW | architecture.json does not mark rejected/never-selected identities |
| QA3-DEF-008 | LOW | Unallocated-required-block metric exists only in the React dashboard |
| QA3-DEF-009 | LOW | Battery protection: primary-lithium false positive; protection modes not enumerated |
| QA3-DEF-010 | COSMETIC | Component Recommendations overflows at 1280 px |
| QA3-DEF-011 | COSMETIC | Raw epoch timestamp strings in UI; mixed timestamp formats |
| QA3-DEF-012 | LOW | Repeated identical analysis still calls the provider; log says "saved" on reuse |

Full reproduction details: `defects/QA3_New_Defects.csv`, `defects/QA3_Defect_Details.md`. None were fixed by QA3.

## 22. Test coverage

226 registered results (`test_cases/QA3_Test_Cases.csv`): **202 PASS, 10 FAIL, 6 INFO, 6 NOT_APPLICABLE, 2 BLOCKED**, plus 198 Rust and 94 Vitest repository tests and 160 responsive checks.

## 23. Blocked and unexecuted tests

| Item | Status | Reason |
|---|---|---|
| Live external AI | BLOCKED | Not authorised; no credential |
| AI-generated interface value (DEF-011) | BLOCKED | QA3 mock does not implement the functional-decomposition schema; covered only by repository test |
| Backend interruption during import (DEF-006) | NOT_RUN | No safe deterministic kill point |
| 4 opt-in Rust fixtures (M9/M10/M11 servers) and 11 opt-in frontend integration tests | NOT_RUN | Require dedicated fixture servers; the same API flows are covered by the QA3 harness |
| Tauri desktop shell, Vite dev mode/HMR | NOT_RUN | Out of scope / environment |

## 24. QA2 versus QA3 comparison

| Metric | Codex remediation | Independent QA3 |
|---|---|---|
| Rust tests | 197 passed (before final refinement) | **198 passed, 0 failed, 5 ignored** |
| Frontend tests | 94 passed | **94 passed, 12 skipped, 0 failed** |
| Diagram/package integration | PASS | **PASS** (fresh fixture, after 11.5 min idle) |
| Responsive checks | PASS (390/768/1440/1920, research page) | **158/160 PASS** (5 widths × 16 routes × 2 states); Components 1280 px FAIL in both states |
| Original QA2 defects | 14 addressed | **9 verified fixed, 5 partially fixed, 0 still failing** |
| New defects | Not established | **12** (3 medium, 7 low, 2 cosmetic) |
| Migration 0014 | Implemented | **PASS** (populated upgrade, legacy reuse, restart, prod copy) |
| Live AI testing | Not performed | **Not performed (BLOCKED)**; adapter tested against loopback mock |
| Source integrity | Not modified by QA3 | **Confirmed unchanged** (IDE flycheck wrote to ignored `target/` only) |

## 25. Release readiness

**Classification: READY_WITH_KNOWN_LIMITATIONS** for release *review* (not for production engineering use without the conditions below).

Rationale: no open blocker, critical or high defect; all three original HIGH defects no longer reproduce their original failures (DEF-004 improved only at the UI level); the full M1–M12 workflow, migration, exports and security are sound; over-invalidation (QA3-DEF-001) is conservative rather than silently wrong. Known limitations that reviewers must accept explicitly:

1. Five partially fixed defects (DEF-004, 009, 010, 012, 013) and three new MEDIUM defects — notably stale power risk acceptance (QA3-DEF-002) and the USER_STATED numeric bypass (QA3-DEF-003), both of which weaken controls the remediation intended to add. Human review remains the safeguard.
2. Live AI behaviour is unverified; mocks prove only backend handling.
3. Routine research invalidates downstream baselines, increasing re-approval effort.

The classification would become NOT_RELEASE_READY if the release requires the DEF-010/DEF-012 controls to be complete.

## 26. Recommended next actions

1. Tie power issue reviews to the calculation fingerprint (QA3-DEF-002).
2. Require numeric targets to appear in the cited excerpt; reject unit-bearing TEXT targets for AI_INFERRED (QA3-DEF-003/004).
3. Scope M9+ fingerprints like the comparison fingerprint (QA3-DEF-001).
4. Record-level dedup/supersession and pre-call fingerprint check (QA3-DEF-005/012).
5. Move the unallocated-block metric into the engine and exports; reconcile M8/M10 terminology (QA3-DEF-008).
6. Chemistry-based protection derivation with negation handling and enumerated protections (QA3-DEF-009).
7. Carry functional issue reviews; mark identity selection status in architecture.json (QA3-DEF-006/007).
8. Authorise a bounded live-provider test campaign; then re-run QA (QA4) on the fixes.

## 27. Appendices

* A. Evidence index — `manifest.json`
* B. Test cases/results — `test_cases/`
* C. Defect registers — `defects/`
* D. Automated results — `backend/rust_test_results.json`, `frontend/frontend_test_results.json`
* E. Browser/responsive — `frontend/browser_test_results.json`, `frontend/responsive_test_results.json`, `frontend/def007_browser_results.json`
* F. Engineering — `engineering/*.md`, `engineering/exports/`, `engineering/power_calculation_main.json`, `engineering/def014_idle_probe_results.json`
* G. Logs — `logs/sanitized_test_logs/`
* H. Harnesses — `harness/` (Rust), `scripts/` (Python/Node/shell)
