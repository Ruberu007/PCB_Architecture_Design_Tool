# Milestone 12: system diagrams and engineering handoff

The saved-project System Diagram page projects M2–M11 engineering artifacts. Demo mode retains its explicitly labeled demo. A diagram is a presentation, never a second engineering source of truth.

## Engineering boundaries

- ARCHITECTURE COMPLETE ≠ SCHEMATIC COMPLETE
- SELECTED COMPONENT ≠ VERIFIED PCB IMPLEMENTATION
- FUNCTIONAL CONNECTION ≠ VERIFIED ELECTRICAL NET
- POWER BUDGET ≠ MEASURED POWER CONSUMPTION
- MANUFACTURER EVIDENCE ≠ PHYSICAL VALIDATION
- TRACEABILITY COMPLETE ≠ REQUIREMENTS PASSED
- APPROVED DESIGN PACKAGE ≠ PRODUCTION READY

## Data and generation

`pcb_domain::diagram` contains typed diagram, node, edge, layout, group and validation models. Generation is deterministic over the existing M11 assessment. Nodes retain complete authoritative artifact references, versions, source data and provenance. Edges retain the entire authoritative M11 relationship. M8 selections are shown once per selected type, with the source quantity and reference designators retained; integrated functions are conceptual children, never invented additional ICs. Many-to-many implementation links remain many-to-many.

Views: system overview, functional architecture, component architecture, power distribution and interface architecture. Domain types also reserve subsystem/custom presentations. Actual functional parent/integration references support nested subsystem navigation. Missing implementations use UNRESOLVED_FUNCTION; optionality stays in the original block record. No module, antenna, protection circuit or signal parameter is invented.

M11's compatible-baseline adapter provides requirements, selected architecture, functional/power references, components, verification, completeness and traceability context. The fingerprint includes source changes, traceability baselines and issue reviews. Approval requires current M2–M11 context. Partial draft diagrams are permitted with explicit warnings.

Power is displayed in supply-to-load direction by reversing the existing POWERED_BY relationship; the original reference is retained. Allocation/derivation associations are ANNOTATION edges, not electrical connections. Interface parameters and their direction are shown as recorded in the inspector. Graph arrows indicate the recorded relationship, not inferred pin-level signal direction. RF/clock/reset details remain authoritative interface records; the current visual edge vocabulary is deliberately conservative rather than guessing signal classes.

## Layout and hierarchy

Initial layout and automatic rearrangement use stable topological layers. Cyclic leftovers are placed in a final layer; dependency cycles do not become invented electrical errors. Modes: left to right, top to bottom, hierarchical and power tree. Manual moves/resizes, viewport, collapsed groups, visible-layer preferences, notes, safe style tokens and edge routing are presentation data. Capture layout then Save Layout. The advanced editor supports group parent/member references and styles/routes; Rust validates every reference, size and group cycle.

Every save creates a new immutable diagram revision. Regeneration preserves existing positions, dimensions, annotations and layout preferences, removes superseded position references, and places new nodes. Invalid retained group references appear as presentation conflicts, requiring explicit correction. It never changes an upstream block, selected component, interface, evidence item or result.

## Overlays and inspectors

Verification preserves all related result IDs/outcomes. Aggregation priority is FAIL, STALE, WARNING, NOT_VERIFIED, then PASS for all known applicable referenced checks; all N/A yields NOT_APPLICABLE. Empty or unfamiliar states yield NOT_VERIFIED. This summarizes related checks only, not an entire component's verified correctness. Completeness finding IDs and per-requirement traceability states remain separate. Source inspectors retain evidence excerpts, document references, parameters, units, conditions and engineering decisions; full graph details remain inspectable and authoritative workspaces are linked.

## Validation, review and final baseline

Validation checks ownership, exact artifact snapshots/versions, authoritative edge endpoints/provenance, duplicates, hierarchy, layout references and source fingerprint. VALID means consistency with source records only. Validation results and reviews are append-only.

Workflow: generate → inspect/arrange → validate → explicit presentation review → validate references and approve diagram baseline. The latest presentation review must approve the exact revision. Exceptions require ACCEPT_WITH_EXCEPTIONS and rationale. Failed or missing verification cannot be cleared by approval.

Finalization requires five current diagram types with explicit baseline approvals. It stores frozen diagrams, source assessment, baseline context, review history, unresolved issues, exception rationale and actor. Final versions are monotonic, immutable snapshots. Upstream context changes project them as STALE; earlier final versions remain historical. Handoff readiness is READY_FOR_SCHEMATIC_DEVELOPMENT or READY_WITH_EXCEPTIONS only after approval; unapproved context remains REVIEW_REQUIRED/BLOCKED. No production readiness assertion is made.

## Package and exports

Diagram downloads: SVG, PNG, JSON and CSV. SVG is generated from escaped text with no external resources or imported HTML/SVG. PNG uses resvg, system fonts and configurable scale 0.25–4; 32 megapixels is the allocation limit. Large diagrams should use SVG or a focused presentation. JSON retains the full schema-versioned presentation and source records. CSV quotes/escapes values and neutralizes formula prefixes.

The server PDF uses pdf-writer, controlled typography, document control, section headings, source summaries, approvals, action register, page numbers and landscape diagram sheets. Diagram sheets use fixed readable scale, overlapping windows and complete-node rendering rather than shrinking large layouts. Cross-sheet relationship continuations are listed; SVG preserves the continuous full diagram. Nodes wider than 850 or taller than 500 layout units require resizing or SVG export. Complete machine-readable parameters live in architecture.json. The current core-font PDF converts unsupported Unicode to `?`; full Unicode remains in JSON/SVG. Remote manufacturer documents are indexed, not downloaded into the package.

ZIP contains manifest.json; reports/engineering_architecture.pdf; diagrams for all five required types; data/architecture.json and selected_components, functional_allocations, interfaces, power_rails, verification_summary, requirements_traceability, open_engineering_items CSVs; evidence/evidence_index.json; approvals/approval_summary.json. Empty CSV sections contain headers, never fictional placeholder artifacts. The manifest lists SHA256 of every included payload (the manifest does not recursively hash itself), source context, settings, software version, timestamp and limitations.

Package generation is a bounded background job: QUEUED → RUNNING → COMPLETED / FAILED / CANCELLED. One rendering job per application instance; 45-second package timeout and 30-second direct rendering timeout. Status is polled by the UI. Cancellation prevents publication of completed files; a CPU rendering task may finish in the background. Interrupted jobs become FAILED on restart. Artifacts are persisted as SQLite BLOBs with SHA256; downloads serve the original bytes, not regenerated current data. No incomplete package is downloadable.

## Database

Migration 0012 creates system_diagrams, diagram_review_records, diagram_validation_results, final_architecture_baselines, engineering_design_packages, engineering_package_artifacts and engineering_export_records. All references are project scoped with foreign keys. Diagram snapshots include separately typed presentation layout data; upstream repositories remain authoritative.

## API

All routes are under `/api/projects/{project_id}`:

- GET diagrams; POST diagrams/generate
- GET diagrams/{id}; GET diagrams/{id}/history
- PATCH diagrams/{id}/layout; POST diagrams/{id}/auto-layout
- POST diagrams/{id}/validate; POST diagrams/{id}/review; POST diagrams/{id}/approve
- POST diagrams/{id}/presentation-ai
- GET diagrams/{id}/export?format=svg|png|json|csv&revision=N&scale=1
- POST architecture/finalize; GET architecture/final-baseline
- POST engineering-package/generate; GET engineering-package
- GET engineering-package/{id}; POST engineering-package/{id}/cancel
- GET engineering-package/{id}/download?format=pdf|zip|json

Mutations use `{actor, expected_fingerprint, expected_revision, input}`. New diagram generation uses null revision; regeneration/edit/review requires the exact current revision. Review/final input: `{decision,rationale,acknowledge_boundaries}`. Generate input: `{diagram_type,diagram_id}`. Layout input is the closed Layout schema. Auto-layout input is the mode string. Source/review/revision conflicts reject without changing source data.

## AI and security

AI presentation assistance uses the existing structured-provider abstraction and a closed schema. Groups/labels may reference only the actual diagram IDs supplied in context; all IDs and schema are checked in Rust. Suggestions are returned as advisory and never applied, approved or used to create engineering facts. Provider timeout, malformed responses and invalid references fail explicitly. No paid provider calls are required by tests.

The existing application is local, single-user and unauthenticated. Reviewer labels explicitly say LOCAL_UNAUTHENTICATED. Existing loopback Host, allowed Origin and X-PCB-Client controls apply to all routes and downloads. Project IDs scope every lookup/write; arbitrary paths and external file reads are not accepted. This does not add multi-user ownership or permission roles. Do not expose this local API as a hosted multi-tenant service.

## Run and test

Normal backend:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool"
cargo run -p pcb-server --locked
```

Frontend in another terminal:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
./run-local.sh
```

Select a saved project and System Diagram. Approve the preceding source baselines before diagram/final approval. Use the URL printed by Vite.

Disposable synthetic test API (no user database modified):

```sh
PCB_DIAGRAM_FIXTURE=1 cargo test -p pcb-server --test traceability serve_diagram_fixture --locked -- --ignored --nocapture
```

Then `VITE_API_BASE_URL=http://127.0.0.1:3142 ./run-local.sh` in frontend. The test prints the synthetic project UUID. Unknown engineering outcomes are intentional. Stop the fixture with Ctrl+C; its database is in memory.

Validation: cargo fmt --all --check; cargo check --workspace --locked; cargo clippy --workspace --all-targets --all-features --locked -- -D warnings; cargo test --workspace --locked. Frontend: npm run lint, npm test, npm run build, npm run format:check (or bundled Node commands documented in the implementation report).

## Acceptance limits

Synthetic source/API and React tests are not a verified wearable or high-speed DAQ design. Native browser pointer/zoom/download acceptance and complete real-part wearable/DAQ M2–M11 fixture acceptance remain required before declaring the full milestone done. Advanced group/routing editing currently uses validated JSON; dedicated visual group editing and specialized RF/clock/reset glyphs remain improvements. The report is a deterministic source summary, not a manufacturing document. The application does not create schematics, routes, PCB layouts or Gerbers.
