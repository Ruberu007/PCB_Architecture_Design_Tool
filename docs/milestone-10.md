# Milestone 10 — Hardware Completeness

Hardware Completeness is a live section of Verification. It reads current approved M2–M8 engineering inputs and an approved M9 assessment (including retained exceptions). It never selects components, changes allocations, modifies power architecture, or changes requirement verification outcomes.

## Workflow

1. Open a saved project and approve the current functional, power, component and requirement-verification baselines.
2. Open **Verification → Hardware Completeness**, then **Run Analysis**.
3. Inspect the function inventory, findings, exact selected parts, source excerpts/locators, power mappings and M9 references. Use the separate Function Coverage, Dependencies, Power, Interfaces, RF, Manufacturer Evidence and Verification Gaps views.
4. Enter an engineer label. Confirm, reject, request evidence, defer or comment on individual findings. This local application records `LOCAL_UNAUTHENTICATED:<label>`; it does not authenticate the person.
5. Classify manufacturer dependencies using existing reviewed exact-part M3/M7 evidence. Specify mandatory, conditional, recommended, optional, reference-only or unknown obligation separately from applicability and implementation. Classifications can be edited with revision guards; authoring revisions are retained. A classification can explicitly address an existing function. Conflicting assessments remain unknown.
6. Create a resolution plan describing a function, action, options and required verification. Navigate to Component Selection, Power Architecture or Requirement Verification for actual changes. A proposal cannot mark a finding resolved. A later approved implementation retains the prior gap as IMPLEMENTED_PENDING_VERIFICATION until linked verification is satisfactory; evidence-backed closure still requires review.
7. Re-run analysis after implementation/evidence changes. Stable GAP IDs identify the same source/function across runs; review decisions remain scoped to their original run. Reviewed integrated implementations suppress corresponding missing-function findings.
8. Approve only after reviewing every finding. Each unresolved item requires explicit risk acceptance, a known risk and corrective action. Rejection requires rationale. Approval freezes the assessment and its exceptions, not a production-readiness claim.

## Architecture

`pcb-domain::completeness` contains typed functions, implementations, dependencies, findings, reviews, resolution plans, metrics, rule metadata and baselines. Its deterministic engine is independent of HTTP, AI and SQLite. Approved M5 blocks, dependencies and interface records produce an inventory; M8 selected allocations and integration dependencies describe existing implementations. Optional blocks are excluded from required-function coverage. Conditional applicability stays unknown until evidence establishes it.

M6 load/rail mappings are reused for supply investigations; numerical voltage, transient/current, budget and runtime verification remains in M6/M9. M9 non-pass results become investigations, with separate guidance for physical/certification evidence. They never automatically become missing-component claims.

CAN, Ethernet, USB, I2C, high-speed digital, RF, analog, clock, reset and programming/debug interface records produce topology-specific investigations. A protocol name establishes a review topic, not proof that a separate transceiver, PHY, crystal, filter, antenna or connector is required. Supporting clock/reset/programming, power, RF, analog and protection functions can be classified against exact manufacturer evidence. Integrated functions and external-system implementations are supported.

The manufacturer helper scans currently reviewed, exact-part manufacturer parameter excerpts for supporting-circuit language. These derived candidates retain the existing evidence ID and remain UNKNOWN until engineer classification; it does not interpret an entire unreviewed datasheet or invent circuit requirements. Original M3/M7 sources, hashes, revisions, excerpts and page/section locators remain the evidence store. Manufacturer-only classifications reject invented, stale, wrong-part and unreviewed evidence. A manual classification is an engineer interpretation, not a new manufacturer quotation.

Confirmed missing requires an applicable represented obligation, an explicit absent implementation and supporting evidence. A missing allocation alone remains NOT VERIFIED. Partial implementation produces a likely gap requiring review. Conflicting classifications retain their evidence and remain unknown. Repeated rules use stable function/source keys. Identical documented functions on one physical rail can share one root finding with combined impact references; unrelated category peers do not merge.

## Persistence and change impact

Migration `0010_completeness.sql` adds project-scoped runs, stable finding identities, dependency classifications and authoring revisions, append-only reviews/plans, advisory output and immutable baseline revisions. Composite foreign keys prevent linking another project's finding/run. Required functions, implementation assessments, groups, rule version, upstream baseline references and complete technical/evidence input snapshots are frozen in each run rather than duplicated into another live M8 allocation store.

Writes validate the technical fingerprint and upstream verification/review stamp inside a transaction. Finding review and approval also require the latest run. Approval checks the current review stamp. Technical changes make previous runs/findings/baselines STALE in the live projection without rewriting their frozen outcomes. New decisional review after approval invalidates that approval projection. Baseline versions retain a stable HCBASE identity.

Analysis is synchronous and commits an immutable completed report atomically. Failed requests return an error and do not publish an incomplete report. This implementation does not yet provide a queued/cancellable completeness worker. **Re-run Affected Analysis** reuses deterministic function conclusions only when frozen technical provenance is identical, and resets human review. Shared upstream changes conservatively reevaluate all rules; fine-grained cross-revision dependency reuse is deferred. Historical runs and snapshots persist.

## API

All routes use existing localhost/security middleware under `/api/projects/{project_id}/completeness`:

| Method | Route | Purpose |
| --- | --- | --- |
| GET | `workspace` | Prerequisites, functions, findings, dependencies, metrics, rule catalog, evidence, history |
| POST | `analyze` | Current immutable analysis; `expected_fingerprint`, `affected_only` |
| GET | `runs`, `runs/{id}` | Frozen report and inputs, with current stale projection |
| GET | `findings`, `findings/{id}` | Current findings and traces |
| GET | `functions`, `dependencies`, `metrics` | Inventory, classified support circuitry, separate coverage metrics |
| POST | `dependencies` | Engineer classification using existing exact-part evidence |
| PATCH | `dependencies/{id}` | Revision-guarded classification edit; prior authoring revision retained |
| POST | `findings/{id}/review` | Append human decision/comment/risk record |
| POST | `findings/{id}/resolution` | Append a proposed engineering resolution |
| POST | `analyze-ai` | Closed-schema advisory investigation, never an engineering decision |
| POST | `approve` | Freeze current run, reviews, plans and explicit exceptions |
| GET | `baseline`, `history` | Current baseline projection and historical assessment records |

Mutations wrap typed `input`, `actor`, `expected_fingerprint`; classification edits additionally require `expected_revision`. Approval requires `expected_review_stamp` and input `{run_id,rationale,acknowledged}`. References and text lengths are validated. AI uses the existing provider gate, a 30-second timeout, 96 kB context bound and a closed provider-independent schema. Invalid IDs, unrelated/stale manufacturer citations, schema errors and already implemented suggestions are rejected; repeated suggestions are deduplicated. Keys are never serialized.

## Meaning of metrics

Required functions exclude optional/not-applicable functions. Functional coverage is implemented / required functions; dependency review coverage is reviewed / findings; resolution rate is resolved / findings. Zero denominators are null, not fabricated 100%. Confirmed missing, likely missing, unknown dependencies, critical open and resolved findings remain separate counts. Accepted risk does not count as implementation or verified resolution. Stale reports retain historical numbers with an explicit STALE status.

MISSING EVIDENCE ≠ MISSING COMPONENT. MISSING FUNCTION ≠ REQUIRED NEW IC. REFERENCE DESIGN COMPONENT ≠ MANDATORY COMPONENT. INTEGRATED FUNCTION ≠ EXTERNAL COMPONENT REQUIRED. AI SUGGESTION ≠ CONFIRMED ENGINEERING GAP. RECOMMENDED COMPONENT ≠ IMPLEMENTED COMPONENT. RESOLUTION PLAN ≠ VERIFIED RESOLUTION. APPROVED COMPLETENESS REPORT ≠ PRODUCTION-READY PCB.

## Running and validation

From the repository root:

```sh
cargo run -p pcb-server --locked
```

In another terminal (this machine has an installed Node runtime but no npm on PATH):

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
./run-local.sh
```

Open `http://127.0.0.1:5173`. The default API is `http://127.0.0.1:3030`; its persistent database is `data/pcb-architect.db`. On a clean machine install Node/npm, then run `npm ci` and `npm run dev` in `frontend`.

Normal checks: `cargo fmt --all --check`, `cargo check --workspace --locked`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `cargo test --workspace --locked`; frontend `npm run lint`, `npm test -- --run`, `npm run build` (the direct installed Node equivalents are recorded in the implementation report).

An opt-in disposable synthetic fixture is available:

```sh
PCB_COMPLETENESS_FIXTURE=1 cargo test -p pcb-server --test completeness serve_completeness_fixture --locked -- --ignored --nocapture
```

It writes `/private/tmp/pcb-m10-fixture.json` and serves port 3140. Every TEST part and assumed value is synthetic, never manufacturer capability evidence. Normal tests never call paid providers. The complete real-part wearable and DAQ acceptance scenarios and native-browser visual review remain outstanding. This architecture assessment does not inspect a PCB netlist, schematic, layout, RF simulation or bench hardware. Milestone 11 is not implemented.
