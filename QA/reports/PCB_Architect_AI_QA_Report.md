# PCB Architect AI — End-to-End QA Report

**Assessment: BLOCKED** · Test date: 25 October 2026 (Asia/Colombo)

## 1. Document control

Source commit `96939d76898cf981240de410ef44ec74c065d97c` on `main`. Assessment-only run; no application source fixes. The pre-existing untracked agent folder was left untouched.

## 2. Executive summary

Managed QA cases: **227**. PASS 188; FAIL 5; BLOCKED 25; NOT_RUN 5; NOT_APPLICABLE 4. Pass rate: **97.41%**, denominator PASS + FAIL only. Repeated polling requests are not counted as separate coverage.

Existing regression suites: **183 Rust tests passed**, 0 failed, 5 ignored; **90 frontend tests passed**, 12 opt-in tests skipped. These are separate from managed-case counts and are not presented as real OpenAI or physical-hardware tests.

Defects: 5 (critical 0, high 1). Real OpenAI requests: 4, concurrency 1, no automatic retries, below the 30-request limit. Cost estimate: **unknown**; no successful generation usage was returned. Target USD 2 is not a guaranteed spending cap.

Recorded execution window: 2423 seconds. All 14 routes visited in actual Chromium; 111 indexed screenshots. Browser route loading, negative guards, partial diagrams and controlled engineering vectors passed within their stated scope. The requested product did not reach an approved real-component/final-package baseline.

## 3. Objectives and scope

Exercise the actual local application across all 12 milestones, protect credentials, preserve unknown engineering values, document original defects and package reproducible evidence. No production projects were opened or modified. No schematic/PCB/production-readiness claim is made.

## 4. Test environment

- application: PCB Architect AI
- git_commit: 96939d76898cf981240de410ef44ec74c065d97c
- git_branch: main
- os: macOS-27.0.1-arm64-arm-64bit-Mach-O
- rust: rustc 1.96.0 (ac68faa20 2026-05-25)
- node: v24.19.0
- package_manager: npm (package-lock.json; direct bundled Node for configured scripts)
- database: Isolated sqlite:///private/tmp/pcb-e2e-qa-20261025.db
- backend: http://127.0.0.1:3150
- frontend: http://127.0.0.1:5173
- ai_provider: OpenAI
- model: gpt-4.1-mini
- test_date: 2026-10-25 Asia/Colombo
- Browser: Chromium 151.0.7922.34
- Viewports: 1440×900, 1280×800 and 768×1024. All routes were also checked at laptop/tablet sizes.

## 5. Architecture and inventory

Rust workspace, Axum/SQLx SQLite, React/Vite/React Flow. Inventory records **224 source-discovered method/route patterns** including runtime expressions; **47 patterns matched actual HTTP calls**. The audit exercised 50 normalized actual method/route patterns, including exploratory/invalid URLs. These numbers are not an assertion that every endpoint was tested. Unmatched entries remain NOT_RUN. See application_inventory.md and api_inventory.json for source references, pages, forms, tabs, tables, workers and exports.

## 6. Methodology

Source inspection → isolated runtime → bounded live provider probes → manual prerequisite workflow → real Chromium routes/tabs/forms/graphs and responsive checks → API negatives and persistence restart → independent arithmetic/manufacturer review → original defect register → report/ZIP verification. No fixture, screenshot or API success was fabricated. QA harness selector corrections and 201-status handling were harness changes only; they were not application fixes.

## 7. OpenAI API integration

The existing provider uses Chat Completions at /v1/chat/completions, with strict JSON_SCHEMA or JSON_OBJECT modes. It uses a 5-second connect timeout and 30-second request timeout, no automatic retries and a small max_tokens=8 connection probe. It does not expose upstream token usage. Model selected for bounded QA: gpt-4.1-mini, documented at https://developers.openai.com/api/docs/models/gpt-4.1-mini . Credentials were read without echo and passed through backend environment variables only; no credential was entered in browser storage or persisted in QA scripts.

| Request | Purpose | Status | Result |
|---|---|---|---|
| 1 | Real OpenAI authentication/model/text generation probe | 503 | {'error': {'code': 'PROVIDER_RATE_LIMITED', 'message': 'Provider rate limit reached'}} |
| 2 | Real OpenAI structured engineering requirement extraction | 503 | {'error': {'code': 'PROVIDER_RATE_LIMITED', 'message': 'Provider rate limit reached'}} |
| 3 | Direct authenticated model availability | 200 | {'error_code': None, 'error_type': None, 'model_id': 'gpt-4.1-mini', 'text': None, 'usage': None} |
| 4 | One bounded direct text probe to distinguish quota from transient limits | 429 | {'error_code': 'credit_balance_exhausted', 'error_type': 'insufficient_quota', 'model_id': None, 'text': None, 'usage': None} |

Direct model lookup succeeded (authentication and model record available). Generation failed with **insufficient_quota / credit_balance_exhausted**, HTTP 429. Backend mapped its probes to 503 PROVIDER_RATE_LIMITED. Further live generation was stopped. Successful text/structured parsing, invalid-model live handling, live timeout injection and real-part AI generation are not claimed. Existing adapter tests exercise controlled failures with mocks/local HTTP servers.

## 8. Milestone 1–12 results

| Milestone | Total | PASS | FAIL | BLOCKED | Status |
|---|---:|---:|---:|---:|---|
| 1 | 27 | 17 | 4 | 5 | BLOCKED |
| 2 | 13 | 11 | 0 | 2 | BLOCKED |
| 3 | 7 | 5 | 0 | 1 | BLOCKED |
| 4 | 7 | 6 | 0 | 1 | BLOCKED |
| 5 | 9 | 7 | 0 | 1 | BLOCKED |
| 6 | 19 | 18 | 0 | 1 | BLOCKED |
| 7 | 6 | 3 | 0 | 3 | BLOCKED |
| 8 | 2 | 1 | 0 | 1 | BLOCKED |
| 9 | 2 | 1 | 0 | 1 | BLOCKED |
| 10 | 2 | 1 | 0 | 1 | BLOCKED |
| 11 | 6 | 5 | 0 | 1 | BLOCKED |
| 12 | 17 | 16 | 0 | 1 | BLOCKED |

Counts exclude cross-cutting UI/regression/persistence cases assigned milestone 0. Manual approvals concerned user-stated intent or conceptual test records only. AI did not approve anything. M7–M10 and final positive engineering handoff paths remain blocked by their actual prerequisite baselines; a green route-loading test does not override those blocks.

## 9. Frontend audit

Every discovered route was visited in real headless Chromium. Nested research/comparison/functional/power/traceability tabs, verification subviews, all diagram selectors, forms, requirement search, graph fit/zoom and edit dialogs were exercised. No uncaught page errors were observed in the completed tab/interaction audit. Navigation-related ERR_ABORTED requests are retained in the network log and explicitly distinguish expected cancellations from server errors.

Responsive failure: the power input tab strip caused document overflow (1867 px at 1280 px viewport). Other responsive results concern render/overflow checks only, not comprehensive assistive-technology or touch-device certification.

## 10. Backend API results

Actual API request records: 125; normalized method/route patterns exercised: 50. Valid typed requests, missing fields, invalid IDs, incomplete prerequisites, optimistic revision guards, write-only credential configuration, cross-project diagram access, loopback source rejection and export signatures were checked. Exploratory 404s for unregistered routes are NOT_APPLICABLE, not application defects. Every unexecuted inventory entry remains NOT_RUN.

## 11. Persistence

An actual backend process was stopped and restarted against the same isolated SQLite database. Populated projects, approved requirements, conceptual architectures, functional blocks/baseline, power records/calculations, investigation-only traceability link, diagram revisions and export records retained identical row counts and snapshot hashes. SQLite integrity_check returned ok; foreign_key_check returned no violations. Empty component/verification/completeness/final-package tables were marked BLOCKED, not falsely called persistence passes.

## 12. Engineering accuracy

Controlled one-load arithmetic matched an independent oracle: 0.3716666666666667 W typical and 1.1049999999999998 W peak, including conversion efficiency and quiescent current. Unknown product current/runtime was not converted into zero or PASS. These are deliberately labeled QA test vectors, not measured device specifications. See engineering_validation.md and power_calculation_review.json. No battery runtime, RF range, sensor accuracy, exact PCB size, throughput or complete product electrical compatibility was established.

## 13. Manufacturer evidence

Independent checks used the actual Sensirion SHT40 page and TI BQ24074 datasheet, with scoped product-family/operating-range conclusions only. Exact orderable suffixes remain unqualified. An older Sensirion PDF URL was not retrievable through the browsing tool and is BLOCKED. The actual application fetched and hashed the TI PDF with AI extraction budget set to zero, retained it REVIEW_REQUIRED and created no engineering evidence claims. Document number/revision metadata still requires human review. See manufacturer_evidence_review.csv.

## 14. Security

Credentials remained in process memory/environment, not in frontend source, browser storage, screenshots or QA text artifacts. Existing local-only Host/Origin/X-PCB-Client controls rejected negative cases. A literal script-like requirement title was used only in the disposable secondary project; the browser escaping result is separately recorded. Same-ID requirement editing did not change the main project. Cross-project diagram lookup was rejected. Source URL preflight rejected loopback SSRF. No external systems were probed beyond authorized OpenAI requests, public manufacturer documents and local QA endpoints.

The application remains local/single-user/unauthenticated. Tests of local isolation do not establish multi-user identity/role authorization. No full malicious-document fuzzing or physical penetration test was performed.

## 15. Exports

Actual partial-diagram SVG/PNG/JSON/CSV files were downloaded and checked by byte signature; they are unapproved partial presentations, not a final engineering package. The requested product’s approved architecture PDF/ZIP generation was correctly blocked without compatible baselines. Positive frozen engineering-package generation, content/checksum and approval behaviors were exercised by the existing synthetic Rust integration suite; they are not real-part device or browser end-to-end successes. The separate QA PDF/ZIP produced by this assessment must not be confused with an approved product architecture package.

## 16. Original defects

| ID | Severity | Finding |
|---|---|
| BUG-001 | HIGH | Existing project identity cannot be updated |
| BUG-002 | MEDIUM | Exhausted OpenAI credit is presented as a generic rate limit |
| BUG-003 | MEDIUM | Power input tabs cause horizontal document overflow |
| BUG-004 | COSMETIC | Application footer still identifies Milestone 5 |
| BUG-005 | LOW | Provider response usage is discarded, preventing usage/cost telemetry |

### BUG-001 — Existing project identity cannot be updated

- **severity**: HIGH
- **priority**: P1
- **page**: /project-settings and /requirements
- **api**: PATCH /api/projects/{id}
- **steps**: Open an existing QA project; inspect name/description editing; issue PATCH with a changed name.
- **expected**: Persist an edit to the existing project identity.
- **actual**: HTTP 405; UI offers Save as new project and describes missing backend update support.
- **screenshot**: QA/screenshots/34_project-settings.png
- **log**: QA/api/api_test_results.json
- **impact**: Identity corrections require a new project rather than preserving the same engineering record.
- **resolution**: Add reviewed project-update semantics with validation and persistence; retest traceability identity.
- **status**: OPEN

### BUG-002 — Exhausted OpenAI credit is presented as a generic rate limit

- **severity**: MEDIUM
- **priority**: P2
- **page**: /ai-settings
- **api**: POST /api/ai/test and requirements/analyze
- **steps**: Use a valid model/key whose credit balance is exhausted; compare app error with one bounded direct provider diagnostic.
- **expected**: Distinguish exhausted credit from a transient rate limit without exposing secrets.
- **actual**: Backend: PROVIDER_RATE_LIMITED / Provider rate limit reached. Direct provider: HTTP 429, insufficient_quota / credit_balance_exhausted.
- **screenshot**: 
- **log**: QA/api/live_openai_requests.json
- **impact**: Users cannot distinguish a billing prerequisite from a retryable request burst.
- **resolution**: Parse an allowlisted upstream error code and return a sanitized quota-specific error.
- **status**: OPEN

### BUG-003 — Power input tabs cause horizontal document overflow

- **severity**: MEDIUM
- **priority**: P2
- **page**: /power-architecture
- **api**: N/A
- **steps**: Open power architecture at desktop/laptop width; inspect rightmost input tabs and document width.
- **expected**: Controls fit or scroll within their own accessible panel.
- **actual**: At 1280px the document width is 1867px; desktop audit also detected horizontal overflow.
- **screenshot**: QA/screenshots/08_power-architecture.png
- **log**: QA/test_cases/responsive_results.json
- **impact**: Rightmost controls require horizontal document scrolling; diagrams and forms lose available width.
- **resolution**: Constrain tab-strip width and add internal scrolling/wrapping; test all three viewports.
- **status**: OPEN

### BUG-004 — Application footer still identifies Milestone 5

- **severity**: COSMETIC
- **priority**: P3
- **page**: All routes
- **api**: GET /api/health reports milestone 12
- **steps**: Open AI Settings or any page; compare footer with backend health.
- **expected**: Current milestone/version information or a neutral capability label.
- **actual**: Footer says Milestone 5 · functional architecture APIs although health reports Milestone 12.
- **screenshot**: QA/screenshots/33_ai-settings.png
- **log**: frontend/src/components/layout/AppShell.tsx
- **impact**: Misleading document/application control label.
- **resolution**: Update the footer from authoritative application metadata.
- **status**: OPEN

### BUG-005 — Provider response usage is discarded, preventing usage/cost telemetry

- **severity**: LOW
- **priority**: P3
- **page**: /ai-settings and AI workflows
- **api**: AiResponse / Completion adapter models
- **steps**: Inspect Completion deserialization and AiResponse; inspect AI result response fields.
- **expected**: Expose sanitized token usage when the provider supplies it, or explicitly identify unsupported telemetry.
- **actual**: Completion retains choices only; AiResponse has text and verification_state only. No request token/cost telemetry is surfaced.
- **screenshot**: 
- **log**: crates/ai-providers/src/lib.rs:97 and :294
- **impact**: Operators cannot reconcile the QA spending target using application telemetry. No successful completion usage was available in this run.
- **resolution**: Retain sanitized usage/model/request metadata separately from credentials and content.
- **status**: OPEN

## 17. Coverage and unexecuted work

Managed-case CSV/JSON records expected and actual results, status, source/steps, defect linkage and timestamp. Default regression test skips and controlled mocked error paths are explicitly separated from real browser/provider calls. Test cases marked BLOCKED or NOT_RUN require a later execution; source inspection does not turn them green.

## 18. Open risks and readiness

**BLOCKED**. Objective readiness criteria: successful critical real-device workflow, no unresolved blocker/critical/high product defect, current compatible engineering approvals, tested final artifacts and preserved security. This run cannot satisfy them: exhausted OpenAI credit prevents live generation; required component/verification/completeness/final baselines were not established; BUG-001 remains HIGH. No physical hardware evidence exists. No ready-for-production assertion is made.

## 19. Recommendations

1. Restore OpenAI project credit, then rerun blocked live-generation cases within a new explicit budget.
2. Review BUG-001 through BUG-005 before authorizing fixes. No initial defects were silently corrected.
3. Configure a supported search provider or continue explicit manufacturer URL import; review document revisions and exact variants.
4. Finish real-device power assumptions/components and downstream approvals without converting missing evidence into PASS.
5. Re-run targeted and full regression/browser checks after any approved fixes.

## 20. Screenshot appendix

Every indexed image came from the running application; credentials were never typed into the browser. Full-page images retain original dimensions; focused graph capture is separately labeled. Extra initial/diagnostic screenshots may remain in the package and are not counted as indexed coverage.

| ID | Page / route | Test case | Status | File | Defects |
|---|---|---|---|---|---|
| SS-1 | application_startup — / | UI-1 | PASS | QA/screenshots/01_application_startup.png | - |
| SS-2 | dashboard — / | UI-1 | PASS | QA/screenshots/02_dashboard.png | - |
| SS-3 | requirements — /requirements | UI-2 | PASS | QA/screenshots/03_requirements.png | - |
| SS-4 | engineering-requirements — /engineering-requirements | UI-3 | PASS | QA/screenshots/04_engineering-requirements.png | - |
| SS-5 | reference-architectures — /reference-architectures | UI-4 | PASS | QA/screenshots/05_reference-architectures.png | - |
| SS-6 | architecture-comparison — /architecture-comparison | UI-5 | PASS | QA/screenshots/06_architecture-comparison.png | - |
| SS-7 | functional-blocks — /functional-blocks | UI-6 | PASS | QA/screenshots/07_functional-blocks.png | - |
| SS-8 | power-architecture — /power-architecture | UI-7 | PASS | QA/screenshots/08_power-architecture.png | BUG-003 |
| SS-9 | components — /components | UI-8 | PASS | QA/screenshots/09_components.png | - |
| SS-10 | component-selection — /component-selection | UI-9 | PASS | QA/screenshots/10_component-selection.png | - |
| SS-11 | verification — /verification | UI-10 | PASS | QA/screenshots/11_verification.png | - |
| SS-12 | hardware_completeness — /verification | UI-10 | PASS | QA/screenshots/12_hardware_completeness.png | - |
| SS-13 | traceability — /traceability | UI-11 | PASS | QA/screenshots/13_traceability.png | - |
| SS-14 | traceability_Overview — /traceability | UI-11 | PASS | QA/screenshots/14_traceability_Overview.png | - |
| SS-15 | traceability_Matrix — /traceability | UI-11 | PASS | QA/screenshots/15_traceability_Matrix.png | - |
| SS-16 | traceability_Graph — /traceability | UI-11 | PASS | QA/screenshots/16_traceability_Graph.png | - |
| SS-17 | traceability_Paths — /traceability | UI-11 | PASS | QA/screenshots/17_traceability_Paths.png | - |
| SS-18 | traceability_Components — /traceability | UI-11 | PASS | QA/screenshots/18_traceability_Components.png | - |
| SS-19 | traceability_Evidence — /traceability | UI-11 | PASS | QA/screenshots/19_traceability_Evidence.png | - |
| SS-20 | traceability_Verification — /traceability | UI-11 | PASS | QA/screenshots/20_traceability_Verification.png | - |
| SS-21 | traceability_Completeness — /traceability | UI-11 | PASS | QA/screenshots/21_traceability_Completeness.png | - |
| SS-22 | traceability_Change Impact — /traceability | UI-11 | PASS | QA/screenshots/22_traceability_Change_Impact.png | - |
| SS-23 | traceability_Issues — /traceability | UI-11 | PASS | QA/screenshots/23_traceability_Issues.png | - |
| SS-24 | traceability_Review — /traceability | UI-11 | PASS | QA/screenshots/24_traceability_Review.png | - |
| SS-25 | traceability_History — /traceability | UI-11 | PASS | QA/screenshots/25_traceability_History.png | - |
| SS-26 | traceability_Export — /traceability | UI-11 | PASS | QA/screenshots/26_traceability_Export.png | - |
| SS-27 | system-diagram — /system-diagram | UI-12 | PASS | QA/screenshots/27_system-diagram.png | - |
| SS-28 | diagram_SYSTEM_OVERVIEW — /system-diagram | UI-12 | PASS | QA/screenshots/28_diagram_SYSTEM_OVERVIEW.png | - |
| SS-29 | diagram_FUNCTIONAL_ARCHITECTURE — /system-diagram | UI-12 | PASS | QA/screenshots/29_diagram_FUNCTIONAL_ARCHITECTURE.png | - |
| SS-30 | diagram_COMPONENT_ARCHITECTURE — /system-diagram | UI-12 | PASS | QA/screenshots/30_diagram_COMPONENT_ARCHITECTURE.png | - |
| SS-31 | diagram_POWER_DISTRIBUTION — /system-diagram | UI-12 | PASS | QA/screenshots/31_diagram_POWER_DISTRIBUTION.png | - |
| SS-32 | diagram_INTERFACE_ARCHITECTURE — /system-diagram | UI-12 | PASS | QA/screenshots/32_diagram_INTERFACE_ARCHITECTURE.png | - |
| SS-33 | ai-settings — /ai-settings | UI-13 | PASS | QA/screenshots/33_ai-settings.png | BUG-004 |
| SS-34 | project-settings — /project-settings | UI-14 | PASS | QA/screenshots/34_project-settings.png | BUG-001 |
| SS-35 | dashboard_1280x800 — / | RESP-1280-/ | PASS | QA/screenshots/35_dashboard_1280x800.png | - |
| SS-36 | engineering-requirements_1280x800 — /engineering-requirements | RESP-1280-/engineering-requirements | PASS | QA/screenshots/36_engineering-requirements_1280x800.png | - |
| SS-37 | system-diagram_1280x800 — /system-diagram | RESP-1280-/system-diagram | PASS | QA/screenshots/37_system-diagram_1280x800.png | - |
| SS-38 | dashboard_768x1024 — / | RESP-768-/ | PASS | QA/screenshots/38_dashboard_768x1024.png | - |
| SS-39 | engineering-requirements_768x1024 — /engineering-requirements | RESP-768-/engineering-requirements | PASS | QA/screenshots/39_engineering-requirements_768x1024.png | - |
| SS-40 | system-diagram_768x1024 — /system-diagram | RESP-768-/system-diagram | PASS | QA/screenshots/40_system-diagram_768x1024.png | - |
| SS-41 | project_creation_form — /requirements | UI-PROJECT-FORM | PASS | QA/screenshots/41_project_creation_form.png | - |
| SS-42 | approved_manual_requirements — /engineering-requirements | UI-3 | PASS | QA/screenshots/42_approved_manual_requirements.png | - |
| SS-43 | reference-architectures_Sources 0 — /reference-architectures | UI-4 | PASS | QA/screenshots/43_reference-architectures_Sources_0.png | - |
| SS-44 | reference-architectures_Evidence 0 — /reference-architectures | UI-4 | PASS | QA/screenshots/44_reference-architectures_Evidence_0.png | - |
| SS-45 | reference-architectures_Coverage — /reference-architectures | UI-4 | PASS | QA/screenshots/45_reference-architectures_Coverage.png | - |
| SS-46 | reference-architectures_Architectures 0 — /reference-architectures | UI-4 | PASS | QA/screenshots/46_reference-architectures_Architectures_0.png | - |
| SS-47 | reference-architectures_History — /reference-architectures | UI-4 | PASS | QA/screenshots/47_reference-architectures_History.png | - |
| SS-48 | architecture-comparison_Candidates — /architecture-comparison | UI-5 | PASS | QA/screenshots/48_architecture-comparison_Candidates.png | - |
| SS-49 | architecture-comparison_Coverage — /architecture-comparison | UI-5 | PASS | QA/screenshots/49_architecture-comparison_Coverage.png | - |
| SS-50 | architecture-comparison_Decision matrix — /architecture-comparison | UI-5 | PASS | QA/screenshots/50_architecture-comparison_Decision_matrix.png | - |
| SS-51 | architecture-comparison_Criteria — /architecture-comparison | UI-5 | PASS | QA/screenshots/51_architecture-comparison_Criteria.png | - |
| SS-52 | architecture-comparison_Risks — /architecture-comparison | UI-5 | PASS | QA/screenshots/52_architecture-comparison_Risks.png | - |
| SS-53 | architecture-comparison_AI recommendation — /architecture-comparison | UI-5 | PASS | QA/screenshots/53_architecture-comparison_AI_recommendation.png | - |
| SS-54 | architecture-comparison_Selection history — /architecture-comparison | UI-5 | PASS | QA/screenshots/54_architecture-comparison_Selection_history.png | - |
| SS-55 | functional-blocks_Overview — /functional-blocks | UI-6 | PASS | QA/screenshots/55_functional-blocks_Overview.png | - |
| SS-56 | functional-blocks_Diagram — /functional-blocks | UI-6 | PASS | QA/screenshots/56_functional-blocks_Diagram.png | - |
| SS-57 | functional-blocks_Blocks — /functional-blocks | UI-6 | PASS | QA/screenshots/57_functional-blocks_Blocks.png | - |
| SS-58 | functional-blocks_Dependencies — /functional-blocks | UI-6 | PASS | QA/screenshots/58_functional-blocks_Dependencies.png | - |
| SS-59 | functional-blocks_Interfaces — /functional-blocks | UI-6 | PASS | QA/screenshots/59_functional-blocks_Interfaces.png | - |
| SS-60 | functional-blocks_Requirement allocation — /functional-blocks | UI-6 | PASS | QA/screenshots/60_functional-blocks_Requirement_allocation.png | - |
| SS-61 | functional-blocks_Missing functions — /functional-blocks | UI-6 | PASS | QA/screenshots/61_functional-blocks_Missing_functions.png | - |
| SS-62 | functional-blocks_Engineering issues — /functional-blocks | UI-6 | PASS | QA/screenshots/62_functional-blocks_Engineering_issues.png | - |
| SS-63 | functional-blocks_Human review — /functional-blocks | UI-6 | PASS | QA/screenshots/63_functional-blocks_Human_review.png | - |
| SS-64 | functional-blocks_Baseline history — /functional-blocks | UI-6 | PASS | QA/screenshots/64_functional-blocks_Baseline_history.png | - |
| SS-65 | power_Power sources — /power-architecture | UI-7 | PASS | QA/screenshots/65_power_Power_sources.png | BUG-003 |
| SS-66 | power_Voltage rails — /power-architecture | UI-7 | PASS | QA/screenshots/66_power_Voltage_rails.png | BUG-003 |
| SS-67 | power_Conversion stages — /power-architecture | UI-7 | PASS | QA/screenshots/67_power_Conversion_stages.png | BUG-003 |
| SS-68 | power_Functional loads — /power-architecture | UI-7 | PASS | QA/screenshots/68_power_Functional_loads.png | BUG-003 |
| SS-69 | power_Operating modes — /power-architecture | UI-7 | PASS | QA/screenshots/69_power_Operating_modes.png | BUG-003 |
| SS-70 | power_Load current profiles — /power-architecture | UI-7 | PASS | QA/screenshots/70_power_Load_current_profiles.png | BUG-003 |
| SS-71 | power_Operating scenarios — /power-architecture | UI-7 | PASS | QA/screenshots/71_power_Operating_scenarios.png | BUG-003 |
| SS-72 | power_Source selection — /power-architecture | UI-7 | PASS | QA/screenshots/72_power_Source_selection.png | BUG-003 |
| SS-73 | power_Power sequencing — /power-architecture | UI-7 | PASS | QA/screenshots/73_power_Power_sequencing.png | BUG-003 |
| SS-74 | power_Battery parameters — /power-architecture | UI-7 | PASS | QA/screenshots/74_power_Battery_parameters.png | BUG-003 |
| SS-75 | power_Charging requirements — /power-architecture | UI-7 | PASS | QA/screenshots/75_power_Charging_requirements.png | BUG-003 |
| SS-76 | power_graph_focus — /power-architecture | UI-7 | PASS | QA/screenshots/76_power_graph_focus.png | - |
| SS-77 | requirements_search_BLE — /engineering-requirements | UI-3 | PASS | QA/screenshots/77_requirements_search_BLE.png | - |
| SS-78 | requirement_edit_dialog — /engineering-requirements | UI-3 | PASS | QA/screenshots/78_requirement_edit_dialog.png | - |
| SS-79 | add_functional_block_dialog — /functional-blocks | UI-6 | PASS | QA/screenshots/79_add_functional_block_dialog.png | - |
| SS-80 | escaped_text_probe — /engineering-requirements | UI-3 | PASS | QA/screenshots/80_escaped_text_probe.png | - |
| SS-81 | power_diagram_focused — /power-architecture | UI-7 | PASS | QA/screenshots/81_power_diagram_focused.png | - |
| SS-82 | Project dashboard — / | RESP-1280-/ | PASS | QA/screenshots/82_responsive_1280_dashboard.png | - |
| SS-83 | Product requirements — /requirements | RESP-1280-/requirements | PASS | QA/screenshots/83_responsive_1280_requirements.png | - |
| SS-84 | Engineering requirements — /engineering-requirements | RESP-1280-/engineering-requirements | PASS | QA/screenshots/84_responsive_1280_engineering-requirements.png | - |
| SS-85 | Reference architectures — /reference-architectures | RESP-1280-/reference-architectures | PASS | QA/screenshots/85_responsive_1280_reference-architectures.png | - |
| SS-86 | Architecture comparison — /architecture-comparison | RESP-1280-/architecture-comparison | PASS | QA/screenshots/86_responsive_1280_architecture-comparison.png | - |
| SS-87 | Functional blocks — /functional-blocks | RESP-1280-/functional-blocks | PASS | QA/screenshots/87_responsive_1280_functional-blocks.png | - |
| SS-88 | Power architecture — /power-architecture | RESP-1280-/power-architecture | FAIL | QA/screenshots/88_responsive_1280_power-architecture.png | BUG-003 |
| SS-89 | Component recommendations — /components | RESP-1280-/components | PASS | QA/screenshots/89_responsive_1280_components.png | - |
| SS-90 | Human component selection — /component-selection | RESP-1280-/component-selection | PASS | QA/screenshots/90_responsive_1280_component-selection.png | - |
| SS-91 | Engineering verification — /verification | RESP-1280-/verification | PASS | QA/screenshots/91_responsive_1280_verification.png | - |
| SS-92 | Engineering traceability — /traceability | RESP-1280-/traceability | PASS | QA/screenshots/92_responsive_1280_traceability.png | - |
| SS-93 | System architecture diagram — /system-diagram | RESP-1280-/system-diagram | PASS | QA/screenshots/93_responsive_1280_system-diagram.png | - |
| SS-94 | AI provider settings — /ai-settings | RESP-1280-/ai-settings | PASS | QA/screenshots/94_responsive_1280_ai-settings.png | - |
| SS-95 | Project settings — /project-settings | RESP-1280-/project-settings | PASS | QA/screenshots/95_responsive_1280_project-settings.png | BUG-001 |
| SS-96 | Project dashboard — / | RESP-768-/ | PASS | QA/screenshots/96_responsive_768_dashboard.png | - |
| SS-97 | Product requirements — /requirements | RESP-768-/requirements | PASS | QA/screenshots/97_responsive_768_requirements.png | - |
| SS-98 | Engineering requirements — /engineering-requirements | RESP-768-/engineering-requirements | PASS | QA/screenshots/98_responsive_768_engineering-requirements.png | - |
| SS-99 | Reference architectures — /reference-architectures | RESP-768-/reference-architectures | PASS | QA/screenshots/99_responsive_768_reference-architectures.png | - |
| SS-100 | Architecture comparison — /architecture-comparison | RESP-768-/architecture-comparison | PASS | QA/screenshots/100_responsive_768_architecture-comparison.png | - |
| SS-101 | Functional blocks — /functional-blocks | RESP-768-/functional-blocks | PASS | QA/screenshots/101_responsive_768_functional-blocks.png | - |
| SS-102 | Power architecture — /power-architecture | RESP-768-/power-architecture | PASS | QA/screenshots/102_responsive_768_power-architecture.png | BUG-003 |
| SS-103 | Component recommendations — /components | RESP-768-/components | PASS | QA/screenshots/103_responsive_768_components.png | - |
| SS-104 | Human component selection — /component-selection | RESP-768-/component-selection | PASS | QA/screenshots/104_responsive_768_component-selection.png | - |
| SS-105 | Engineering verification — /verification | RESP-768-/verification | PASS | QA/screenshots/105_responsive_768_verification.png | - |
| SS-106 | Engineering traceability — /traceability | RESP-768-/traceability | PASS | QA/screenshots/106_responsive_768_traceability.png | - |
| SS-107 | System architecture diagram — /system-diagram | RESP-768-/system-diagram | PASS | QA/screenshots/107_responsive_768_system-diagram.png | - |
| SS-108 | AI provider settings — /ai-settings | RESP-768-/ai-settings | PASS | QA/screenshots/108_responsive_768_ai-settings.png | - |
| SS-109 | Project settings — /project-settings | RESP-768-/project-settings | PASS | QA/screenshots/109_responsive_768_project-settings.png | BUG-001 |
| SS-110 | Manufacturer source fetched; review pending; zero AI extraction calls — /reference-architectures | M3-REAL-FETCH | PASS | QA/screenshots/110_manufacturer_retrieval_pending_review.png | - |
| SS-111 | Stale partial diagram after actual source-context change — /system-diagram | QA-STALE | PASS | QA/screenshots/111_stale_partial_diagram.png | - |

## 21. Artifact index

- inventory/application_inventory.md; inventory/environment.json; inventory/browser.json
- test_cases/test_cases.csv; test_cases/test_results.json; test_cases/automated_checks.json
- api/api_inventory.json; api/api_test_results.json; api/live_openai_requests.json
- defects/defect_register.csv; defects/defect_details.md
- engineering/engineering_validation.md; engineering/manufacturer_evidence_review.csv
- logs/sanitized_backend.log; logs/sanitized_frontend.log; logs/browser_console.json
- screenshots/index.json and original PNGs
- manifest.json with SHA256 of each payload; root PCB_Architect_AI_QA_Handoff.zip

## 22. Final execution summary (30 requested items)

1. Repository inspected at 96939d76898cf981240de410ef44ec74c065d97c.
2. Startup: backend/frontend PASS in isolated runtime.
3. OpenAI: model authentication PASS; generation BLOCKED by credit exhaustion.
4. Model: gpt-4.1-mini.
5. Live requests: 4.
6. Cost: unknown; no successful generation usage available.
7. Milestones: see measured table; no blanket all-12 success claim.
8. Frontend routes discovered: 14.
9. Frontend routes visited: 14.
10. Indexed screenshots: 111.
11. API source patterns: 224.
12. Matched inventory patterns executed: 47; actual normalized patterns: 50.
13. Engineering: controlled arithmetic/unknown handling PASS; whole-device/physical validation blocked.
14. Manufacturer evidence: two scoped primary-source checks PASS; exact suffix/older PDF cases blocked.
15. Security: scoped local controls, escaping, storage and isolation checks recorded; no multi-user certification.
16. Managed cases: 227.
17. Passed: 188.
18. Failed: 5.
19. Blocked: 25.
20. Not run: 5; not applicable: 4.
21. Defects: 5.
22. Critical application defects: 0 confirmed.
23. High application defects: 1.
24. Release readiness: BLOCKED.
25. Reports: QA/reports/PCB_Architect_AI_QA_Report.pdf and .md.
26. Screenshots: QA/screenshots/.
27. Defects: QA/defects/defect_register.csv.
28. Handoff: PCB_Architect_AI_QA_Handoff.zip.
29. Limitations: quota, missing engineering prerequisites, unexecuted positive live paths and physical testing.
30. Recommended fixes and retest order: section 19.
