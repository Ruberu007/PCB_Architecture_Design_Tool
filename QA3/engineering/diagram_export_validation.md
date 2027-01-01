# Diagram and Export Validation (M12)

| Check | Evidence | Result |
|---|---|---|
| Five diagram types generated, validated, reviewed and approved through the API | QA3-M12-01 | PASS |
| Approval before presentation review refused; approval needs current M2–M11 baselines | harness request log (400 "Approval requires current M2–M11 baselines…" observed while upstream was stale) | PASS |
| Final architecture baseline + package generation | QA3-M12-01 (`APPROVED_WITH_EXCEPTIONS`, handoff `READY_WITH_EXCEPTIONS`) | PASS |
| SVG/PNG/JSON/CSV export of system overview | QA3-M12-EXP-svg/png/json/csv; files in `engineering/exports/system_overview.*` | PASS |
| Canvas rendering in Chromium (approved state) | UI3-final-DIAG-*: 15/10/13/4/10 nodes | PASS |
| Current-revision selection (DEF-007) | QA3-DEF007-01..06 incl. shuffled responses | PASS |
| Upstream change marks diagrams and final baseline STALE | QA3-DEF007-PREP (`all_stale_after_change: true`) | PASS |
| Unrelated research marks diagrams STALE | QA3-STALE-01 | FAIL → QA3-DEF-001 |
| In-memory fixture after idle (DEF-014) | probes t0…+32 min; integration test after 11.5 min idle | PASS |
| React/Rust diagram-to-package integration | `diagram_package_integration_after_11min_idle.log` 1/1 | PASS |
| Layout persistence | repository test `diagrams_generate_layout_review_freeze_and_inspect_exports` (passes in QA3 run; layout revision 2, baseline unchanged) | PASS (automated test only) |
