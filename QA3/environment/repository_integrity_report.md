# QA3 Repository Integrity Report

Snapshots: `pre_test_integrity.json` (start of QA3) and `post_test_integrity.json` (after all tests, before packaging). Script: `QA3/scripts/integrity.py` (SHA-256 of every tracked and untracked-non-ignored file outside `QA3/`; fingerprints of heavy ignored trees).

| Check | Result |
|---|---|
| Git branch / commit | `main` @ `d6f0cfe21555c6862f7de6ba98d153ce2de328f2` before and after — unchanged |
| Git status | before and after identical: `?? QA2/PCB_Architect_AI_QA2_Handoff.zip`, `?? QA2/runs/2026-11-08/PCB_Architect_AI_QA2_Handoff.zip` (pre-existing), `?? QA3/` (new QA3 artefacts) |
| 1,534 hashed files (tracked + untracked non-ignored, outside QA3) | 0 changed, 0 removed, 0 added |
| Rust sources (`crates/`) aggregate | identical |
| Frontend sources (`frontend/src/`) aggregate | identical |
| Desktop sources | identical |
| Existing tests | identical (part of the aggregates above) |
| Dependency manifests & lockfiles (Cargo.toml ×5, Cargo.lock, package.json, package-lock.json) | identical |
| Configuration (config/*.toml, vite/vitest/tsconfig/eslint, tsconfig.tsbuildinfo, .gitignore) | identical |
| Production DB `data/pcb-architect.db` | identical SHA-256 `af9162dbb588…`; no `-wal`/`-shm` created; copied once (read) for the migration test |
| Existing projects / baselines | production DB unchanged ⇒ no existing project, baseline or evidence altered |
| QA1 evidence (`QA/`) | identical |
| QA2 evidence (`QA2/` incl. runs/2026-11-08) | identical |
| QA2 remediation evidence (`docs/qa2-remediation/`) | identical |
| `frontend/node_modules`, `frontend/dist`, `build/`, `desktop/target` | file count, size and newest mtime identical |

## Unexpected change (reported, not reverted)

`target/` (git-ignored Cargo build cache in the repository root): same file count (224,456) but +6.37 MB and newest mtime 2026-11-08 15:40:51. 326 files were modified, including `target/flycheck0/stdout|stderr`, `target/.rustc_info.json` and `target/debug/deps/*.rmeta|*.d`.

Assessment: `flycheck0` is the rust-analyzer (VS Code) on-save `cargo check` directory. Every cargo command issued by QA3 set `CARGO_TARGET_DIR` to the external scratch directory (`…/scratchpad/cargo-target`, `cargo-target-old`), so these writes were made by the IDE's language server, triggered while QA3 harness files were saved. They are regenerable build metadata, not source, configuration or data. Per the QA3 policy they were **not** reverted.

## QA3-created files

Only under `QA3/` (reports, evidence, screenshots, harness and scripts, logs, handoff ZIP). The QA3 harness has its own `QA3/harness/Cargo.toml` and a QA3-local copy of `Cargo.lock` (identical versions; only the `qa3-harness` root entry added) — the application manifests/lockfile were not modified.

Codebase integrity is therefore established for all protected files.
