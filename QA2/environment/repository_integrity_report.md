# Repository Integrity Report

- Baseline captured: 2026-10-31T19:14:26.712147+00:00
- Comparison captured: 2026-10-31T20:03:59.717244+00:00
- Branch: `main` → `main`
- Commit: `5c27c493fb83dd117d458bcb3dbca9417dc6f8be` → `5c27c493fb83dd117d458bcb3dbca9417dc6f8be`
- HEAD tree: `7423c490a9e70efb0b97c1d8537be0b2a6a4c981` → `7423c490a9e70efb0b97c1d8537be0b2a6a4c981`
- Files hashed (SHA-256, excluding .git, QA2, heavy trees): 834 → 834

## Git status

| Snapshot | Porcelain status |
| --- | --- |
| Baseline | ?? PCB_Architecture_Development_AI_Agent/<br>?? QA2/ |
| Final | ?? PCB_Architecture_Development_AI_Agent/<br>?? QA2/ |

Expected difference: `?? QA2/` appears only after QA2 artifacts exist (QA2 is excluded from hashing).

## File hash comparison

| Category | Added | Removed | Changed | Result |
| --- | --- | --- | --- | --- |
| Application source (crates/, frontend/src, desktop/) | 0 | 0 | 0 | UNCHANGED |
| Configuration / dependency manifests | 0 | 0 | 0 | UNCHANGED |
| Databases (data/) | 0 | 0 | 0 | UNCHANGED |
| QA1 artifacts (QA/, QA handoff ZIP) | 0 | 0 | 0 | UNCHANGED |
| Previous refinement evidence (docs/) | 0 | 0 | 0 | UNCHANGED |
| Build outputs (frontend/dist, build/) | 0 | 0 | 0 | UNCHANGED |
| Other files | 0 | 0 | 0 | UNCHANGED |

## Heavy-tree fingerprints (path+size+mtime)

| Tree | Baseline files | Final files | Result |
| --- | --- | --- | --- |
| `desktop/target` | 10236 | 10236 | UNCHANGED |
| `frontend/node_modules` | 15116 | 15116 | UNCHANGED |
| `target` | 203420 | 203420 | UNCHANGED |

## Detail

**Added:** none

**Removed:** none

**Changed:** none

## Verdict

PASS — no repository file outside QA2/ changed.
## Files written outside the repository (OS temporary locations)

| Location | Created by | Notes |
| --- | --- | --- |
| Session scratch directory (`/private/tmp/claude-501/.../scratchpad`) | QA2 | Cargo target dir, Vite caches, both frontend bundles, isolated QA2 SQLite DB (`qa2-isolated.db`), downloaded manufacturer PDFs. Not bundled. |
| `/private/tmp/pcb-m9-persistence-*.db`, `pcb-m10-persistence-*.db`, `pcb-m11-persistence-*.db` (one each at 00:49–00:50) | Existing Rust tests (hard-coded paths) | Created by `cargo test`; outside the repository. Earlier files with 00:15–00:17 timestamps pre-date QA2. |
| `/private/tmp/pcb-m12-fixture.json` | Existing ignored test `serve_diagram_fixture` | Fixture project pointer. |

Production database `data/pcb-architect.db` was never opened read-write (read-only `immutable=1` count only); its SHA-256 is unchanged. QA1 artifacts (`QA/`, `PCB_Architect_AI_QA_Handoff.zip`) and previous refinement evidence (`docs/frontend-refinement/`) are unchanged.
