# Migration 0014 Validation

Migration: `crates/server/migrations/0014_requirement_analysis_dedup.sql` — creates `requirement_analysis_fingerprints(analysis_id PK → requirement_analyses, project_id → projects, fingerprint)` and index `requirement_analysis_fingerprint_lookup(project_id, fingerprint)`.

Script: `QA3/scripts/migration_0014.sh`; log: `QA3/logs/sanitized_test_logs/migration_0014_run.log`. Disposable DBs only. A first attempt (`…_attempt1_harness_error.log`) is invalid: the script's stop step failed so the legacy server kept serving port 3032; this was a QA3 script error, fixed and re-run.

| Check | Method | Result |
|---|---|---|
| Migration exists | file present, 6 lines, in `sqlx::migrate!` set | PASS |
| Applies to populated pre-0014 DB | legacy binary (commit 529d70c, migrations 1–13) creates project, engineer requirement and an AI analysis (5 drafts, 1 issue) via loopback mock; current binary starts on the same file | `_sqlx_migrations` 1–14; PASS |
| Existing records intact | row counts before/after; requirement `id, review_status, content_revision` dump compared byte-for-byte | identical; PASS |
| Fingerprint behaviour on legacy data | identical analysis after upgrade | legacy analysis reused via the `analysis_id IS NULL AND source_text/provider/model` fallback; drafts stay 5; one fingerprint row back-filled; PASS |
| New records | harness DEF-013: one analysis row + one fingerprint row after 3 identical runs | PASS |
| Restart persistence | restart current binary | counts unchanged (5 drafts, 1 analysis, 1 fingerprint); PASS |
| No unexpected loss | `PRAGMA integrity_check` ok; `foreign_key_check` 0 rows | PASS |
| Production DB | **copy** of `data/pcb-architect.db` (at migration 0004, 0 projects) upgraded 4→14, integrity ok; original file hash unchanged (`repository_integrity_report.md`) | PASS; production never migrated |

Observation: legacy duplicate analyses created before 0014 are preserved (not deleted), as claimed.
