# QA2 independent rerun - 8 November 2026

This handoff is a testing-only assessment of commit 529d70cf414c05296c1b22223503ff03c2fc7b63. It preserves the existing QA1, refinement and prior QA2 artifacts.

Start with `reports/PCB_Architect_AI_QA2_Report.md` or its PDF. `test_cases/summary_metrics.json` gives measured results. `defects/QA2_Defect_Register.csv` contains five confirmed, unmodified findings. `engineering/review_observations.json` distinguishes observations and interpretations not independently confirmed as defects.

Evidence organization:

- `environment/`: full protected-file hashes, heavy-tree fingerprints, runtime/provider discovery, read-only production inventory and isolated database restart comparison.
- `api/`: actual scripted requests, provider mock traces, fresh document extracts and route inventory. Browser HTTP traffic is separate from the scripted request count.
- `test_cases/`: raw managed outcomes, reviewed outcomes, explicit adjudication notes, existing-test command/exit/duration results and browser records.
- `screenshots/`: only new actual captures, with SHA-256 index. Diagnostic captures are labeled; repeated datasets do not increase the count of unique route/viewport combinations.
- `engineering/`: actual workspace snapshots, arithmetic oracle, manufacturer checks and application export artifacts. These are incomplete or synthetic software-test designs, never manufacturing-ready PCB files.
- `security/`: non-destructive API checks and browser storage scans.
- `logs/`: original execution logs, including QA harness setup/contract errors. They were not hidden or silently counted as app defects.
- `scripts/`: new QA-only harnesses/config mirrors. They require this repository, existing dependencies and, for some payload templates, the historical QA2 evidence. They are not an application installer or standalone test runner.

The application was never pointed at the production database for write operations. Builds/caches/database files used a fresh OS temporary directory. No application source, existing test, config, dependency, schema source or prior report was edited. No commit or push was made. No live paid AI request was authorized or issued; no supported non-OpenAI credential was available to this runtime. Local canned mocks cannot establish model quality.

`manifest.json` hashes the payload files, excluding itself and the outer ZIP. The ZIP contains no database. `environment/handoff_validation.json` records CRC and SHA-256 verification of the final handoff.
