# QA3 Source Evidence Inventory

Repository commit under test: `d6f0cfe21555c6862f7de6ba98d153ce2de328f2` ("Update the QA2 bus - part 02", 2026-11-08), branch `main`.
All sources below were **read only**. Hash = first 16 hex chars of SHA-256 at the start of QA3 (full hashes in `environment/pre_test_integrity.json`).

| # | Source | Path | Date | SHA-256 (16) | Availability | Purpose in QA3 |
|---|---|---|---|---|---|---|
| 1 | Original Claude QA2 report (MD) | `QA2/reports/PCB_Architect_AI_QA2_Report.md` | 2026-11-01 | 5ca4969bd3abcc55 | Available | Original failure conditions for DEF-001…014 |
| 2 | Original Claude QA2 report (PDF) | `QA2/reports/PCB_Architect_AI_QA2_Report.pdf` | 2026-11-01 | ec9cb7315c53a012 | Available | Same, rendered |
| 3 | Original QA2 defect register | `QA2/defects/QA2_Defect_Register.csv` / `.json` | 2026-11-01 | 97587ab0e1c83d5e / d2bbcc83dd44bcf6 | Available | Authoritative list of the 14 defects, severities, repro steps, expected results |
| 4 | Original QA2 test cases | `QA2/test_cases/*.json` (9 files) | 2026-11-01 | see integrity JSON | Available | Original test design |
| 5 | Original QA2 screenshots | `QA2/screenshots/` | — | — | **Not present as a directory** in the working tree (QA2 manifest references them; images are inside `QA2/PCB_Architect_AI_QA2_Handoff.zip`, untracked) | Not used directly; not extracted (to avoid writes outside QA3) |
| 6 | Original QA2 engineering evidence | `QA2/engineering/*` | 2026-11-01 | see integrity JSON | Available | Context for DEF-001/003/004/009/010 |
| 7 | Independent QA2 rerun (report, register, 448 screenshots) | `QA2/runs/2026-11-08/` | 2026-11-08 | report a2b05f24fbb4cd29; register abe15b9ed861900d | Available | Rerun confirmed 5 of the 14 (QA2R-001…005 ↔ DEF-001/003/008/007/012) |
| 8 | QA2 rerun review observations | `QA2/runs/2026-11-08/engineering/review_observations.json` | 2026-11-08 | e45771487ce96890 | Available | Unconfirmed observations (context only) |
| 9 | QA2 remediation README (Codex claims) | `docs/qa2-remediation/README.md` | 2026-11-08 | 406d985ae5ad929b | Available | **Implementation claims to be verified** (not treated as proof) |
| 10 | Codex remediation regression results | `docs/qa2-remediation/validation.json` + `logs/*.log` | 2026-11-08 | 05c41104002412e2 | Available | Reported baseline: 197 Rust / 94 frontend / integration PASS |
| 11 | Codex browser results | `docs/qa2-remediation/browser-results.json`, `diagram-browser-results.json`, `screenshots/*.png` (5) | 2026-11-08 | 19f0cdef7a0ab80e / 7fb586248001c58c | Available | Reported responsive + current-diagram regression |
| 12 | Remediation source diff | `git show d6f0cfe -- crates frontend/src` | 2026-11-08 | commit hash | Available | Located the exact changed code paths (comparison/service.rs, comparison/store.rs, functional/service.rs, power/service.rs, completeness/engine.rs, requirements.rs, requirement_store.rs, components/research.rs, diagrams/export.rs, store.rs, SystemDiagramWorkbench.tsx, CompletenessWorkbench.tsx, ComparisonWorkbench.tsx, styles.css, migration 0014) |
| 13 | QA1 evidence | `QA/` (+ root `PCB_Architect_AI_QA_Handoff.zip`) | 2026-10-25 | see integrity JSON | Available | Preserved only; not re-tested |
| 14 | Frontend refinement defect remediation | `docs/frontend-refinement/qa_defect_remediation.md` | 2026-11-01 | f6cd5f791c1b731f | Available | Context |
| 15 | Engineering design docs | `docs/milestone-2.md` … `docs/milestone-12.md`, `docs/architecture.md`, `docs/api.md`, `README.md` | 2026-10-18 … 10-24 | see integrity JSON | Available | Workflow and API contracts |
| 16 | Production database | `data/pcb-architect.db` | 2026-10-18 | af9162dbb588dcc1 | Available (read-only; copied once for migration test) | At migration 0004, 0 projects — never written by QA3 |

## Notes

* The remediation README is dated 2026-11-08 and maps DEF-001…014 to remediation statements; QA3 treats every statement as a claim.
* The remediation baseline "197 Rust tests" was recorded **before** the final legacy-analysis reuse refinement (`validation.json` → `rust_requirements_final`), which explains QA3's measured 198.
* QA2's original screenshots directory is absent from the working tree; this limitation does not affect QA3, which captured its own screenshots.
