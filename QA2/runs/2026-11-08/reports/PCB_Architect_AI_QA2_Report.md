# PCB ARCHITECT AI

# QA2 - Independent End-to-End Validation

**Read-only rerun - 8 November 2026 (Asia/Colombo)**

**Release readiness: BLOCKED / NOT RELEASE-READY**

Alternative live AI: BLOCKED. Five current findings: 2 HIGH, 2 MEDIUM, 1 LOW. No application fixes were made.

Evidence root: QA2/runs/2026-11-08/. Existing QA1, refinement and prior QA2 records are preserved.

## 1. Cover and assessment scope

Independent testing of the current application across milestones 1-12. The previous QA2 assessment is already committed; this dated rerun supplies new execution evidence without replacing it. This is software and engineering-record validation, not physical hardware qualification.

## 2. Document control

| Field | Value |
|---|---|
| Tested commit | 529d70cf414c05296c1b22223503ff03c2fc7b63 |
| Branch | main |
| Version | Independent QA2 rerun 1.0 |
| Prepared by | Codex, independent assessment workflow |
| Application modifications | None |
| Previous evidence | QA/, docs/frontend-refinement/, existing QA2/ - unchanged |
| New output | QA2/runs/2026-11-08/ only |

## 3. Executive summary

The isolated BLE project exercised all 12 milestones, reached an APPROVED_WITH_EXCEPTIONS final architecture baseline, and generated a package whose manifest hashes match. This does not establish a complete or electrically verified device. Eight requirements remained NOT_VERIFIED in verification; missing implementations and accepted review exceptions were retained.

Fresh regression: 186 Rust tests passed (5 opt-in fixtures ignored), 92 frontend tests passed (12 opt-in tests skipped), and the separately enabled existing diagram/package integration passed. TypeScript, ESLint, production build, rustfmt, cargo check and clippy passed.

Managed cases: 194 - 173 PASS, 3 FAIL, 11 BLOCKED, 6 NOT_APPLICABLE, 1 NOT_RUN. These are separate from unit-test totals and browser checks. Browser evidence: 48 route loads, 171 tab interactions, 192 responsive executions over 64 unique route/viewport combinations, 29 special cases and 2 focused cases. Two responsive failures reproduce one phone-layout defect in two populated project states. A focused current-diagram selection check also failed.

447 new screenshot files are retained. There were no uncaught page exceptions in completed route audits. No live paid AI request was issued. Alternative model quality remains untested.

## 4. Test objectives

Protect the repository and existing records; independently rerun available checks; discover a supported alternative provider; exercise the stated BLE intent without inventing device specifications; inspect every route and major tab; verify representative arithmetic and exact manufacturer variants; regress the five QA1 findings; document defects without correction.

## 5. Test environment

| Item | Actual environment |
|---|---|
| OS | macOS-27.2-arm64-arm-64bit-Mach-O |
| Rust | rustc 1.96.0 (ac68faa20 2026-05-25) |
| Node | v24.19.0 |
| Browser | Real headless Chromium 151 via existing Playwright runtime |
| Main QA API | Loopback port 3250; separate temporary SQLite database |
| UI | Temporary production build served at 127.0.0.1:5173 |
| Mock | Loopback port 18090; canned responses only |
| Synthetic fixture | Existing ignored M12 fixture on port 3142; in-memory database |
| Build isolation | CARGO_TARGET_DIR, TMPDIR, Vite cacheDir/outDir redirected to fresh OS temp |
| Configuration | New QA-only mirrors; application configuration and lockfiles unchanged |

Initial API exploration used the existing compiled executable. Rust checks/tests independently rebuilt current source into temporary storage. The final restart/smoke/persistence run used that freshly built executable. Fixture browser traffic was routed to the real temporary fixture API without rewriting its responses.

## 6. Repository integrity

PASS. SHA-256 protected 1013 files, including prior QA2 evidence. No protected file was added, removed or changed. Source, configuration, manifests, lockfiles, migration source, production database, QA1 reports/screenshots and previous refinement/QA2 records are unchanged. Heavy dependency/build-tree path/size/mtime fingerprints are unchanged. Git status and commit match the baseline.

The production database was inspected through SQLite read-only mode and contains 0 projects. Its byte hash is unchanged. Only the new disposable database was initialized with existing migrations. No existing schema or project record was migrated or edited. See environment/final_integrity_report.md and per-file snapshots.

## 7. Previous reported results versus this QA2 rerun

The previous figures below are reported post-refinement results, not automatically QA1 results or fresh QA2 passes.

| Metric | Previous reported post-refinement | Independent rerun |
|---|---|
| Rust tests | 186 passed | 186 passed; 5 ignored |
| Frontend tests | 92 passed | 92 passed; 12 skipped |
| Diagram/package integration | Passed | Passed, separately enabled |
| Responsive | 64 passed | 64 unique combinations in 3 states; 190/192 executions pass |
| Screenshots | 123 | 447 new captures |
| Alternative AI generation | Not retested | BLOCKED; 0 live requests |
| Engineering workflow | Previously reported completion | Main disposable project reached M12 with explicit exceptions |
| Confirmed critical defects | Not a fresh result | 0 confirmed in this scope |
| Confirmed high defects | Not a fresh result | 2 |

All five current findings reproduce issues already recorded in the committed earlier QA2 register. No additional previously undocumented defect was confirmed. Historical records are not closed or edited by this assessment.

## 8. Alternative AI provider testing

The implemented transport is OpenAI-compatible Chat Completions. OPENROUTER, OLLAMA and OPENAI_COMPATIBLE are exposed as available; native GOOGLE_GEMINI and ANTHROPIC adapters are unavailable. Provider configuration is write-only for credentials; structured JSON_SCHEMA and JSON_OBJECT modes are supported. The adapter has a 5-second connection timeout, 30-second request timeout, bounded responses and sanitized error categories.

No supported non-OpenAI credential was available to this QA runtime; no local Ollama service was available. No live provider or model was selected. Live authentication, model availability, structured generation and live engineering validity are BLOCKED. Paid usage was not authorized. OpenAI was not substituted.

| Live control/result | Value |
|---|---|
| Live requests | 0 |
| Model / provider | NOT_AVAILABLE |
| Estimated provider cost | UNKNOWN; no paid request issued; pricing not assessed |
| Allowed request ceiling / concurrency | 20 / 1, if separately authorized |
| Automatic retries | 0 |
| Cost target | USD 1.00 target, not a guaranteed billing cap |

Local mock requests: 21. Tests exercised valid structured parsing, unknowns, malformed output rejection, source-quote rejection, auth/model/rate/quota errors, timeout, probe concurrency refusal, credential-echo protection and token usage. Mock output is canned and cannot establish live model quality. An unsupported inferred numeric target was retained as a pending, low-confidence draft (QA2R-005).

## 9. Milestone 1-12 results

| Milestone | Independently observed result |
|---|---|
| M1 Foundation | Startup, creation, selection, identity PATCH, stale-write guard and restart persistence pass; live AI blocked. |
| M2 Requirements | Eight user-stated qualitative requirements approved as intent; edit/reject/review persist. No auto-approval. Mock unsupported-number finding remains. |
| M3 Research | Actual TI/Microchip retrieval and source classification; source identity review passes with valid prerequisites. Search and AI claim extraction blocked. |
| M4 Comparison | Two conceptual alternatives, coverage disclosure, evaluation and explicit selection. UNKNOWN is not treated as a proven mandatory FAIL. |
| M5 Functional | Seven current blocks, interfaces and allocations reviewed. Same-architecture re-selection orphaned earlier work (HIGH). |
| M6 Power | Unknown-valued device model stays unknown. Separate synthetic average/peak/runtime oracles match. Power page fits all tested sizes. |
| M7 Recommendations | Exact-variant manual imports, current-document grounded parameters, fake-variant rejection and candidate baseline exercised. Live AI recommendations blocked. |
| M8 Selection | Two actual manufacturer parts selected by explicit engineer decisions; stale selections/allocations require re-review. Controlled exceptions and validation gates exercised. |
| M9 Verification | Eight plans and eight NOT_VERIFIED outcomes. Report reviewed with exceptions; no physical PASS asserted. Synthetic Rust tests cover outcome branches. |
| M10 Completeness | Required functions, findings, resolution plan and explicit review exercised. Conservative NOT_VERIFIED findings retained. Protection coverage is an observation. |
| M11 Traceability | Matrix, forward/backward paths, change-impact preview, relationship integrity, review/history and exports exercised. |
| M12 Diagrams/package | Five diagram types, actual endpoint integrity, review gates, layout revisions, exports and frozen package pass. PDF selection content and current-view navigation fail. |

Approvals in these fixtures record explicit software-test review decisions. They never establish physical implementation or release readiness. A later presentation-only revision was tested after package generation; frozen package bytes remained unchanged.

## 10. Frontend visual assessment

React Router/navigation discovery found 15 route paths plus the completeness query view (16 entries); major tabs were discovered from the actual pages. Three datasets were audited: incomplete real-source project, synthetic approved fixture, and completed-with-exceptions main project. All 48 route loads and 171 tab interactions completed without uncaught page errors. Twenty-nine special cases cover mock AI errors/usage, escaping, empty states, controlled backend failures and editable identity.

The focused 390px requirement dialog fits (331.5 x 717.4 px), supports Escape and submitted no changes. Native graph/source lists and inspectors remain available. The focused diagram check exposes a stale one-node snapshot despite a newer reviewed 17-node overview. Generic route-loading PASS must not be read as a PASS for every feature on that page.

## 11. Responsive testing

| Viewport | Executions across 3 datasets | PASS | FAIL |
|---|---|
| 1440 x 900 | 48 | 48 | 0 |
| 1280 x 800 | 48 | 48 | 0 |
| 768 x 1024 | 48 | 48 | 0 |
| 390 x 844 | 48 | 46 | 2 |

Both failures are the same Manufacturer References defect with populated real-source records: document width 660px at viewport 390px. The synthetic fixture does not reproduce it. Power Architecture has no document overflow in all 12 executions. Sidebars, internal table scrolling, tab navigation and selected dialogs were checked; this is not a complete accessibility certification or all-browser audit.

## 12. Backend API testing

793 scripted requests were recorded, including separate security checks. Browser traffic and in-process unit-test HTTP calls are not added to this figure. Source route declarations and actual runtime logs are separately inventoried; exhaustive endpoint coverage is not claimed.

Actual rejection checks include optimistic revisions, protected fields, missing prerequisites, acknowledgement, stale selections, append-only exceptions and cross-project lookup. Contract mistakes in the newly copied QA harness were corrected only in QA2 output files; original tests/application code were not changed. Raw logs retain rejected and failed attempts.

## 13. Database persistence

PASS after stopping and restarting against the same disposable database using the independently rebuilt backend. All 146 table counts and canonical row hashes match; 97 tables are populated. SQLite integrity_check is ok; foreign_key_check reports no violations. Identity remains the same project ID at revision 2. Session credentials are cleared, as designed. Frozen baselines, diagram revisions and package records were included in the comparison.

Empty tables were not silently credited as populated artifact persistence. The database is excluded from the handoff. Production data and original approved baselines remain unchanged.

## 14. Engineering correctness

Independent controlled arithmetic was performed in a separate project explicitly named SYNTHETIC. These values are not BLE device requirements, measured current or real battery predictions.

| Check | Independent formula/result | Backend result |
|---|---|
| ENG-AVG | 0.370366666667 W | 0.370366666667 W - PASS |
| ENG-PEAK | 1.1037 W | 1.1037 W - PASS |
| ENG-RUNTIME | 15.9841598416 h | 15.9841598416 h - PASS |

Vectors: rail 3.3V; typical 100mA; peak 300mA; efficiency 90%; source 3.7V; quiescent 1mA. Psource = Vrail x Iload / efficiency + Vsource x Iq. Synthetic usable energy = 3.7V x 2Ah x 0.8; runtime = usable energy / average power. Relative tolerance 1e-9. The main BLE project retains unknown capacity/current/runtime.

Whole-device voltage/current/interface compatibility is NOT_VERIFIED because board constraints and implementations are incomplete. Manufacturer current limits are conditional, not a verified load budget. Traceability checks establish relationships, not electrical correctness. No physical test occurred.

## 15. Manufacturer evidence

Five independent identity/specification checks used primary manufacturer documents. [TI TPS62740/TPS62742 datasheet](https://www.ti.com/lit/ds/symlink/tps62740.pdf): exact TPS62740DSSR ordering/package entry, recommended 2.2-5.5V supply table, and the 300mA/400mA part distinction. Conditions apply; stock and whole-board suitability were not assessed.

[Microchip MCP73831/2 datasheet](https://ww1.microchip.com/downloads/en/DeviceDoc/MCP73831-Family-Data-Sheet-DS20001984H.pdf): exact MCP73831T-2ACI/OT code, 4.20V ordering option and SOT-23 package were checked. Manufacturer table locators and fresh document chunks/hashes are in engineering/. A source-identity approval is not approval of every engineering claim. The web tool could not render the TI ordering page image from cache; primary PDF text and the independently fetched application document supplied the check.

No availability, exact charging-current setting, antenna gain, battery capacity or required runtime was invented for the main project. Live AI evidence extraction remains BLOCKED.

## 16. Security

Non-destructive checks passed for required client header, loopback Host/Origin restrictions, unsafe source/provider URLs, unknown protected fields, project isolation, cross-project diagram rejection, error sanitization and literal script-like text. Browser storage scans in all route datasets found no credential-pattern hits. The literal escaping probe produced zero injected image elements and no execution flag.

No real provider secret was supplied or discovered. Local tests used a public dummy sentinel; write-only responses, cleared browser fields and sanitized upstream errors were verified. Exported package payload was checked for that sentinel and credential material. This is limited assurance from local/mocked tests, not a production penetration test or multi-user authorization certification.

## 17. QA1 defect regression

| Original finding | Current execution evidence | Result and limit |
|---|---|
| BUG-001 Identity editing | PATCH preserves ID/intent, rejects stale and protected-field writes; revision persists across restart. | PASS. Protected field rejection is 422, not the inherited harness assumption of 400. |
| BUG-002 Quota handling | Mock quota/credit errors differ from transient rate limit in API and UI; upstream text sanitized. | PASS with local mocks; live alternative provider BLOCKED. |
| BUG-003 Power overflow | Four requested viewports in three datasets. | PASS, 12 power-page executions. Separate research overflow remains. |
| BUG-004 Footer | Neutral product/service label observed in route and special screenshots. | PASS; no obsolete Milestone 5 label. |
| BUG-005 Usage telemetry | Tokens 123/45/168 from canned response; null when absent/failed; configured model, no secret echo. | PASS with local mocks/UI; no live billing or pricing claim. |

These are fresh scoped regression results. Historical QA1 rows were preserved rather than rewritten as closed.

## 18. Confirmed findings and observations

| ID | Severity | Confirmed finding |
|---|---|
| QA2R-001 | HIGH | Re-confirming the same architecture after research staleness makes prior blocks inaccessible through current-project workspaces. |
| QA2R-002 | HIGH | Rejected identity-unconfirmed negative-test MPN appears under SELECTED COMPONENT SUMMARY. |
| QA2R-003 | MEDIUM | Retrieved manufacturer sources trigger document-level overflow at 390 px. |
| QA2R-004 | MEDIUM | Open current revision selects an older stale system overview when another current reviewed snapshot exists. |
| QA2R-005 | LOW | Mock extraction can save an invented mandatory numeric requirement without an explicit unsupported-value/conflict marker. |

All five are OPEN and unmodified. They reproduce earlier QA2 references listed in the defect register; zero additional previously undocumented defects were confirmed.

The earlier QA2 claim that conservative missing-hardware classification is a third HIGH defect is not adopted here. Current findings explicitly explain that absence in the model does not prove absence on hardware, retain NOT_VERIFIED and require investigation. This is consistent with the task brief. Battery-protection investigation coverage, duplicate drafts and finer interface provenance remain review observations, not newly confirmed defects. See engineering/review_observations.json.

## 19. Screenshot evidence

447 actual new PNG captures, with hashes in screenshots/index.json. The index distinguishes main, fixture, final, special and diagnostic captures. Repeated states do not create additional unique route/viewport combinations. Complete images are retained; report previews may show a labeled viewport crop for readability. Earlier failed status matchers and harness diagnostics are not silently counted as successful feature tests.

## 20. Test coverage and automation

| Category | Fresh result |
|---|---|
| Rust unit/integration | 186 PASS; 5 ignored opt-in server fixtures |
| Frontend unit/component | 92 PASS; 12 opt-in tests skipped |
| Explicit M12 React/Rust integration | 1 PASS, existing synthetic fixture |
| TypeScript / lint / build | PASS / PASS / PASS |
| fmt / check / clippy | PASS / PASS / PASS (-D warnings on clippy) |
| Managed QA cases | 173 PASS; 3 FAIL; 11 BLOCKED; 6 N/A; 1 NOT_RUN |
| Route loads / tabs | 48 PASS / 171 PASS |
| Responsive executions | 190 PASS / 2 FAIL; one repeated layout defect |
| Special UI | 29 PASS |
| Focused UI | 1 PASS / 1 FAIL |
| Controlled arithmetic | 3 PASS, separate synthetic project |
| Manufacturer claim checks | 5 PASS, identity/specification scope only |
| Live alternative AI | BLOCKED; 0 requests |
| Physical hardware | NOT_RUN |

Commands, exit codes, durations and logs are in test_cases/automated_*.json. Actual source-derived route inventory is in api/. Six managed cases were marked N/A after reviewing unsupported payloads or policy assumptions. Other incorrect field/status assertions were independently retested and adjudicated with reasons. Raw managed outcomes and adjudication_notes.json are preserved separately from reviewed results. No pass rate hides blocked work.

## 21. Blocked and not-run tests

| ID | Scope | Reason |
|---|---|
| M3-001 | Automated manufacturer search | BLOCKED: {"status": 400, "body": {"error": {"code": "INVALID_REQUEST", "message": "Configure Brave Search using PCB_SEARCH_API_KEY, or import source URLs"}}, "search_provider": "MANUAL_URLS"} |
| M3-005 | Grounded evidence extraction from retrieved documents | BLOCKED: 0 evidence records; extraction requires an AI provider (live AI BLOCKED: no non-OpenAI credential) |
| M8-011 | AI selection review (advisory) | BLOCKED: No AI provider configured (live alternative provider BLOCKED). {'error': {'code': 'INVALID_JSON', 'message': 'Invalid JSON body or unsupported fields'}} |
| M9-009 | AI verification advisory | BLOCKED: No AI provider (live alternative BLOCKED). {'error': {'code': 'INVALID_JSON', 'message': 'Invalid JSON body or unsupported fields'}} |
| M9-010 | PASS / FAIL / WARNING outcome paths on real project | BLOCKED: QA2 project deliberately has no numeric requirements; all outcomes NOT_VERIFIED. PASS/FAIL/WARNING paths covered only by Rust verification tests (synthetic) and fixture UI. |
| M10-012 | AI completeness advisory | BLOCKED: No AI provider. {'error': {'code': 'INVALID_REQUEST', 'message': 'Configure a structured AI provider'}} |
| LIVE-1 | Live alternative-provider connection | BLOCKED: No alternative credential or local Ollama; paid usage not authorized. No OpenAI substitute. |
| LIVE-2 | Live non-OpenAI structured requirement extraction | BLOCKED: No alternative credential or local Ollama; paid usage not authorized. No OpenAI substitute. |
| LIVE-3 | Live alternative-provider quota/rate/timeout behavior | BLOCKED: No alternative credential or local Ollama; paid usage not authorized. No OpenAI substitute. |
| LIVE-4 | Live model engineering validity | BLOCKED: No alternative credential or local Ollama; paid usage not authorized. No OpenAI substitute. |
| PHY-001 | Physical hardware validation | NOT_RUN: No physical testing was performed. |
| LIVE-M7 | Live AI component recommendations | BLOCKED: No supported credential; manual import and local mocks are separate. |

Some optional functional dialog probes found no matching dialog control and are separately NOT_RUN in browser records; inline forms are not falsely classified as dialogs. Safari, Firefox, native Tauri, physical hardware and large-dataset stress benchmarks were not run.

## 22. Open risks

Two HIGH findings affect engineering workflow continuity and report content. Phone research controls and current-diagram selection also need correction. The retained inferred numeric draft requires human scrutiny. Live model quality/authentication/usage, external search and AI evidence workflows remain untested because credentials/configuration are unavailable. Accepted exceptions do not establish a complete board.

## 23. Release readiness

**BLOCKED / NOT RELEASE-READY.** Passing regression tests and successful package generation do not override the confirmed HIGH defects or live-AI blocker. The software can continue to be evaluated with explicit engineering supervision. No manufacturing, physical verification or complete electronics design approval is asserted.

## 24. Recommendations

Prioritize restoring reviewable work across same-architecture re-selection and filtering selected-component package summaries. Correct populated-source phone layout and current-snapshot selection. Improve unsupported inferred-value review. Separately authorize a supported non-OpenAI live test when a secure credential/local model is available. Review protection dependencies and provenance without turning missing evidence into confirmed hardware absence.

This assessment did not implement any recommendation, update dependencies, commit or push changes.

## 25. Appendices and handoff

- README.md: evidence organization and reproduction limits.
- environment/: baseline/final hashes, protected database inventory and restart persistence.
- test_cases/: raw and reviewed outcomes, adjudication, automation, route/tab/viewport records.
- api/: actual scripted requests, route declarations and local provider traces.
- engineering/: workspaces, arithmetic, manufacturer locators, observations and exported artifacts.
- defects/QA2_Defect_Register.csv: five confirmed findings and reproduction details.
- screenshots/index.json: actual file hashes and capture scope.
- manifest.json: handoff payload SHA-256 list.
- environment/handoff_validation.json: ZIP CRC, manifest validation and exclusions.

Temporary test servers are stopped before completion. No database or real credential is included in the handoff. The prior QA2 handoff ZIP and all historical reports/screenshots remain untouched.
