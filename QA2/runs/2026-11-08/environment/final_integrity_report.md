# QA2 read-only integrity validation

Date: 2026-11-08 (Asia/Colombo). Verdict: **PASS**.

- Commit: `529d70cf414c05296c1b22223503ff03c2fc7b63`; branch `main`.
- SHA-256 checked files: 1013.
- Added / removed / changed protected files: 0 / 0 / 0.
- Source, configuration, lockfiles, migration files, production database, QA1 evidence, refinement evidence and previous QA2 artifacts are unchanged.
- Prior QA2 files included in protection: 179.
- Heavy dependency/build trees retain their path/size/mtime fingerprints: desktop/target, frontend/node_modules, target.
- Git status unchanged from baseline. All current-run artifacts are inside `QA2/runs/2026-11-08/`; runtime outputs are in a fresh OS temporary directory.
- Existing production database was inspected read-only: 0 projects. Its SHA-256 remains `af9162dbb588dcc10e93ce337abc693eac3e3a59e259909f83a5e9e026ee5c75`. No existing engineering baseline or project was changed.
- Only the new disposable database was initialized using existing migrations; no schema source or existing database migration was changed.
- The isolated database retained all 146 table hashes across restart using the independently rebuilt backend (97 populated). SQLite integrity: ok; foreign-key violations: 0.

Baseline and final snapshots give per-file details. No unexpected modification was detected or reverted.
