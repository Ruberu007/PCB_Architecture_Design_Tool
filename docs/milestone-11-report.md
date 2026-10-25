# Milestone 11 implementation report

The live traceability implementation is available for testing. Full milestone acceptance is **not claimed**: complete real-part wearable/DAQ scenarios and native-browser visual acceptance remain pending. Existing M9/M10 real-hardware acceptance limits are preserved. Milestone 12 was not started.

| # | Requested report item | Result and qualification |
| --- | --- | --- |
| 1 | Existing architecture discovered | Rust domain/Axum/SQLite, React/Vite/Tauri, M2–M10 baselines and repositories, existing demo Traceability page and installed React Flow. No AGENTS.md found, including hidden project directories. Existing M9/M10 implementations have pending real-part acceptance; their authoritative records are reused. |
| 2 | Milestone 11 summary | Live engineering traceability matrix/graph, forward/backward paths, component justification, coverage and diagnostics, dry-run impact, human review, immutable snapshots and exports. |
| 3 | Rust modules modified | New domain `traceability.rs`/`traceability/engine.rs`; server `traceability/{mod,projection,service,ai,export}.rs`; module/routes/startup marker; M10 service visibility for reuse; shared closed-schema validator gains enforced string/array bounds. No new dependency. |
| 4 | Database migration | `0011_traceability.sql`: graph caches, node/edge indexes, links/authoring revisions, edge/issue reviews, impacts/reviews, baseline versions and export audit records; project-scoped keys/FKs. |
| 5 | Graph model | Directed typed project-scoped composite node references, explicit artifact versions, source baselines, canonical edges, provenance and graph fingerprints/version. Projection caches and snapshots do not become authoritative evidence objects. |
| 6 | Node types | All requested types; OTHER represents actual existing technical parameters, power architecture/profiles/calculations, integration dependencies and manual implementation records. No invented artifact record or datasheet. |
| 7 | Relationship types | Explicit registry for all requested types; documented source/target semantics and directions. RELATED_TO is advisory and supplies no implementation/evidence coverage. |
| 8 | Graph projection | Approved/scoped M2–M10 records projected through existing services. Equivalent authoritative edges coalesce provenance. Source reads are checked for consistency; wrong-project snapshots are rejected. Cache reuse avoids regeneration for unchanged input and reuses authoritative sections for local link changes. |
| 9 | Relationship validation | Existence, project, version, lifecycle, typed endpoint pairing, invalid self-reference, duplicate association, evidence references, bounded rationale and exact review revision checked in Rust with transactional input guards. |
| 10 | Forward traceability | Bounded breadth-first multi-hop paths with node/edge sequence, source-record provenance, versions, truncation and pagination. |
| 11 | Backward traceability | Same canonical edges traversed in reverse; no duplicate inverse relationships. Current-only by default; explicit inclusion of noncurrent paths for investigation. |
| 12 | Requirements matrix | Every current approved requirement appears with typed reference arrays and missing associations. Shared architectures do not fan out every component to every requirement. M9 outcomes remain independent of TRACEABLE status. |
| 13 | Component justification | Actual selected identities/MPNs/quantities, requirements, allocations, support dependencies, evidence and decisions. Supporting components can be justified without a direct requirement link. No automatic removal. |
| 14 | Evidence traceability | Exact source, excerpt, locator, hash, document revision, claim and review association preserved. Missing evidence/source endpoints are diagnosed; a document URL alone is not a verified technical claim. |
| 15 | Verification traceability | Plans/checks/results/calculations/issues/reviews linked from M9. Outcomes are never recalculated. Shared check criteria cannot assign another requirement's final result. Component-only PASS does not become physical validation. |
| 16 | Completeness traceability | M10 findings, affected requirement/block/selection/interface/rail, resolution proposals and reviews. RESOLVED_BY links a plan without declaring verified closure. No duplicate hardware-gap engine. |
| 17 | Power traceability | Existing M6 sources/converters/rails/loads/profiles/architecture/calculation and scoped M9 power/runtime associations; M8 allocations connect components to represented functional loads. No new power math. |
| 18 | Interface traceability | Canonical source block → interface → destination block, actual type/direction/parameters/evidence and linked verification/completeness records. |
| 19 | Orphan detection | Unallocated/unimplemented/unverified-association requirements, unjustified selected components and unlinked evidence diagnosed separately. Unlinked evidence can remain research material. |
| 20 | Broken link detection | Precise missing endpoint/evidence, project mismatch, invalid type/self-edge and missing provenance diagnostics; explicit version/lifecycle staleness. Conflicting reciprocal supersession requires clarification without banning ordinary dependency cycles. |
| 21 | Change impact | Versioned dry-run requests, matching artifact/change types, bounded semantic propagation, direct/transitive/potential impact, confidence, primary/alternative paths and recommended rechecks. Reviews do not execute or approve engineering changes. |
| 22 | Traceability coverage | Explicit approved-requirement denominator for allocation/implementation/evidence/verification/current traceability; current verification associations, orphan components, broken/stale links and issues separate. Null zero-denominator percentages. |
| 23 | Traceability issues | Deterministic derived IDs, affected artifacts/source records, rationale/recommended action and append-only scoped review/exception records. FAIL alone is not a traceability issue. Corrected relationships are reevaluated; an issue review cannot fabricate RESOLVED. |
| 24 | Human review | Create/edit proposed links, approve/reject/clarify exact revisions, review issues/impacts and record explicit risks/corrective actions. Authoritative upstream records are read-only here. Engineer labels are local and unauthenticated. |
| 25 | AI assistance | Existing provider/semaphore, focused context ≤96 kB, 30-second timeout, closed schema and Rust reference/type/version/evidence validation. Output persists as AI_SUGGESTED/PENDING_REVIEW with server-assigned IDs. No source edit, outcome assignment or automatic approval. |
| 26 | Traceability baseline | Explicit acknowledgment, compatible current M2–M10 context, reviewed proposals and explicit unresolved-issue dispositions. Frozen graph, matrix, issues, coverage, reviews, source versions and rationale. |
| 27 | Baseline versioning | Stable TRACEBASE ID with immutable increasing versions, SUPERSEDED history and stale live projection after technical/review changes. SQLite reopening and historical export tested. |
| 28 | Export functionality | Matrix, component justification, verification, completeness, impact and coverage in CSV/JSON. Live or selected immutable baseline snapshot, project/time/source/baseline provenance, exact-byte content hash, quoted/neutralized CSV cells and preserved outcomes. No XLSX dependency added because no existing spreadsheet export infrastructure exists. |
| 29 | API endpoints | Requested graph/matrix/coverage/issues/artifacts/forward/backward/relationships/reviews/impact/history/AI/approve/baseline/export equivalents, plus workspace, rebuild, issue review and link PATCH. See operation guide for routes and payloads. |
| 30 | Frontend changes | Live saved-project Traceability workspace; explicit demo preserved; lazy-loaded feature UI; searchable/filterable/sortable/paginated matrix with column visibility/details; focused React Flow, paths, specialized artifact views, impact, reviews, history and export. |
| 31 | Dashboard integration | Actual current traceability coverage, untraceable requirements, orphan components, broken/stale links, open issues and baseline status, with error handling and navigation. |
| 32 | Tests added | Twelve domain cases, four API workflows, CSV quoting/formula test, shared-schema bound test, six frontend cases and one opt-in actual React/Rust workflow. Synthetic fixtures and mocked providers only. |
| 33 | cargo fmt | PASS: `cargo fmt --all --check`. |
| 34 | cargo check | PASS: workspace check; desktop manifest validation also run after frontend build. |
| 35 | cargo clippy | PASS: workspace/all targets/all features with `-D warnings`. Narrow projection-envelope argument-count annotations document adapter signatures; validation and other lints remain enabled. |
| 36 | cargo test | Final full regression run: 169 passed, 0 failed, 4 ignored. Focused M11 run: 16 passed (12 domain + 4 API), serving fixture ignored. |
| 37 | Frontend lint | PASS: TypeScript, ESLint zero-warning and Prettier checks. |
| 38 | Frontend tests | 86 regular tests passed; 11 opt-in tests skipped. The M11 actual-API workflow passed separately (1/1). |
| 39 | Frontend build | Production Vite build passed. The preexisting large-main-chunk warning is retained; the traceability feature is lazy-loaded and no warning threshold was weakened. |
| 40 | Manual end-to-end | Actual React/Rust synthetic workflow passed matrix/forward graph, approved/rejected links, impact, issue exceptions, baseline approval, frozen JSON/CSV export, UI remount and staleness after changing a selected component quantity. Backend test separately reopens SQLite and tests immutable versions/historical exports. CUA returned no browser surfaces: no native visual/download or full 38-step real-part acceptance claimed. See `milestone-11-live-check.json`. |
| 41 | Known limitations | Real-part wearable/DAQ and native visual acceptance pending. Upstream-source changes conservatively rebuild projection; local link/issue review uses cache/section reuse, but source stamps still scan project records. No cache GC policy or XLSX. Local engineer labels are unauthenticated, consistent with the existing app. No schematic/netlist/layout, physical, RF/SI or production validation. |
| 42 | Exact application commands | Repository root: `cargo run -p pcb-server --locked`; frontend: `./run-local.sh`; open `http://127.0.0.1:5173`. Full paths and validation commands below. |
| 43 | Recommended M12 scope | After acceptance gaps are closed: engineer-controlled schematic/connectivity planning, trace-linked implementation handoff and reproducible change control. No Milestone 12 code was started. |

## Commands

Backend, from the repository root:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool"
cargo fmt --all --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo run -p pcb-server --locked
```

Frontend, in another terminal:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
./run-local.sh
```

On a clean machine install Node/npm and use `npm ci`, `npm run dev`. For the installed runtime used in validation, from `frontend`:

```sh
NODE_RUNTIME=/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node
"$NODE_RUNTIME" node_modules/typescript/bin/tsc -b
"$NODE_RUNTIME" node_modules/eslint/bin/eslint.js . --max-warnings 0
"$NODE_RUNTIME" node_modules/prettier/bin/prettier.cjs --check src '*.config.*'
"$NODE_RUNTIME" node_modules/vitest/vitest.mjs run
"$NODE_RUNTIME" node_modules/vite/bin/vite.js build
```

Desktop compatibility check, from the repository root:

```sh
cargo check --manifest-path desktop/Cargo.toml --locked
```

For the isolated real-API test, start `serve_traceability_fixture` as documented in `milestone-11.md`, then set `PCB_TRACEABILITY_TEST_API_BASE_URL=http://127.0.0.1:3141` and `PCB_TRACEABILITY_TEST_PROJECT_ID` from `/private/tmp/pcb-m11-fixture.json` when running `src/test/traceability.integration.test.tsx` with Vitest. Localhost tests require appropriate sandbox permissions. Two initial UI-harness failures were corrected by targeting the intended enabled form action and acknowledgment checkbox; no application checks were weakened. A fresh disposable fixture was used for each retry. No user project was modified by these tests and no paid AI calls were made.
