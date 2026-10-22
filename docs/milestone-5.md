# Milestone 5 — required functional blocks

Milestone 5 extends the existing Axum/SQLx, typed Rust domain and React application. It consumes a **current explicit Milestone 4 selection**, approved Milestone 2 requirements and current approved Milestone 3 evidence. It does not select physical components, assign component MPNs, calculate a power architecture or implement Milestone 6.

The engineering boundaries remain explicit:

- FUNCTIONAL BLOCK ≠ PHYSICAL COMPONENT.
- AI SUGGESTED ≠ ENGINEER APPROVED.
- REQUIREMENT ALLOCATED ≠ REQUIREMENT VERIFIED.
- FUNCTIONAL INTERFACE ≠ ELECTRICALLY VERIFIED CONNECTION.
- APPROVED FUNCTIONAL ARCHITECTURE ≠ VERIFIED SCHEMATIC.

## Architecture and service boundaries

`pcb-domain::functional` owns strongly typed block, dependency, interface, allocation, issue and baseline models; enum vocabularies; bounded input validation; hierarchy validation; dependency direction/cycle rules; interface uniqueness; and contextual support patterns.

`pcb-server::functional::service` separates FunctionalBlockService, FunctionalDecompositionService, BlockDependencyService, InterfaceService, RequirementAllocationService, FunctionalValidationService and FunctionalBaselineService. The validation service also derives missing allocations and conditional supporting-function investigations. Business rules stay outside Axum handlers. `functional::store` loads normalized records and immutable snapshots, archives revisions, checks fingerprints and reuses the existing project ID counters. `functional::ai` supplies the dedicated structured decomposition prompt/schema using the existing provider abstraction.

The Milestone 4 selected system, its capabilities, approved requirements and relevant evidence remain the sources of functional intent. Functional mutations never modify the selected architecture, requirements, evidence approval or engineering verification. Missing or stale selection permits historical read access but blocks graph changes, generation, validation and baseline approval.

## Domain model

Each functional block has a stable backend-assigned project BLOCK ID, selected architecture/selection IDs, name, description, category, multiple conceptual roles, necessity, integration representation/host, parent, reason, requirement/evidence/capability links, assumptions, limitations, origin, review status, revision and timestamps. `original` retains its original typed proposal and source links. Edits retain ID and origin, archive prior content and reset review to DRAFT. Approval does not change NOT_VERIFIED engineering status.

Categories include processing, cellular, GNSS, BLE, Wi-Fi, RF, power, battery, charging, protection, interface, sensors, storage, security, clock, reset, debug, user interface, actuator, analog, digital, isolation, communication, mechanical interface and other. A roles array supports primary, supporting, interface, protection and infrastructure functions without forcing a single conceptual role.

Necessity is REQUIRED, CONDITIONALLY_REQUIRED or OPTIONAL. Origin is REQUIREMENT_DERIVED, ARCHITECTURE_DERIVED, EVIDENCE_DERIVED, AI_SUGGESTED or ENGINEER_ADDED. Review is DRAFT, PENDING_REVIEW, APPROVED, REJECTED, NEEDS_CLARIFICATION or SUPERSEDED. Integration is INTEGRATED, EXTERNAL or UNDECIDED, with an optional integration host. None of these axes implies the others.

Blocks can be flat or hierarchical. Parent/integration hosts must exist within the active selected graph; self-reference, mixed project/selection scope and cycles are rejected. Rejected/superseded nodes do not count as active hosts. Draft deletion is soft, archives the record and never renumbers IDs. Connected/parent records must be explicitly dealt with before deletion. Reviewed records are rejected rather than deleted.

## Decomposition and contextual supporting functions

Two explicit actions are available:

1. **Derive from approved requirements** creates pending project-specific functional responsibility drafts for requirements not already allocated to active blocks. It preserves selected capability/evidence links where relevant and never invents graph connections.
2. **AI functional decomposition** requests structured block, dependency, interface, allocation, missing-function, assumption and risk suggestions for the selected architecture. Every returned entity is validated before any transaction commits.

Both paths state why each proposed function exists. AI blocks need a current approved requirement, selected capability, approved evidence or justified parent relationship, plus a reason. Standalone engineer-added concepts require an explicit reason even when they have no direct requirement link. Unsupported mechanical, regulatory or runtime responsibilities can remain category OTHER or abstract responsibility blocks: allocation must not be interpreted as solving the underlying engineering problem.

A small rule library generates **investigation issues**, not a universal mandatory block list:

| Contextual function | Potential supporting investigations |
| --- | --- |
| Cellular | Subscriber identity/SIM, RF/antenna, supply |
| GNSS | RF/antenna, host communication, supply |
| Processing | Clock, reset/startup, programming/debug, supply |
| Charging | Input interface and input/battery protection |

These category-level rules are preliminary prompts. They do not assert that a manufacturer requires a separate circuit or external IC. A support function represented as an integrated child/host relationship or linked supporting block suppresses that category's missing-support prompt. Engineers must decide whether it is integrated, external, unnecessary or still unknown. Actual manufacturer-specific obligations require inspection of linked approved source evidence.

**Add suggested block** opens a reasoned engineer draft for review; it never silently creates or approves a function. Review issue supports investigation, accepted risk and not-applicable rationale. Deterministic issues cannot be marked resolved while their underlying rule condition still holds. AI-reported missing functions/risks retain AI origin and can be explicitly reviewed when their interpretation changes.

## Dependencies

A dependency has a stable DEP ID, source/target, type, necessity, reason, evidence, origin, review status and revision. Supported types are REQUIRES, SUPPLIES, CONTROLS, COMMUNICATES_WITH, CLOCKS, RESETS, PROTECTS, MEASURES and OTHER. Dependency endpoints are active blocks in the current selected graph. Missing/self/cross-project endpoints and duplicate directed type/pairs are rejected.

Cycle checks normalize prerequisite direction: REQUIRES points consumer→provider; SUPPLIES, CLOCKS and RESETS are reversed to that canonical direction. Therefore `A REQUIRES B` plus `B SUPPLIES A` describes one prerequisite rather than a false cycle. Genuine cycles in this prerequisite graph are rejected. Communication/control/protection/measurement/other relationships are not added to that acyclic prerequisite graph; legitimate bidirectional communication is allowed. These are logical rules, not an electrical simulator.

Engineers can add/edit and approve/reject dependencies. Changes reset pending review and retain original origin and prior revision snapshots.

## Interfaces and unknown parameters

Interfaces have stable IF IDs, source/target blocks, interface type, direction relative to the source, description, typed parameter records, assumptions, evidence, origin, review and revision. Types cover UART, SPI, I2C, USB, CAN/CAN-FD, Ethernet, GPIO, PWM, ADC/DAC, I2S, SDIO, PCIe, LVDS, RF, analog/digital, power, clock/reset, SWD/JTAG and other. Direction is INPUT, OUTPUT, BIDIRECTIONAL or UNSPECIFIED.

A parameter has a name, optional value, optional unit and evidence IDs. Null values are UNKNOWN. Empty/unassessed parameters, OTHER interface type and UNSPECIFIED direction produce unresolved-interface issues. Approving conceptual interface intent never fills unknown fields or verifies compatibility. Opposing logical communication with a one-way interface produces a direction-clarification issue; human interpretation remains necessary.

Duplicate interfaces are rejected for the same unordered endpoint pair/type, including reversed duplicates. Distinct channels of the same type between the same pair currently need a refined future channel model; they must not be disguised as different electrical standards.

AI parameter values are deliberately restricted to null. Engineers may enter sourced or explicitly declared values through the inspector; these remain unverified declarations, with evidence links where available. No voltage/current compatibility, pin mapping, protocol negotiation, impedance matching, speed conversion or electrical calculation is implemented.

## Requirement allocation

Requirement↔block mappings are normalized many-to-many records with stable ALLOC IDs, explicit reason, partial flag, evidence, origin, review and revision. Block source links are maintained separately from allocation review status so rejection does not erase provenance. Approving/rejecting a block explicitly applies the same review to its listed allocations; the UI explains this action.

The functional allocation matrix includes only current approved requirements and active blocks:

| Condition | Allocation status |
| --- | --- |
| No active allocation | NOT_ALLOCATED |
| Allocation/block not approved, or selected architecture stale | NEEDS_REVIEW |
| All approved contributing allocations marked partial | PARTIALLY_ALLOCATED |
| At least one approved full allocation to an approved block | ALLOCATED |

Multiple partial declarations do not automatically add up to a complete responsibility. A direct allocation edit resets its block to draft; wording edits preserve existing partial flags. Unreviewed, rejected or superseded blocks cannot establish approved coverage. No allocation changes a requirement's verification state. Mandatory allocation gaps remain critical findings until adequately reviewed or explicitly retained as an acknowledged planning exception.

## Evidence and provenance

Evidence IDs must exist in the project, be current approved authoritative research, retain approved/retrieved matching source hashes, and link to current approved requirement revisions. Block evidence must relate to a mapped requirement when requirement links are supplied. Allocation evidence is narrowed to its exact requirement. Dependency/interface evidence relates to endpoint responsibilities. Capability IDs must belong to the selected architecture snapshot.

Block details expose reason, origin/review, integration/parent, requirements/capabilities, source quotations/locators, dependencies/interfaces, assumptions, limitations and known issues. External source links allow only HTTP(S). Unapproved/stale evidence cannot silently count as manufacturer proof. Original block proposals and prior edits remain stored. Decomposition runs retain provider/model, assumptions, missing functions and risks. AI suggestions never change approvals or final selection.

## AI contract and security

The dedicated `functional-v1` prompt treats manufacturer excerpts and project text as untrusted data. The closed `functional-decomposition-v1.json` schema uses the repository's existing supported schema dialect. Rust then enforces graph, size, text, enum and project relationship constraints; arbitrary output JSON is not stored as the live architecture.

New blocks use temporary local keys. Rust reserves permanent BLOCK IDs inside a transaction, resolves existing/local references, validates the complete translated graph, inserts parents/hosts before children and commits only after all relationships succeed. Failed output consumes no IDs. Unknown evidence/requirements/blocks, fabricated approval/MPN fields, invalid hierarchy, empty results and unsupported electrical parameters fail without partial saves. AI cannot overwrite an existing allocation decision. A proposed new allocation affecting an existing block resets that block for review and records the proposal origin.

Generation uses `AiProvider::structured`, existing adapter strict-schema/JSON-object modes, the shared single analysis slot, one provider call, a 30-second deadline, a 96,000-byte prompt budget and bounded graph/note counts. Existing provider error redaction and response limits remain. Unsupported capability, malformed/empty output, provider timeout/authentication/upstream failures are controlled errors. Normal tests use mocks and no paid credentials.

Existing loopback/host/origin/client-marker protections remain. Project ownership means existing local project scoping, not newly invented multi-user authentication. Composite project foreign keys and service checks prevent cross-project relationships. Actor is explicitly LOCAL_ENGINEER in this single-user application. API keys remain backend memory only and never enter functional tables, prompts or returned configuration secrets.

## Validation, review and baseline

Validation derives allocation gaps, missing conditional support, unreviewed required functions/relationships, invalid hierarchy/endpoints/cycles, duplicate interfaces, unresolved type/direction/parameters and direction ambiguity. Issues have stable deterministic FI hashes, category, severity, description, related blocks/requirements/evidence, origin, state and review rationale. Severity is CRITICAL/HIGH/MEDIUM/LOW/INFO; state is OPEN/UNDER_REVIEW/RESOLVED/ACCEPTED_RISK/NOT_APPLICABLE.

`Validate functional architecture` appends an FVAL snapshot of current issues and allocations with its dependency fingerprint. This never approves records. Engineers independently review blocks, dependencies, interfaces and allocations and can accept risk/request investigation through the issue review panel.

Baseline approval requires:

- A current explicitly selected architecture and current validation fingerprint.
- A nonempty rationale and at least one approved block.
- No invalid graph references, hierarchy or prohibited cycles; these cannot be waived.
- Approved parent/integration hosts for every included approved child.
- Explicit acknowledgment when any assumptions, issues, pending records, mandatory gaps or unresolved interfaces remain.

Permitted unresolved functional planning gaps can remain critical after acknowledgment; no PASS or technical verification is implied. The confirmation dialog states the counts and preserves rationale. The baseline contains approved blocks, approved endpoint-contained dependencies/interfaces, approved allocations, selected architecture/selection ID, original requirement/evidence revisions, known issues/assumptions, timestamp, actor and acknowledgment. Frozen records are stored individually under the baseline, not as a single live graph blob. New approvals supersede earlier baselines without overwriting history.

Fingerprints combine M4 requirements/research/architecture inputs and selection records with functional entity/review/decomposition revisions. Validation and baseline output records are excluded so approving a baseline does not invalidate itself. Upstream changes or functional edits make prior baselines STALE_REVIEW_REQUIRED on read. `GET baseline` returns null when there is no current approved baseline. Historical graphs/baselines remain inspectable; a new selected-architecture version scopes a new working graph rather than silently moving old records.

Invalidation is conservative across the project. A changed requirement or stale selection marks functional records for review; active matrix allocations require renewed review. This can invalidate more records than a minimal dependency-specific algorithm would. The UI loads/refetches on navigation, actions and manual refresh; no external-change push notifications are implemented.

## Database

Migration `0005_functional.sql` adds relational functional blocks, source requirement/evidence links, allocations/evidence, dependencies/evidence, interfaces/evidence, issue reviews, decomposition runs, validation snapshots, revisions, baselines and per-entity frozen baseline records. Project/selection/block/requirement/evidence foreign keys enforce scope. JSON is limited to bounded leaf lists/parameters, original/revision payloads and immutable audit snapshots. The live system is not one giant JSON architecture blob.

The existing shared counter allocator now accepts a SQLite connection within the caller's transaction, allowing reuse across research, comparison and functional services. Existing M1–4 tests remain and pass. Stable IDs include BLOCK, DEP, IF, ALLOC, FGEN, FVAL and FBASE. Startup applies SQLx migrations automatically.

## APIs

All routes start with `/api/projects/{project_uuid}`. Typed DTOs reject unknown fields. Entity mutations/reviews use expected revisions; validation/baseline approval also checks current fingerprints transactionally.

| Method | Path | Purpose / body |
| --- | --- | --- |
| GET | `/functional-workspace` | Selected baseline, graph, allocations, issues, current research and histories |
| GET / POST | `/functional-blocks` | List / typed BlockInput; server ID |
| GET / PATCH / DELETE | `/functional-blocks/{block}` | Detail / `{input,expected_revision}` / `{expected_revision}` draft soft deletion |
| POST | `/functional-blocks/derive` | Project-specific requirement-derived drafts, no AI |
| POST | `/functional-blocks/generate` | Validated structured AI decomposition |
| POST | `/functional-blocks/{block}/approve` | `{expected_revision}` human review |
| POST | `/functional-blocks/{block}/reject` | `{expected_revision}` human review |
| POST | `/functional-blocks/{block}/review` | `{expected_revision,status}` including clarification |
| GET | `/functional-blocks/{block}/history` | Archived prior content |
| GET / POST | `/functional-dependencies` | List / typed DependencyInput |
| PATCH | `/functional-dependencies/{dependency}` | `{input,expected_revision}` |
| POST | `/functional-dependencies/{dependency}/review` | `{expected_revision,status}` |
| GET / POST | `/functional-interfaces` | List / typed InterfaceInput |
| PATCH | `/functional-interfaces/{interface}` | `{input,expected_revision}` |
| POST | `/functional-interfaces/{interface}/review` | `{expected_revision,status}` |
| GET / PUT | `/functional-allocations` | Matrix + records / `{block_id,requirement_id,reason,partial,evidence_ids}` |
| POST | `/functional-allocations/{allocation}/review` | `{expected_revision,status}` |
| GET | `/functional-issues` | Current findings with review states |
| POST | `/functional-issues/{issue}/review` | `{status,rationale}` |
| POST | `/functional-architecture/validate` | Append current FVAL run |
| POST | `/functional-architecture/approve` | `{expected_fingerprint,rationale,acknowledged}` |
| GET | `/functional-architecture/baseline` | Current baseline or null |

BlockInput includes name/description/category/roles/necessity/integration/integrated_into/parent_block_id/reason/requirement_ids/evidence_ids/capability_ids/assumptions/limitations. Permanent IDs, origin and approval are never accepted from AI or create DTOs. The frontend transport strips read-only record metadata before edit requests.

## Frontend and React Flow

FunctionalBlocksPage now chooses a live project-keyed FunctionalWorkbench or the separately preserved DemoFunctionalBlocksPage. Typed transport and abort-aware hook prevent old-project graphs from appearing after switches. Busy, empty, error/retry, missing/stale selection, draft/review/current baseline and historical states are explicit.

Tabs expose overview/assumptions, live diagram, searchable/filterable block table, dependencies, interfaces, approved requirement allocation, missing functions, engineering issues, human review/validation and baseline history. Inspectors support human editing and source evidence inspection. Diagram nodes show backend IDs, function/category, review and necessity. Only stored dependencies/interfaces/parent relationships produce edges. Users can zoom, pan, fit, select nodes/edges and independently hide interfaces/dependencies. Dragged coordinates are presentation state; all engineering edits persist through APIs. Rejected nodes/relationships are excluded from the active diagram but remain in the register/history.

Dashboard uses real functional counts/status, allocation coverage, missing functions and unresolved critical issues, and advances its displayed current stage to functional architecture when records exist. Later power/component/verification pages remain separate demonstrations.

## Run locally

For this workspace, including the user's terminal without npm, start the backend:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool"
cargo run -p pcb-server
```

In a second terminal:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
./run-local.sh
```

Open `http://127.0.0.1:5173`, select a project with an approved baseline and current M4 selection, then Functional Blocks. Default API port is3030; normal data remains in `data/pcb-architect.db`. `run-local.sh` uses Node on PATH or the installed Codex Node runtime with the existing local dependencies. It does not download packages. On a clean machine, install Node/npm and run `npm ci` in frontend first; standard `npm run dev` remains supported.

For a reproducible isolated synthetic walkthrough:

```sh
# Repository root; separate temporary SQLite database, local mock AI, seeded synthetic selection.
cargo run -p pcb-server --example milestone5_smoke
```

Second terminal:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
VITE_API_BASE_URL=http://127.0.0.1:3137 ./run-local.sh
```

The example prints its disposable database/project IDs and serves port3137. Select **Wearable Panic Button — SYNTHETIC TEST**. Its manufacturer-shaped sources, approval/selection seed and AI are explicitly software fixtures, not actual manufacturer proof or a real engineer's product approval. Normal application data is untouched. Stop both terminals with Ctrl+C; the temporary database remains inspectable. The existing milestone4_smoke example retains its original M4 mode through a shared fixture module.

AI actions in normal projects send approved project context to the configured provider and may incur charges. Manual creation, deterministic derivation, validation and human review need no AI credentials. Desktop remains `npm run desktop:dev` from frontend, with a normal Node/npm installation and standalone3030 backend stopped.

## Validation and limits

Checks: `cargo fmt --all -- --check`, `cargo check --workspace --locked`, strict all-target/all-feature Clippy, full workspace tests, frontend ESLint/TypeScript/Vitest/Vite build, and desktop cargo check. Six new domain tests, seven API/mock-AI/persistence tests and six frontend tests cover the functional workflow. Existing M4 research fixtures were extracted into shared test support; no assertions were removed. Standard frontend tests use the existing single-worker configuration. Two opt-in real-API UI tests additionally exercise credentials/project capture with a local provider, no paid calls.

Browser validation used the synthetic wearable fixture: generated six pending functions; inspected the actual graph; edited processing while retaining AI origin; approved five primary functions; rejected one AI support suggestion; reviewed dependency/interface with UNKNOWN logic level; explicitly added and approved charging with linked synthetic evidence; verified five of seven allocated requirements; validated and approved six blocks with acknowledged USA/runtime/support/interface gaps; reloaded baseline; edited runtime and observed stale state; switched to a second saved project with an empty graph. Screenshots are in `docs/images/milestone-5-*.png`. These checks validate software behavior, not wearable product feasibility.

Limits: category-level supporting patterns and AI text still require engineering interpretation; manufacturer-specific support obligations are not universally inferred. No physical simulation, voltage/current compatibility, component MPN selection, detailed power architecture, electrical verification, unit conversion, multi-channel same-type interface identity, multi-user authenticated approval or long-history pagination is implemented. AI parameter values remain unknown until engineer entry. Functional graph layout is ephemeral. Project-wide invalidation is conservative; a new M4 selection starts a new working graph, with prior baselines retained rather than automatically migrated. Paid providers and native packaged GUI were not exercised. No Milestone 6 implementation was started.
