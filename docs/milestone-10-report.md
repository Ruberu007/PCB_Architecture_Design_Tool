# Milestone 10 implementation report

Implementation is available for testing. Full milestone acceptance is **not claimed**: native visual review, complete real-part wearable/DAQ scenarios, queued/cancellable completeness runs and fine-grained changed-baseline reuse remain outstanding. Milestone 11 was not started.

| # | Requested item | Delivered result / qualification |
| --- | --- | --- |
| 1 | Existing architecture | Rust domain/Axum/SQLite, React/Vite and existing M2–M9 baselines, selected allocations, power calculations, evidence and provider services reused. No AGENTS.md found. |
| 2 | Implementation summary | Live Hardware Completeness inside Verification; evidence-based inventory, findings, review, plans and versioned approvals. |
| 3 | Rust modules | New `domain/completeness.rs`, `completeness/engine.rs`; server `completeness/{mod,service,manufacturer,ai}.rs`; domain/server module exports; M9 store visibility for shared guards; startup/health marker. Domain JSON snapshots add the existing serde_json dependency to the normal domain graph; desktop/Cargo.lock was updated offline. |
| 4 | Database migrations | `0010_completeness.sql`: scoped dependencies and authoring revisions, runs, stable finding identities, reviews, resolution plans, AI advice and immutable baseline versions with project/run/finding foreign keys. |
| 5 | Required-function inventory | Approved blocks, unmapped approved requirements, functional dependencies, interfaces, selected integration dependencies, M6 supply mappings and classified manufacturer circuitry. Optional and conditional obligations remain distinct. |
| 6 | Implementation model | Dedicated, multiple, integrated, architectural, external, absent and unknown types; implemented/partial/absent/unknown/not-applicable status. Rejected or deleted selections do not implement functions. |
| 7 | Deterministic rules | Pure Rust engine and rule catalog with version, applicability, input and evidence requirements; HTTP and AI cannot assign engineering outcomes. |
| 8 | Manufacturer classification | Mandatory-external, conditionally mandatory, recommended, optional, reference-only and unknown; explicit conditions, exact selected identity and existing manufacturer evidence. Derived excerpt candidates require classification. |
| 9 | Integrated recognition | Approved integrated M8 allocations suppress duplicate missing-block findings. Explicit evidence-backed implementation classifications can resolve supporting-function investigations. Capability does not establish system compliance. |
| 10 | Power completeness | Existing M6 sources/rails/loads shown and selection supply mapping investigated; manufacturer sequencing/regulation/charging/protection dependencies supported. Numeric compatibility and transient budgets stay in M6/M9. |
| 11 | Clock/reset | Applicable interface records, M8 dependencies and manufacturer statements; internal/integrated implementations supported, unknown configuration stays unknown. No universal crystal or reset IC requirement. |
| 12 | Programming/debug | SWD/JTAG and supporting dependencies reviewed as functions, allowing pads, connectors and integrated access. No universally mandatory debug connector. |
| 13 | Interfaces | CAN/CAN-FD controller/physical-layer, Ethernet PHY/magnetics, USB/VBUS/CC, I2C topology, high-speed, analog and other interface investigations. Presence of a protocol does not prove missing external circuitry. |
| 14 | RF | RF path/antenna/matching investigations plus classified exact-part support circuitry; integrated functions can suppress an addressed finding. No assumed external LNA/filter/switch or claimed RF performance. |
| 15 | Protection | Requirement/approved-block/integration/manufacturer-derived functions; no universal protection shopping list. |
| 16 | Verification-driven gaps | M9 report results retained as investigations; physical/certification evidence, incompatible implementation/interface, power conflict and missing evidence distinguished without inventing a component gap. |
| 17 | Determination | CONFIRMED_MISSING requires applicable represented absence and evidence. LIKELY_MISSING, NOT_VERIFIED and NOT_APPLICABLE remain separate. Engineer confirmation is a review status, not an automatic promotion of an unknown determination. |
| 18 | Deduplication | Stable input/function keys and stable backend GAP IDs; repeated AI suggestions deduplicated; classified excerpts supersede corresponding derived candidates. |
| 19 | Root cause grouping | Identical documented functions on the same rail can share one root with unioned affected references and retained child IDs. Category-only grouping is prohibited. |
| 20 | Human review | Append-only confirm, reject, request evidence, defer, under-review, comment and explicit risk/corrective-action records. Local labels are unauthenticated. |
| 21 | Resolution planning | All requested action types, function description, options and verification needs; navigation to M8/M6/M9. Proposals and accepted risks cannot mark implementation verified. Later evidenced implementation retains closure traceability as IMPLEMENTED_PENDING_VERIFICATION until appropriate linked M9 PASS or an evidence-backed not-applicable disposition. |
| 22 | Metrics | Required/implemented/partial/missing/unknown and finding counts; functional coverage, dependency review and resolution rate separately calculated. Empty denominators are null. |
| 23 | Completeness baseline | Frozen run, complete input/evidence snapshots, reviewed findings, plans, exceptions and explicit engineer acknowledgment. Approval is assessment review only. |
| 24 | Baseline versioning | Stable HCBASE identity with monotonically increasing immutable versions; prior versions project SUPERSEDED. |
| 25 | Change impact | Technical/evidence/trust/verification input changes project historical outputs STALE; original snapshots persist. Same-provenance affected analysis can reuse deterministic conclusions but never human approvals. Shared changes conservatively rerun all rules. |
| 26 | API endpoints | All requested equivalent analyze/run/finding/function/dependency/metric/review/resolution/AI/approval/baseline/history operations; revision-guarded dependency PATCH. See operation guide. |
| 27 | Frontend | Verification tabs; dashboard, six finding filters, detail/evidence, function/dependency/power/interface/RF/manufacturer/verification views, review, plans, approval and history; real API only in saved projects. |
| 28 | Dashboard | Completeness status, confirmed/unknown/critical/resolved counts and baseline approval status, with error state and navigation. |
| 29 | Tests added | Nine deterministic domain cases; API workflow, references/project isolation/AI, exact manufacturer classification/edit, SQLite reopening; four mocked frontend tests; one opt-in actual React/Rust workflow. All fixtures explicitly synthetic. |
| 30 | cargo fmt | PASS: `cargo fmt --all --check`. |
| 31 | cargo check | PASS: `cargo check --workspace --locked` and desktop manifest check. The desktop lockfile was refreshed offline for the domain JSON dependency, then its `--locked` check passed. |
| 32 | cargo clippy | PASS: workspace/all targets/all features with `-D warnings`. |
| 33 | cargo test | PASS: 150 full-workspace tests, 0 failures, 3 opt-in tests ignored. Subsequent closure-traceability coverage adds a ninth domain case; the focused final M10 run passed 13 tests (9 domain + 4 API), with its serving fixture ignored. |
| 34 | Frontend lint | PASS: TypeScript build, ESLint zero warnings and Prettier check. |
| 35 | Frontend tests | PASS: 80 regular tests; 10 opt-in tests skipped. Separate M10 actual-API test passed (1/1). |
| 36 | Frontend build | PASS: Vite production build. Existing nonfatal main-chunk >500 kB warning remains; limits were not weakened. |
| 37 | Manual end-to-end | Actual React/Rust synthetic integration passed analysis → resolution proposal → risk review → approval → remount persistence → upstream-change staleness. Separate backend reopening test covers SQLite persistence. Native browser review is pending (CUA inventory: no browser surfaces); no screenshot or full 37-step manual acceptance claimed. See `milestone-10-live-check.json`. |
| 38 | Known limitations | No queued/cancellable M10 worker; atomic synchronous reports only. Shared upstream changes cause conservative full invalidation; cross-revision rule reuse is not yet granular. Excerpt keyword extraction is advisory, not full PDF circuit interpretation. Complete real-part wearable/DAQ acceptance and native visual review remain pending. No schematic/netlist/layout, SI/RF, bench or production verification. |
| 39 | Exact run commands | See commands below and the operation guide; npm-free installed runtime path is supported on this machine. |
| 40 | Recommended M11 scope | Only after resolving M10 acceptance gaps: engineer-approved schematic/integration planning, traceable connectivity and controlled design handoff. No M11 implementation was started. |

## Commands used

From the repository root:

```sh
cargo fmt --all --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo run -p pcb-server --locked
```

Frontend commands (run with `frontend` as the working directory):

```sh
NODE_RUNTIME=/Users/milindaruberu/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node
"$NODE_RUNTIME" node_modules/typescript/bin/tsc -b
"$NODE_RUNTIME" node_modules/eslint/bin/eslint.js . --max-warnings 0
"$NODE_RUNTIME" node_modules/prettier/bin/prettier.cjs --check src '*.config.*'
"$NODE_RUNTIME" node_modules/vitest/vitest.mjs run
"$NODE_RUNTIME" node_modules/vite/bin/vite.js build
./run-local.sh
```

For the opt-in API integration, start the disposable fixture described in `milestone-10.md`, then set `PCB_COMPLETENESS_TEST_API_BASE_URL=http://127.0.0.1:3140` and `PCB_COMPLETENESS_TEST_PROJECT_ID` from `/private/tmp/pcb-m10-fixture.json` when running Vitest on `src/test/completeness.integration.test.tsx`. This test intentionally leaves only that disposable project stale. Sandbox permissions were required for the localhost connection; the permitted rerun passed. No paid provider was called.

Run the normal application in two terminals with `cargo run -p pcb-server --locked` at repository root and `./run-local.sh` in `frontend`; open `http://127.0.0.1:5173`.
