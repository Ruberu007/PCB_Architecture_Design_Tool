# Milestone 8 — human component selection

The live selection stage uses actual reviewed Milestone 7 identities and current approved requirements/architecture/functional/power baselines. The earlier M7 report still lists conservative mapping limitations; selection preserves those unknowns. This stage adds engineering decisions and functional allocation, not full requirement verification, schematic completion or a production BOM. Milestone 9 is not implemented.

Run in two terminals:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool"
cargo run -p pcb-server --locked
```

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
./run-local.sh
```

Open `http://127.0.0.1:5173/#/component-selection`. The fallback launcher works with installed dependencies and the local Node runtime when npm is absent. A clean checkout still needs Node/npm and `npm ci` once.

## Engineering workflow

1. In Components, review exact identities and specifications, evaluate current candidates and record a candidate baseline. Selection is gated by a current CBASE, FBASE, PBASE and selected system architecture. Historical data remains inspectable when those prerequisites change.
2. Compare candidates using the shared M7 identity/parameter/evaluation records. Every independent failure, warning and missing specification remains visible. Procurement values stay UNKNOWN.
3. Select a reviewed exact component with quantity, role, origin, rationale, optional physical reference designators and an explicit local engineer label. Select SELECTED deliberately; proposed and under-review records do not count as physical implementations. Unknown compatibility requires explicit acknowledgment. AI recommendation acceptance remains a separate explicit human action and must reference a current recommendation.
4. Allocate the selection to approved blocks. One selection may map to several blocks; several selections may map to one block. Implemented allocations require reviewed capability evidence. Quantity alone does not establish channel coverage. Physical instances have stable selection/ordinal IDs and optional reference designators. They are counted once per selection, independently of allocation count.
5. Record alternatives and engineering decisions. An alternative is not physically counted or automatically substituted. Unknown pinout remains NOT_VERIFIED. DROP_IN_CANDIDATE requires reviewed matching evidence for both devices across pinout, package, supplies, interfaces, performance, thermal, external-component and firmware constraints; approval never guarantees interchangeability.
6. Review integration requirements derived from actual approved functional edges/interfaces and power mapping. A review is scoped to the exact requirement key, so reviewing UART cannot satisfy a separate SPI link. SATISFIED/NOT_APPLICABLE requires reviewed evidence and an actual implementation allocation or a justified integrated implementation. Additional unresolved engineer dependencies also block approval. No supporting ICs or passives are selected automatically.
7. Inspect power impacts. Supply failures are CONFLICT; reviewed quantity-scaled current differences request review; missing mode/domain/startup/current applicability stays NOT_VERIFIED. A shared functional load across several components cannot establish NO_CHANGE without explicit split assumptions. Current comparisons require exact mode and supply-domain mapping to the approved load. Proposed updates remain suggestions; M6 records and baselines are never changed.
8. Validate. The deterministic engine checks identities, quantity, allocation references/revisions, current M7 compatibility, missing block implementations, duplicates, lifecycle, procurement uncertainty, integration, alternatives and power impact. Functional IMPLEMENTED is an evidence-supported engineer allocation, not complete schematic verification. A missing required function remains a blocking issue.
9. Resolve underlying inputs or record a controlled exception. Exceptions preserve the issue key, failed requirements, component, technical justification, risk, corrective action, local actor and time. Mandatory failures without requirement references cannot be waived. Identity, duplicate, stale-prerequisite and stale-reference errors are not waivable. Issue review alone cannot clear a deterministic issue. Use exception type `BLOCK_NOT_APPLICABLE` only for an explicitly justified block disposition; original missing-implementation issues remain in the audit.
10. Run validation again and explicitly approve. The dialog requires rationale, actor and acknowledgment of selections, completeness, failures, impacts, dependencies and exceptions. Exact input fingerprint and successful current validation are checked inside a database transaction. Approval with unresolved but controlled issues is APPROVED_WITH_EXCEPTIONS. This does not turn FAIL into PASS.
11. Inspect baseline history. A stable COMPBASE ID has incrementing immutable versions. Frozen per-entity selections, allocations, alternatives, decisions, dependencies, exceptions, identity/source/parameter/evaluation snapshots and validation preserve the original review. Quantity edits or other input changes make the latest baseline STALE. Replacements create a new selection, supersede the old one and preserve its history; allocations are not silently reassigned.

The actor marker is `LOCAL_UNAUTHENTICATED:<engineer label>` because the application has no authenticated engineer identity. It is an audit label, not a cryptographic signature.

## Implementation and persistence

`pcb-domain::selection` provides typed records, vocabularies, physical instances and a deterministic engine independent of HTTP/AI. `pcb-server::selection` provides workspace assembly, typed record services, replacement, append-only decisions/audit, guarded AI advice, validation and transactional approval. The React workbench uses the existing API client, abortable project-scoped loading, common panels/dialogs and existing M7 comparison/provenance data.

Migration `0008_selection.sql` adds normalized selections, allocation links, alternatives, decisions, integration reviews, exceptions, issue reviews, validations, baseline headers/revisions/items, audit events and advisory AI reviews. Foreign keys scope identities/blocks/selections/baselines to each project. Every frozen baseline entity is a separate typed item; the complete architecture is not stored as one unstructured document.

Upstream stamps include the M7 input fingerprint, reviewed candidate baseline records and compatibility evaluations. Technical stamps additionally include the rule version, selections, allocations, alternatives and dependency reviews. Controlled exceptions attach to the exact technical stamp. Output validations, baseline history and AI advice do not stale their own inputs. Revisions and full fingerprints are rechecked in the write transaction.

## API

All routes are project-scoped under `/api/projects/{project_id}`. The existing local origin/request policy applies.

| Method | Path | Purpose |
|---|---|---|
| GET | `/component-selection/workspace` | Complete live stage, records, current validation, baselines |
| GET | `/component-selections` | Selection register |
| POST | `/component-selection/records/{kind}` | Create a typed record |
| PATCH / DELETE | `/component-selection/records/{kind}/{id}` | Revision-checked update / audited soft removal |
| POST | `/component-selection/replace/{selection_id}` | Explicit replacement and supersession |
| POST | `/component-selection/validate` | Persist deterministic validation |
| GET | `/component-selection/issues` | Current detected issues and retained exceptions |
| GET | `/component-selection/completeness` | Per-block implementation status |
| GET | `/component-selection/power-impact` | Current power assessments |
| POST | `/component-selection/approve` | Transactional human baseline approval |
| GET | `/component-selection/baseline` | Latest revision, including stale status |
| GET | `/component-selection/history` | Append-only engineering audit |
| POST | `/component-selection/review-ai` | Advisory structured review of an existing selection |

Record kinds are `selections`, `allocations`, `decisions`, `alternatives`, `dependencies`, `exceptions`, `issue-reviews`. A mutation envelope contains `input` (the closed typed model), `expected_revision` (null for creation), `expected_fingerprint` and `actor`. Decisions/exceptions/issue reviews are append-only; new decisions preserve prior rationale. Lists and individual records are also available in the workspace, avoiding duplicate read APIs.

AI uses the existing configured provider, shared gate, closed `selection-review-v1.json` schema, bounded context and timeout. Rust rejects unknown selection/evidence IDs and any additional approval/selection fields. Advisory output cannot mutate selections, deterministic checks, decisions or M6 data. Automated tests use mocks and no paid requests.

## Testing and disposable workflow

Run `cargo fmt --all -- --check`, `cargo check --workspace --all-targets --locked`, strict all-target/all-feature Clippy and `cargo test --workspace --locked`. Frontend checks use existing lint, Vitest, TypeScript and Vite commands. On this machine their installed CLI scripts can be run with the cached Node runtime when npm is unavailable.

For genuine retrieved candidates, first use [milestone7_smoke and its live retrieval check](milestone-7.md), review candidates and record their CBASE. Stop that fixture server, preserve its printed temporary database path, then run:

```sh
PCB_SELECTION_SMOKE_DATABASE=/private/tmp/pcb-m7-smoke-<printed-id>.db \
  cargo run -p pcb-server --example milestone8_smoke --locked
# frontend:
VITE_API_BASE_URL=http://127.0.0.1:3138 ./run-local.sh
```

The M8 fixture refuses non-fixture project labels and other database paths. It seeds no component facts or selections and has no paid AI configuration. The optional frontend test sets `PCB_SELECTION_TEST_API_BASE_URL=http://127.0.0.1:3138` and runs `vitest run src/test/selection.integration.test.tsx`. It deliberately mutates only these synthetic planning projects: chooses their actual retrieved candidate, partially allocates it, records explicit software-test exceptions, approves/reloads and changes quantity to demonstrate staleness. It does not assert suitability or full wearable/DAQ component coverage.

## Boundaries and verification status

- AI RECOMMENDED ≠ ENGINEER SELECTED.
- SELECTED COMPONENT ≠ ELECTRICALLY VERIFIED COMPONENT.
- FUNCTIONAL ALLOCATION ≠ COMPLETE SCHEMATIC IMPLEMENTATION.
- APPROVED ALTERNATIVE ≠ GUARANTEED DROP-IN REPLACEMENT.
- ENGINEERING EXCEPTION ≠ VERIFICATION PASS.
- APPROVED COMPONENT BASELINE ≠ PRODUCTION-READY BOM.

The workbench supports explicit reviewed integration and generic M7 compatibility results. Automatic schematic pin assignment, detailed timing/thermal/RF-layout verification, inferred channel aggregation, full requirement verification, production BOM and Milestone 9 are outside this stage. M7's unresolved requirement/peer-pin/family-datasheet mappings remain unknown and cannot be silently promoted by selection.

Native-browser visual/responsive/keyboard verification is pending because browser inventory exposes no browser connector. React/jsdom real-API tests are separate evidence and do not establish native visual quality. The full six-device wearable and eight-function DAQ walkthroughs have not been established with real candidates for every block; the genuine-data smoke covers the available GNSS and ADC records with explicit unresolved exceptions. See the [34-point report](milestone-8-report.md).
