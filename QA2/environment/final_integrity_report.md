# Final Integrity Report (QA2)

| # | Check | Result |
| --- | --- | --- |
| 1 | Source-file hashes (crates/, frontend/src, desktop/) | PASS |
| 2 | Git status = baseline + `?? QA2/` only | PASS |
| 3 | Protected configuration (Cargo.*, package*.json, configs, config/) | PASS |
| 4 | Protected database data/pcb-architect.db | PASS |
| 5 | Existing engineering baselines (production DB holds 0 projects; unchanged) | PASS |
| 6 | QA1 reports (QA/reports/) | PASS |
| 7 | QA1 screenshots (QA/screenshots/) | PASS |
| 8 | QA1 handoff ZIP | PASS |
| 9 | No source changes (all hashed files identical) | PASS |
| 10 | QA2 files separate (all new files under QA2/) | PASS |
| 11 | QA2 ZIP readable, checksums match, no DBs, no secrets | PASS |

Git status at completion: `?? PCB_Architecture_Development_AI_Agent/`, `?? QA2/`

ZIP verification: {"zip_bytes": 112467683, "entries": 496, "testzip": null, "checksum_mismatches": [], "db_files": [], "secret_pattern_entries": []}

QA2 servers (backend 3250, mock 18090, fixture 3142, static 5173) were stopped before this check. Nothing was reverted or concealed; no unexpected modification occurred.

---

#  Final Compare

- Baseline captured: 2026-10-31T19:14:26.712147+00:00
- Comparison captured: 2026-10-31T20:08:29.236544+00:00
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
