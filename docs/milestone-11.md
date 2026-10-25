# Milestone 11 — Engineering Traceability

The saved-project Traceability page is now a live engineering workspace. Demo mode remains explicitly separate. Traceability reads existing M2–M10 records; it does not select components, recalculate verification/power/completeness or approve a design change.

## Operating workflow

1. Open a saved project and select **Traceability**. The graph is projected automatically; **Generate Traceability Graph** refreshes it through the same service.
2. Inspect Overview and Matrix. Every approved requirement appears, including requirements with no links. Search, filter by block/component/verification/traceability, sort, choose visible columns and paginate. Select a requirement for exact component titles/MPNs/quantities, manufacturer excerpts and locators, verification records, completeness findings, decisions and missing relationships.
3. Inspect Graph or Paths. The graph starts with a focused artifact, two hops and at most 80 nodes. React Flow provides zoom, pan, fit, node/edge selection and filters. The accessible artifact/edge list exposes the same details. Forward/backward traversal uses canonical edges in opposite directions, without inventing inverse records.
4. Open Components, Evidence, Verification and Completeness for corresponding authoritative associations. A document URL alone is not technical-claim evidence; source hash, excerpt, review and conditions remain visible.
5. Enter a local engineer label to create a proposed link or request an AI suggestion. New links are PENDING_REVIEW and contribute no current coverage until explicitly reviewed. Approve, reject or request clarification with rationale. Source-record relationships cannot be edited through this workflow.
6. For Change Impact, choose a real artifact/version and matching change type, describe the proposed change and run the dry-run. Inspect direct, transitive and potential impacts, primary/alternative relationship paths, confidence, source baselines and recommended rechecks. Recording an impact review does not approve or execute the change.
7. Review traceability issues. Correct source relationships in their original workspace, or record explicit not-applicable/risk dispositions with rationale. Accepted risks require a known risk and corrective action. A manual review cannot fabricate a resolved relationship defect.
8. Approve only after source baselines are mutually current, proposed links have been reviewed and unresolved issues have explicit dispositions. Approval freezes graph, matrix, coverage, issues and reviews in a versioned TRACEBASE assessment. It does not make engineering requirements PASS.
9. Export live projections or a chosen immutable baseline snapshot as CSV/JSON. Reports include project/baseline/context/time/fingerprint metadata and retain M9 outcomes. Historical exports remain explicitly distinct from the current live projection.

## Graph model and relationship semantics

Domain code is in `pcb-domain::traceability`; graph validation, traversal, matrix, justification, coverage and impact rules are independent of HTTP, SQLite and AI. Node IDs are project-scoped composite references `ARTIFACT_TYPE:artifact_id`; versions remain explicit fields. Existing node data is projected for inspection, not copied to a second authoritative evidence store.

Node types cover requirements, system/reference architectures, blocks, dependencies, interfaces, sources/rails/converters/loads, exact component identities, selections, allocations, decisions, manufacturer sources/evidence, verification plans/checks/results/calculations/issues and completeness findings/plans. OTHER maps actual existing technical parameters, power architectures/profiles/calculations, integration dependencies and reviewed manual test records. No fabricated IC, datasheet or physical measurement is added.

| Relationship | Canonical meaning |
| --- | --- |
| ALLOCATED_TO | Requirement → approved functional block or architecture (or represented noncomponent implementation). |
| IMPLEMENTED_BY | Functional block → component selection; supporting function → selected implementation; requirement → existing external/noncomponent implementation record. |
| DERIVED_FROM | Child artifact → actual requirement/architecture/reference origin. |
| DEPENDS_ON | Represented engineering dependency, selected identity or supporting implementation. |
| INTERFACES_WITH | Existing source block → interface → target block; signaling direction remains in interface data. |
| POWERED_BY | Component/block → existing M6 load → rail → converter → source/input rail. |
| SUPPORTED_BY_EVIDENCE | Exact artifact/claim → existing evidence record. This is not requirement satisfaction. |
| REFERENCES_SOURCE | Evidence/identity/reference → actual manufacturer document/source. |
| VERIFIED_BY | Requirement → verification plan/check, without modifying the outcome. |
| EVALUATED_BY | Artifact/check → existing verification check/calculation or M6 calculation. |
| RESULTED_IN | Plan → executed check → authoritative result → verification issue. |
| HAS_FINDING | Requirement/affected artifact → actual M10 completeness finding. |
| AFFECTS | Actual decision/finding/record → represented affected artifact. Comments and rejection actions do not become approval claims. |
| RESOLVED_BY | Finding → proposed resolution plan. This association does not assert verified resolution; source resolution status is preserved. |
| APPROVED_BY_DECISION | Artifact → an applicable explicit decision/disposition, preserving its rationale and actor. |
| SUPERSEDES | Same-type artifact supersession association; never a fabricated inverse edge. |
| RELATED_TO | Explicit advisory association with rationale. It supplies no implementation or evidence coverage. |

The registry validates allowed source/target type combinations. Domain relationships are SYSTEM_DERIVED, not newly human approved. Manual/AI links preserve their source IDs, versions, origin, review history and rationale. Same canonical source/type/target relationships from multiple authoritative records merge their provenance. Stale relationships remain diagnostic and cannot provide current coverage. Cyclic engineering dependencies are permitted; individual traversal paths are cycle-safe.

## Matrix, evidence and justification

The matrix follows scoped allocation/implementation/evidence/verification relationships. It deliberately does not fan through a shared system architecture to attach every component to every requirement. Shared check criteria do not assign another requirement's verification outcome. Physical/regulatory requirements can trace through existing noncomponent/manual implementation records instead of being forced to map to an IC. Such traceability does not upgrade unperformed tests or metadata-only evidence into physical PASS.

TRACEABLE means the required associations exist in current reviewed context. FAIL, WARNING and NOT_VERIFIED remain independent M9 values. PARTIALLY_TRACEABLE, NOT_TRACEABLE, REVIEW_REQUIRED and STALE describe association quality/currentness. Accepted traceability risk does not change a requirement's engineering result.

Component justification follows requirements, allocated functions, supporting dependencies and actual engineering decisions, including indirect support roles. It never proposes deleting an orphan component. Unlinked evidence can remain valid research material. Broken links report missing endpoints/evidence, wrong project, invalid types/self-relations or absent provenance; stale links report source-version/lifecycle mismatch. Issues are traceability defects, not duplicates of M9 failures or M10 hardware-gap findings.

Coverage reports approved requirements as the explicit denominator for functional allocation, implementation, evidence, verification association and current traceability. Current verification associations, orphan selected components, broken/stale links and open issues are separate. Empty denominators are null, never fabricated 100%.

## Consistency, caching and persistence

Projection fingerprints include current trusted source/evidence state and M2–M10 baseline, result and review records. Reads verify the context before/after projection; writes verify it in the transaction. Baselines and artifact versions are checked before link review, impact and approval. Incompatible/missing source context returns STALE or REVIEW_REQUIRED; it cannot be silently approved as a coherent new traceability baseline.

Migration `0011_traceability.sql` adds projection cache/indexes, proposed links and authoring revisions, append-only link/issue/impact reviews, dry-run results, immutable baseline versions and export audit records. Composite project keys/FKs prevent cross-project review/reference reuse. Artifact and forward/backward edge indexes cover project/type/id/source/target/relationship/review lookup. Original evidence, allocations and engineering results remain in their existing repositories.

Unchanged fingerprints reuse the cached graph. Local link/review changes reuse the unchanged authoritative graph section; unchanged nodes retain stable identities in rebuilt projections. Source-baseline changes conservatively rebuild source projection and stale affected views. The implementation still scans project source stamps to detect changes; fine-grained upstream artifact invalidation and cache retention/GC are future optimization work. Historical approved snapshots are never overwritten.

Traversal uses breadth-first simple paths, per-path visited sets, depth 1–12, at most 500 returned paths per page, offset at most 5000 and at most 20,000 examined/queued states. Partial results expose truncation and pagination. Impact traverses typed associations both ways and distinguishes possible association effects from stronger dependency effects. Alternative paths are retained. No connected artifact is automatically declared invalid.

## API

All routes are under `/api/projects/{project_id}/traceability` and use existing loopback/CORS/client-header protections. This application has local, unauthenticated engineer labels (`LOCAL_UNAUTHENTICATED:...`), not a multi-user authentication/ownership system.

| Method | Route | Function |
| --- | --- | --- |
| GET | workspace, graph, matrix, coverage, issues | Live assessment and projection. |
| GET | artifacts/{type}/{id} | Actual project-scoped artifact/version and source metadata. |
| GET | forward/{type}/{id}, backward/{type}/{id} | Bounded paths; depth/limit/offset/include_noncurrent query options. |
| POST | rebuild | Refresh/reuse current graph sections. |
| POST / PATCH | relationships, relationships/{id} | Proposed manual relationship / revision-guarded edit. |
| POST | relationships/{id}/review | Append approve/reject/clarification decision for the exact revision. |
| POST | issues/review | Review current issue, record explicit exception; cannot fabricate RESOLVED. |
| POST | impact/analyze | Persist dry-run request and explainable result. |
| GET / POST | impact/history, impact/{id}/review | Dry-run history and review record. |
| POST | analyze-ai | Focused closed-schema suggested link, always pending human review. |
| POST | approve | Versioned assessment approval with current review stamp/acknowledgment. |
| GET | baseline, history | Current baseline projection and immutable history. |
| GET | export | report=matrix/components/verification/completeness/impact/coverage, format=csv/json; optional baseline_version. |

Mutations use `{input,actor,expected_fingerprint,expected_revision?,expected_review_stamp?}`. IDs, project scope, typed endpoint pairs, versions, text bounds and evidence references are validated. AI receives only a bounded focused context, uses the existing provider semaphore and 30-second timeout, and cannot assign permanent IDs, statuses, approvals or results. The shared closed-schema validator now enforces min/max string/array lengths rather than rejecting or ignoring those constraints; unsupported schema constructs remain rejected.

CSV quotes commas/quotes/newlines and neutralizes spreadsheet formula prefixes. Export content hashes cover exact exported bytes. JSON retains typed arrays, provenance, versions and outcomes. Empty CSV reports still contain provenance metadata. XLSX was not added: the repository has no spreadsheet export infrastructure, and no heavy export dependency is needed for this milestone.

## Running and testing

From the repository root:

```sh
cargo run -p pcb-server --locked
```

In another terminal:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
./run-local.sh
```

Open `http://127.0.0.1:5173`; the default API is `http://127.0.0.1:3030`, with database `data/pcb-architect.db`. On a clean machine install Node/npm, then `npm ci` and `npm run dev` in frontend. This machine's script finds its installed Node runtime without npm on PATH.

The disposable synthetic integration fixture is opt-in:

```sh
PCB_TRACEABILITY_FIXTURE=1 cargo test -p pcb-server --test traceability serve_traceability_fixture --locked -- --ignored --nocapture
```

It serves port 3141 and writes `/private/tmp/pcb-m11-fixture.json`. Set `PCB_TRACEABILITY_TEST_API_BASE_URL=http://127.0.0.1:3141` and `PCB_TRACEABILITY_TEST_PROJECT_ID` from that file when running `frontend/src/test/traceability.integration.test.tsx` with Vitest. The test creates/reviews links, approves/exports a synthetic assessment and changes only that disposable project's component quantity to test staleness. All TEST parts/values are synthetic; no paid AI calls are required.

TRACEABILITY COVERAGE ≠ ENGINEERING CORRECTNESS. TRACEABILITY LINK ≠ VERIFIED REQUIREMENT. COMPONENT JUSTIFICATION ≠ COMPONENT COMPATIBILITY. MANUFACTURER EVIDENCE ≠ PHYSICAL TEST RESULT. IMPACT ANALYSIS ≠ APPROVED DESIGN CHANGE. ENGINEER APPROVAL ≠ ALL REQUIREMENTS PASS.

Full real-part wearable/DAQ acceptance and native-browser visual review remain pending. Existing M9/M10 acceptance limits remain visible; this milestone does not complete their real hardware verification or inspect a schematic/netlist/PCB layout. Milestone 12 was not started.
