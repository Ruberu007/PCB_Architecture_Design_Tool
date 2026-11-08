# QA2 remediation — 2026-11-08

This change addresses the 14 original QA2 register entries, including all five confirmed findings from the independent rerun. Original QA2 reports, registers, screenshots, packages and audit data are retained as historical evidence. Tests use mocks, synthetic fixtures and a disposable copy of the rerun database; the production project database is not migrated or edited during testing.

| Original finding | Independent rerun | Remediation |
| --- | --- | --- |
| DEF-001 | QA2R-001 | Reconfirming the immediately previous architecture at the same revision carries editable functional blocks, allocations, dependencies and interfaces forward with stable IDs. Prior revisions are archived; approved records require review again. After functional reapproval, the associated editable power plan is rebound without rebuilding its records. Frozen baselines and calculations remain immutable and stale. Different architectures/revisions do not inherit the graph. |
| DEF-002 | — | Comparison fingerprints include research sources/evidence reachable through candidate capabilities, risks, ratings and explicitly linked reference architectures. Unrelated discovery no longer invalidates the selection; changes to linked evidence still do. |
| DEF-003 | QA2R-002 | PDF selected-component summaries and selected-component/allocation CSVs include only active selected records and their referenced identities. The complete historical graph remains in architecture.json. |
| DEF-004 | — | Clarified the model-versus-hardware distinction: the completeness dashboard separately counts unallocated required blocks and explains why zero confirmed missing findings does not establish completeness. Lack of a model allocation remains NOT VERIFIED until evidence supports a missing-hardware determination. It is not automatically labeled physically missing. |
| DEF-005 | — | Missing mandatory capability mappings appear explicitly in unresolved comparison results. Each missing requirement needs its own acknowledgment in the selection form and backend; the generic checkbox is insufficient. Evidence eligibility remains conservative rather than inventing a proven electrical failure. |
| DEF-006 | — | Component import reserves research capacity and checks active project research before writing component/candidate/plan records. A launch mutex prevents concurrent import/start requests racing that preflight. |
| DEF-007 | QA2R-004 | The current-diagram button selects a matching source fingerprint and non-stale lifecycle, sorted by creation time and revision, independently of backend array order. |
| DEF-008 | QA2R-003 | Research workspace shrink constraints, wrapping source buttons/tabs and bounded filter controls fix populated phone overflow. |
| DEF-009 | — | Approved rechargeable-battery requirements or lithium rechargeable battery records derive a conditional protection investigation. Pack-level, integrated and external protection remain alternatives requiring evidence; no external IC is assumed missing. |
| DEF-010 | — | Every critical power issue needs a specific resolution/risk/not-applicable decision before baseline approval. Invalid topology remains unwaivable. Recalculation and validation are required after review. |
| DEF-011 | — | Interface values without parameter evidence generate an explicit UNVERIFIED_INTERFACE_PARAMETER issue even after engineer approval. Human review does not establish electrical verification. |
| DEF-012 | QA2R-005 | AI-inferred numeric targets, ranges, dimensions and bounds are rejected atomically. The prompt directs these to assumption/clarification questions for explicit engineer input. Supported user-stated numbers and manual engineer constraints remain allowed. |
| DEF-013 | — | Repeated analysis of the same input/provider/model reuses existing untouched pending drafts and open issues. Reviewed/edited/deleted records retain their history and allow a new analysis. A new indexed table records input fingerprints. Existing historical duplicates are preserved. |
| DEF-014 | — | The single SQLite pool connection has no idle timeout or maximum lifetime and a minimum of one connection, preserving in-memory fixture data during idle sessions. |

## Regression evidence

New regression cases exercise architecture reconfirmation and power-plan retention, unrelated/linked source changes, per-requirement gap acknowledgment, busy-import atomicity, unsupported interface values, critical-power approval decisions, invented numeric extraction, repeated analysis, battery-protection investigation, selected PDF/CSV filtering and shuffled diagram ordering.

Populated Chromium layout checks passed at 390, 768, 1440 and 1920 pixels with no document overflow or browser errors. See [browser-results.json](browser-results.json) and the [390px screenshot](screenshots/research-390.png).

Validation passed: 197 full-workspace Rust tests (5 opt-in fixtures ignored), followed by all 15 requirement tests on the final deduplication refinement; 94 frontend tests (12 opt-in tests skipped); and the separate real React/Rust diagram-to-package integration test. Clippy with warnings denied, ESLint, TypeScript, production build, Rust formatting and diff checks passed. See [validation.json](validation.json) and [logs/](logs/). The Chromium current-diagram regression also passed with a deliberately stale last entry and 7 live fixture nodes; see [diagram-browser-results.json](diagram-browser-results.json). Live paid-provider calls are outside this remediation run; provider boundaries are tested with local mocks.

## Using the fixes

Restart the Rust backend and frontend. Migration 0014 adds the requirement-analysis fingerprint table automatically. The revised comparison fingerprint can make old approvals stale; reevaluate and explicitly review the affected baseline chain. For unchanged architecture reconfirmation, review the carried functional records, approve the functional baseline, then recalculate/validate and review the retained power plan.

Previously generated PDFs/ZIPs remain immutable historical artifacts. Regenerate the final engineering package after reviewing the current baselines to receive the corrected selected-component summary. The fixes do not automatically approve engineering decisions or repair previously orphaned branches from earlier selections.
