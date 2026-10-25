# Milestone 12 implementation report

Status: implementation available; full milestone acceptance is **not declared complete**. Native-browser acceptance and complete engineering wearable/DAQ source-baseline scenarios remain outstanding. This report distinguishes implemented software from engineering validation.

1. **Existing architecture discovered.** Rust domain + Axum/SQLx SQLite server, existing provider abstraction and local request guard; React/TypeScript, React Flow, saved-project/demo boundary. M2–M11 authoritative snapshots, deterministic M6 calculations and M11 projection/review/export infrastructure reused. Pre-existing working-tree changes preserved.
2. **Implementation summary.** Live source-backed diagrams, presentation revisions, layout, validation/review, explicit final baseline, background package generation and six export formats. No schematic capture, routing or Gerbers.
3. **Rust modules.** New domain `diagram.rs`; server `diagrams/{mod,export,ai}.rs`; closed diagram AI schema. Minimal integration changes to domain/server exports, routes, AppState rendering semaphore, startup recovery, traceability service visibility, health/startup label and dependencies. Prior M2–M11 engineering models remain authoritative.
4. **Migration.** `0012_diagrams.sql`: immutable system_diagrams revisions; diagram_review_records; diagram_validation_results; final_architecture_baselines; engineering_design_packages; engineering_package_artifacts; engineering_export_records; composite project keys, FKs and indexes.
5. **Models.** Typed DiagramType, LayoutMode, Diagram, DiagramNode, DiagramEdge, Layout, Position, Annotation, PresentationGroup and Validation. Final/package records use versioned structured JSON snapshots following existing SQLite conventions; presentation state is separate from upstream engineering records.
6. **Generation architecture.** Deterministic projection of the M11 assessment with exact source node/version/data and edge/provenance references. Combined fingerprint includes source context, M11 approved baselines and issue reviews. Missing source context permits warnings on drafts, never final approval.
7. **System overview.** Actual architecture, functional, component, interface and power artifacts. Source roles/labels are retained. No hardcoded example subsystem or manufacturer data.
8. **Functional diagram.** M5 blocks, functional dependencies and interface records; actual flattened parent/integration fields. Unresolved implementation remains visibly unresolved; optionality is retained in source data.
9. **Component diagram.** M8 current selected types, source quantities/reference designators, allocations and conceptual functions. One physical type is not duplicated to represent multiple functions; multiple selected types per block remain separate associations.
10. **Power diagram.** Existing M6 sources/stages/rails/loads and relationships. POWERED_BY is reversed only for displayed supply-to-load flow, with original reference retained. Values, origins and unknowns remain unchanged; calculations are not duplicated.
11. **Interface diagram.** M5 interface records and scoped relationships; direction and electrical parameters retained in source inspector. Existing RF/clock/reset/analog/digital classification can drive edge type without inventing a circuit. Graph relationship direction is not pin-level signal verification.
12. **Hierarchical subsystems.** Source parent/integration references support multi-level navigation. Presentation groups have validated parents/member IDs, cycle rejection and group navigation. Advanced group editing currently uses JSON rather than a dedicated visual group editor.
13. **Automatic layout.** Stable topological layers for left-to-right, top-to-bottom, hierarchical and power-tree modes; cycles terminate in a final layer. Rearrangement is a new revision.
14. **Manual layout.** Drag/resize, viewport, dimensions, collapse/navigation state, notes, layer preferences, safe style tokens and routing settings persist. Capture Layout then Save Layout; advanced JSON input is validated in Rust.
15. **Regeneration.** Same diagram ID, increasing revision, existing positions/dimensions/notes retained, new nodes positioned, removed positions discarded. Retained invalid group references surface as conflicts rather than silently changing the groups.
16. **Verification overlays.** Exact related result IDs/outcomes and conservative summary; FAIL outranks other outcomes, unfamiliar/empty states are NOT_VERIFIED. Summary describes referenced checks only. Original M9 results are not changed.
17. **Completeness overlays.** Actual finding references/states retained separately from verification. Missing hardware, unresolved dependencies and missing evidence are not equated. Full finding records are available in source inspection.
18. **Traceability overlays.** Per-requirement M11 status retained; links navigate to the authoritative traceability workspace. Traceability is not satisfaction.
19. **Component inspector.** Selected source record, exact-part label, quantity, allocation references and complete source graph are available. Detailed data remains inspectable without manufactured specifications; component-selection page is linked.
20. **Interface inspector.** Selecting an edge displays the original relationship/provenance and its interface source data through source inspection. No inferred rates, domains or component pin mappings.
21. **Manufacturer evidence.** Referenced evidence review states and original evidence/source records retain excerpts, URLs, revisions and locators. Packages contain an evidence index, not fictional or silently downloaded documents.
22. **Validation.** Ownership, exact node snapshots, edge references/endpoints, duplicate links, hierarchy, layout bounds/references, baseline fingerprint. Validation results are persisted; VALID means source consistency only.
23. **Human review.** Explicit actor, decision, rationale, boundary acknowledgment and exact revision. Latest affirmative presentation review required before baseline approval. Requests/rejections/exception acceptance remain append-only.
24. **Final architecture baseline.** Five current diagram types must have explicit baseline approvals. Source assessment, diagram snapshots, review history, exception rationale, unresolved items and approver are frozen together.
25. **Versioning.** Immutable diagram revisions and monotonic final/package versions. Layout edits do not overwrite approved snapshots. Previous final versions project as superseded; source changes project as stale.
26. **Change impact.** Combined fingerprints identify affected diagrams/final baselines; existing M11 impact service remains the authoritative dry-run analysis. No automatic engineering modification. Stale handoff readiness becomes REVIEW_REQUIRED.
27. **Engineering package.** Frozen-baseline document control, architecture/requirements/source records, selected components, power/interfaces, evidence, verification/completeness/traceability, consolidated open items, risks and approvals. No placeholder circuits.
28. **PDF.** Deterministic pdf-writer server report with sections, source summaries, controls, notes/page numbers and fixed-scale landscape diagram sheets. Large layouts use overlapping sheets with complete nodes and explicit cross-sheet relationship references instead of shrinking. Oversized individual nodes fail explicitly with guidance to resize/export SVG. Core Helvetica currently maps unsupported Unicode to `?`; JSON/SVG retain full text. Rendered report pages inspected using bundled Poppler.
29. **SVG.** Full-layout geometry, escaped text, no external assets or user-supplied SVG/HTML, source labels, engineering limitation legend. Rendered SVG/PNG inspected.
30. **PNG.** resvg rendering with text, full diagram beyond viewport, scale 0.25–4 and 32-megapixel bound. Excessive renders fail explicitly; no silent truncation.
31. **JSON.** Schema-versioned diagram plus exact artifact references/data; frozen final architecture JSON in each package.
32. **CSV.** Diagram artifacts and package tables for selected components, allocations, interfaces, rails, verification, traceability and open items. Stable IDs and original source fields retained; formulas neutralized, quotes/newlines escaped.
33. **ZIP.** Reports, all five SVG diagrams, architecture JSON/tables, evidence index, approvals and manifest under PCB_Architect_AI_Project. Only real recorded artifacts included.
34. **Manifest.** Source context, final revision, software version, package version/time/settings, included paths, lengths, approval and limitations. It does not recursively hash itself.
35. **Checksums.** SHA256 of actual file bytes. API tests unzip every manifest entry and recompute its hash. Stored artifacts are downloaded unchanged after generation.
36. **API.** Project-scoped diagrams generate/detail/history/layout/auto-layout/validate/review/approve/export/presentation-ai; architecture finalize/final-baseline; engineering-package generate/list/detail/cancel/download. Closed mutations carry expected fingerprint/revision and actor. See operation document for payloads.
37. **Frontend.** Live lazy-loaded System Diagram workspace; retained explicit demo page; React Flow, type switching, source inspector, overlays, layout/save, review/final approval, status polling, error states and exports. Advanced layout/group/routing controls use validated JSON.
38. **Dashboard.** Final baseline status, diagram count, package version and handoff readiness link to the live workspace. Stale final status never retains a ready handoff claim.
39. **Security.** Existing loopback Host, allowed Origin and X-PCB-Client guards retained. SQL lookups/keys are project scoped; downloads accept format enums, not filesystem paths; SVG text escaped; no arbitrary imported graph endpoint; no API secrets in generated artifacts. Existing app remains single-user/local/unauthenticated; reviewer labels explicitly state this. Multi-user roles are not claimed.
40. **Tests added.** Eleven domain tests cover references, ownership, many-to-many allocation, integrated/unresolved functions, hierarchy/duplicate rejection, regeneration/layout, power unknowns/ordering, interface vocabularies/parameters, conservative aggregation, wearable/DAQ synthetic topology and a 253-node layout. Three API tests cover source projection, review/approval/freeze, exports/PDF contents/manifest hashes, layout history/regeneration, staleness, isolation/revision guards and structured AI/advisory failures. Four frontend tests plus one separate real React/Rust opt-in workflow. Fixture data is synthetic and not manufacturer validation.
41. **cargo fmt.** Passed, workspace formatting.
42. **cargo check.** Passed, workspace locked check. Desktop dependency lock updated for new renderer dependencies and desktop check passed.
43. **cargo clippy.** Passed workspace/all targets/all features with `-D warnings`.
44. **cargo test.** 183 passed, zero failed, five ignored (opt-in fixtures/public HTTPS smoke). Initial sandbox run could not bind existing local HTTP adapter fixtures; rerun outside sandbox is required and was performed. No tests removed or weakened.
45. **Frontend lint.** ESLint zero-warning check passed; TypeScript build check passed; Prettier check passed.
46. **Frontend tests.** 90 regular tests passed; opt-in tests skipped by default. Separate actual React/Rust Milestone 12 workflow passed, including five approvals, finalization, package contents/signatures and reload.
47. **Frontend production build.** Passed. Existing nonfatal main-chunk size warning remains (~608 kB); warning threshold unchanged, diagram workspace is lazy loaded.
48. **Manual E2E.** Synthetic API workflow and actual React/Rust workflow passed; PDF pages and full-diagram image rendered and inspected. CUA reported no controllable browser surfaces. Native 48-step walkthrough, pointer/zoom/resize interaction, real browser download behavior and complete engineering wearable/DAQ project acceptance are not claimed. All test databases are disposable; user projects were not modified.
49. **Known limitations.** Full milestone sign-off pending those acceptance steps. Synthetic topology tests are not complete real-part approved wearable/DAQ baselines. Core-font PDF Unicode substitution; remote evidence indexed only; JSON advanced group/routing editor; bounded renders; source adapters conservatively regenerate on upstream changes; single-instance rendering semaphore; no multi-user authorization. Reports are architecture handoff, not production BOM/schematic/PCB validation.
50. **Exact run commands.** See below; `run-local.sh` handles the bundled Node installation when npm is absent.
51. **Roadmap status.** Milestones 1–11 functionality preserved by regression suite; prior native/engineering acceptance limitations remain. Milestone 12 implementation is available but full acceptance is pending. No later milestone, schematic capture, routing or Gerber work started.
52. **Future improvements.** Complete controlled-browser and real engineering scenario acceptance; dedicated visual grouping/routing tools; embedded Unicode PDF fonts; more polished evidence/parameter tables; specialized RF/clock/reset glyphs; fine-grained projection reuse; authenticated multi-user roles before any hosted deployment.

## Commands

Backend:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool"
cargo run -p pcb-server --locked
```

Frontend (separate terminal):

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
./run-local.sh
```

Disposable synthetic source-baseline fixture:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool"
PCB_DIAGRAM_FIXTURE=1 cargo test -p pcb-server --test traceability serve_diagram_fixture --locked -- --ignored --nocapture
```

Then frontend: `VITE_API_BASE_URL=http://127.0.0.1:3142 ./run-local.sh`. Choose the UUID printed by the fixture. Ctrl+C stops it; no user database is touched.

Checks use normal cargo commands and existing npm scripts. This machine's fallback Node executable is `/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node`; run it from frontend with `node_modules/typescript/bin/tsc -b`, `node_modules/eslint/bin/eslint.js . --max-warnings 0`, `node_modules/vitest/vitest.mjs run`, `node_modules/prettier/bin/prettier.cjs --check src '*.config.*'`, `node_modules/vite/bin/vite.js build`.

The opt-in live UI test uses PCB_DIAGRAM_TEST_API_BASE_URL and PCB_DIAGRAM_TEST_PROJECT_ID against a fresh disposable fixture; it intentionally creates/approves synthetic records. Never point it at a user project.
