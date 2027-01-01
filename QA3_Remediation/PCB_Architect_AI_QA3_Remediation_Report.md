# PCB Architect AI - QA3 Remediation Report

Prepared: 2026-11-08T12:35:32.050721+00:00

## 1. Executive summary

All 12 QA3 defects and all five partially-fixed QA2 items are VERIFIED_FIXED for the reported acceptance criteria. No reported item remains open. The result is a handoff for independent QA4 verification, not a claim of physical PCB or production readiness.

## 2. Baseline and repository safety

Baseline: main at d6f0cfe21555c6862f7de6ba98d153ce2de328f2. QA3 baseline: 198 Rust tests passed/5 ignored; 94 frontend tests passed/12 skipped; 158/160 responsive checks passed. Work is on fix/qa3-final-remediation, with no commit or push. Existing untracked QA2 ZIPs and QA3 evidence were preserved. The production database was opened read-only for copying and never migrated in place.

## 3. Root causes and corrections

| Defect | Root cause and corrected behavior | Evidence |
|---|---|---|
| QA3-DEF-001 | Global M3 source/evidence hashes treated discovery as design input. Scope hashes and projections to explicit editable/frozen engineering references; unrelated import and approval preserve downstream state; relevant changes invalidate. | QA3R-DEPENDENCY-UNRELATED; QA3R-DEPENDENCY-RESTART; scoped_dependency_results.json (6 cases) |
| QA3-DEF-002 | Review lookup matched the displayed issue ID only. Bind acceptance to technical inputs, issue cause, severity and affected records; archive prior decisions and require recalculation. | QA3-DEF010-05/06/07/08/10; Rust power regressions |
| QA3-DEF-003 | USER_STATED origin and an exact but unrelated excerpt were trusted. Validate supported value/unit conversion and property/mode in the cited clause; dimension axes cannot reuse a single source value. | QA3-DEF012-07/09; requirement_quantities tests; invented_numeric_inference_is_rejected_without_persistence |
| QA3-DEF-004 | Numeric guard excluded TEXT/LIST quantities. Reject unsupported inferred unit-bearing quantities in targets and text while preserving identifiers/protocol names. | QA3-DEF012-08; text_quantities_cannot_bypass_provenance_but_identifiers_remain_valid |
| QA3-DEF-005 | Whole-analysis reuse required every record to remain untouched. Preserve reviewed, rejected, edited and answered records; key individual extracted records and reuse unchanged work across changed inputs/configurations. | QA3-DEF013-04/05/06/07/08; analysis_cache_prevents_provider_calls_after_review_and_concurrent_retries |
| QA3-DEF-006 | Functional decisions were selection-scoped and omitted from carry-forward. Carry only matching issue/semantic-input contexts for unchanged architecture revisions; expose legacy and changed-context decisions as read-only history requiring review. | QA3-DEF001-07; changed_functional_issue_conditions_do_not_reuse_decisions; functional UI history test; history_browser_results.json |
| QA3-DEF-007 | Historical identities lacked explicit selection context in JSON. Add authoritative selected-component baseline and identity status/context; version exports as engineering-architecture-v2 and engineering-package-v2. | QA3-DEF003-01/02/03/04; export_validation.json; identity_states_preserve_authoritative_selection_and_history_distinctions |
| QA3-DEF-008 | Only React computed unallocated-block coverage. Compute required/implemented/unallocated blocks, unverified implementation and missing evidence in Rust; propagate API metrics to UI, graph, JSON and PDF. | QA3-DEF004-01/02/03; backend_metrics_distinguish_unallocated_blocks_from_physical_missing_and_integrated_implementation; export_validation.json |
| QA3-DEF-009 | Substring matching treated non-rechargeable lithium as rechargeable. Prefer explicit chemistry, handle negation, separate primary-cell safety, and enumerate overcharge/overdischarge/overcurrent/short circuit for rechargeable lithium. | QA3-DEF009-10..17; battery_protection_is_chemistry_aware_and_enumerates_lithium_modes |
| QA3-DEF-010 | Candidate action rows could not wrap at intermediate widths. Constrain grid/card min-widths and wrap all actions inside their card. | 160 loaded responsive checks; populated final/stale Component Recommendations at all 5 widths |
| QA3-DEF-011 | Mixed raw epoch and ad hoc date formatting. Share explicit UTC parsing/formatting for seconds, milliseconds, legacy epoch strings and offset ISO dates; handle missing/invalid values without changing storage. | timestamps.test.ts; loaded browser raw-epoch checks (160 cases) |
| QA3-DEF-012 | Dedup occurred only after the provider request; logs always claimed new drafts. Check policy/input/public-model-configuration cache before requests; serialize concurrent repeats; distinguish created analyses from reused results. | QA3-DEF013-09; analysis_cache_prevents_provider_calls_after_review_and_concurrent_retries; pre_call_reuse_live.json |

## 4. Closure of five QA2 items

| Original item | Closure |
|---|---|
| QA2-DEF-004 (HIGH) | VERIFIED_FIXED through QA3-DEF-008; original acceptance was re-tested, including backend/API/export behavior rather than UI-only labels. |
| QA2-DEF-009 (MEDIUM) | VERIFIED_FIXED through QA3-DEF-009; original acceptance was re-tested, including backend/API/export behavior rather than UI-only labels. |
| QA2-DEF-010 (LOW) | VERIFIED_FIXED through QA3-DEF-002; original acceptance was re-tested, including backend/API/export behavior rather than UI-only labels. |
| QA2-DEF-012 (LOW) | VERIFIED_FIXED through QA3-DEF-003; original acceptance was re-tested, including backend/API/export behavior rather than UI-only labels. |
| QA2-DEF-013 (LOW) | VERIFIED_FIXED through QA3-DEF-005; original acceptance was re-tested, including backend/API/export behavior rather than UI-only labels. |

## 5. Modified files

44 application/configuration/test files were changed or added. The full change is included as application.patch; modified-files.json provides the inventory.

- `Cargo.lock`
- `crates/domain/Cargo.toml`
- `crates/domain/src/completeness.rs`
- `crates/domain/src/completeness/engine.rs`
- `crates/domain/src/functional.rs`
- `crates/domain/src/lib.rs`
- `crates/domain/src/requirements.rs`
- `crates/domain/tests/completeness.rs`
- `crates/server/src/comparison/service.rs`
- `crates/server/src/completeness/service.rs`
- `crates/server/src/diagrams/export.rs`
- `crates/server/src/functional/service.rs`
- `crates/server/src/functional/store.rs`
- `crates/server/src/lib.rs`
- `crates/server/src/power/service.rs`
- `crates/server/src/requirement_store.rs`
- `crates/server/src/requirements/mod.rs`
- `crates/server/src/research/mod.rs`
- `crates/server/src/traceability/projection.rs`
- `crates/server/src/verification/store.rs`
- `crates/server/tests/functional.rs`
- `crates/server/tests/requirements.rs`
- `frontend/src/components/comparison/ComparisonWorkbench.tsx`
- `frontend/src/components/completeness/CompletenessWorkbench.tsx`
- `frontend/src/components/components/ComponentWorkbench.tsx`
- `frontend/src/components/diagrams/SystemDiagramWorkbench.tsx`
- `frontend/src/components/functional/FunctionalWorkbench.tsx`
- `frontend/src/components/power/PowerWorkbench.tsx`
- `frontend/src/components/requirements/RequirementDetails.tsx`
- `frontend/src/components/requirements/RequirementWorkbench.tsx`
- `frontend/src/components/research/ResearchWorkbench.tsx`
- `frontend/src/components/selection/SelectionWorkbench.tsx`
- `frontend/src/components/traceability/TraceabilityWorkbench.tsx`
- `frontend/src/components/verification/VerificationWorkbench.tsx`
- `frontend/src/styles.css`
- `frontend/src/test/comparison.test.tsx`
- `frontend/src/test/functional.test.tsx`
- `frontend/src/types/completeness.ts`
- `frontend/src/types/functional.ts`
- `crates/domain/src/requirement_quantities.rs`
- `crates/server/src/research/scope.rs`
- `crates/server/migrations/0015_qa3_review_context.sql`
- `frontend/src/utils/timestamps.ts`
- `frontend/src/test/timestamps.test.ts`

## 6. Database migrations

0015_qa3_review_context.sql is a forward-only migration. It adds review context fingerprints/history, per-record extraction identities and calculation technical keys. Old baseline snapshots remain immutable. Unproven legacy acceptances cannot waive current issues; their rationale remains visible in functional issue history. Both populated upgrade checks preserved every original-column row and passed SQLite/FK integrity.

## 7. Automated regression results

| Gate | Result |
|---|---|
| Rust formatting, locked workspace check, all-target/all-feature Clippy with warnings denied | PASS; exit codes 0 |
| Rust workspace tests | 206 passed, 0 failed, 5 ignored; exit 0 |
| TypeScript, ESLint, production frontend build | PASS; exit codes 0 |
| Vitest | 97 passed, 0 failed, 12 skipped; exit 0 |
| Loaded responsive matrix | 160 passed, 0 failed |
| Current diagram and legacy-history browser checks | 7 passed, 0 failed |
| Live loopback API/security checks | 33 passed, 0 failed |
| Export checks | 13 passed, 0 failed |

Eight Rust tests and three frontend tests were added relative to the QA3 baseline. Numeric table tests also cover multiple value/unit/property/mode/identifier cases within single test functions. Ignored and skipped fixtures are not counted as passed.

## 8. M1-M12 workflow

The disposable QA3 Remediation - BLE Environmental Monitor project completed project creation, reviewed requirements, manufacturer evidence, architecture comparison, functional allocation, power planning, component research, human selection, verification, completeness, traceability, five approved diagrams, final baseline and package export. Fifteen workflow assertions passed. Engineering values and documents are explicitly synthetic mocks, not manufacturer qualifications.

## 9. Engineering correctness

UNKNOWN remains distinct from PASS; human approval is not electrical verification. Unallocated required blocks, missing evidence and confirmed physical gaps remain distinct. Rechargeable lithium protection enumerates four modes, while primary-cell safety has separate rules. A charger is not evidence of protection. Accepted risk is a scoped decision, never issue resolution. No engineering baseline was automatically approved by application remediation code. Test harness approvals are explicit synthetic engineer actions.

## 10. Dependency and persistence validation

Unrelated import and approval separately preserve M9-M12 fingerprints. Relevant evidence, selected datasheet, selected component, approved requirement and architecture changes invalidate downstream state. These six supplemental probes use isolated finalized-project copies; mutation probes directly change persisted engineering data to isolate fingerprints, while endpoint guards are covered separately. A backend restart preserves current unrelated-research results.

## 11. Frontend and responsive validation

All 16 routes were checked in finalized and stale states at 390x844, 768x1024, 1280x800, 1440x900 and 1920x1080. Each check waited for workspace data; both component states had two rendered candidate cards at all widths. No document overflow, escaped card actions, raw epoch display, console errors or unexpected HTTP 5xx were observed. The current finalized system overview rendered 15 nodes; stale-only state offered no current snapshot. Legacy history remained readable at all five widths.

## 12. Export validation

PDF, selected-component CSV, allocation CSV, architecture JSON, traceability CSV, SVG, PNG and ZIP manifest passed consistency checks. The PDF contains only the selected parts in its selected summary. JSON retains rejected identities with explicit status and authoritative selected-baseline context. The final package exposes the same completeness metrics as the backend. Manifest hashes and ZIP CRC are correct.

## 13. Security validation

Live local HTTP checks and Rust regressions retain project isolation, origin/host/input/SSRF protections, write-only credentials and sanitized provider errors. Bundle/runtime-log/export scans found no credential-like API keys. Repeated identical analysis made zero provider calls and logged reuse; a new analysis logged creation. All provider traffic was loopback mock traffic; no paid external AI request was made.

## 14. Verification environment and initial corrections

The external-drive working directory intermittently became unavailable to long-running processes (uv_cwd, missing Vitest worker paths). Final automated gates ran from a local temporary copy of 305 source/configuration files, verified byte-identical to the workspace. Those final runs supersede interrupted attempts.

Visual inspection also caught an initial browser harness that measured loading screens. All 160 checks were rerun after data settled, with candidate-count assertions. An extra diagram probe was corrected to wait for workspace controls. Initial lint/test/harness observations are retained under logs/attempts; failures were not concealed.

## 15. Remaining defects and blocked tests

No reported QA3/partially-fixed QA2 defect remains unresolved, and no new critical/high defect was found. One independent QA3 harness case remains BLOCKED: QA3-DEF011-07, whose mock adapter does not implement functional decomposition. It is not counted as passed; repository functional AI numerical-parameter guards passed. Five Rust opt-in fixtures and twelve frontend integration fixtures remain ignored/skipped as listed in the raw results. Physical hardware, Tauri shell packaging and paid/live AI were not tested.

## 16. Migration and schema risks

Regenerate engineering packages after reviewing affected current baselines; historical archives are not rewritten. Export v2 fields are additive, but consumers must use the authoritative selection context and version markers. Unknown relationships remain conservatively scoped. Ambiguous/unrecognized numerical units require engineer clarification. Changes in analysis policy/configuration intentionally bypass the pre-call cache while preserving record decisions.

## 17. Recommended independent QA4 scope

- Repeat all 17 defect acceptance cases against this patch and actual populated upgrade data.
- Exercise adversarial quantities with same-unit but different properties/modes, spans, ranges and unfamiliar units.
- Test legacy review history, changed conditions and mixed v1/v2 export consumers.
- Repeat loaded responsive/tab/dialog checks with long names and larger candidate sets.
- Run desktop-shell, long-idle and any live-provider campaign only under separately authorized conditions.

## 18. Handoff inventory

The resolution register contains all 17 items. regression/ contains exact gate counts/exit codes, browser, engineering, migration, integrity, scope and security results. engineering/ contains validation notes and the generated package. screenshots/ contains real Chromium captures. logs/ includes final runs and superseded attempts. manifest.json records evidence hashes. The QA4 ZIP excludes credentials, production databases, node_modules and build output.
