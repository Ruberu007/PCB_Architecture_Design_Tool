# Milestone 2 — persisted engineering requirements

**ENGINEER APPROVED ≠ ENGINEERING VERIFIED.** AI extraction produces drafts, never a verified design or an approved baseline. No architecture research, component search, datasheet research, electrical verification, or power calculation was added.

## Architecture discovered and extended

The workspace retains `pcb-domain`, `ai-providers`, and `pcb-server`. Axum serves the loopback HTTP API, SQLx owns SQLite and embedded migrations, and Tauri embeds the same server. The existing React/TypeScript/Vite frontend uses npm, Tailwind, Radix primitives, Lucide, HashRouter, React Flow, and Vitest. Milestone 1's project creation, provider configuration, connection tests, error sanitization, and local request guards remain intact.

Changed Rust modules:

- `crates/domain/src/requirements.rs`: typed values, categories, priority/origin/confidence/review vocabularies, validation, ID formatting, and conservative scalar conflict detection.
- `crates/domain/schema/requirements-extraction-v1.json`: provider-independent closed extraction schema.
- `crates/ai-providers/src/lib.rs`: optional structured-output trait method, capability configuration, Chat Completions schema/object transport, and decoded credential-echo protection.
- `crates/server/src/requirements/`: extraction service, closed-schema validation, and thin HTTP handlers.
- `crates/server/src/prompts/requirements-v1.txt`: versioned extraction instructions.
- `crates/server/src/requirement_store.rs`: transactional persistence, relationships, human actions, optimistic revisions, soft deletion, and baseline queries.

There are no new workspace crates or runtime dependencies. The server tests reuse the existing `async-trait` workspace dependency. Project APIs were not duplicated. CORS now permits PATCH and DELETE while retaining the existing local Host, origin, and client-header checks.

## Domain and values

An `EngineeringRequirement` contains a stable project-scoped `REQ-001` identifier, project/analysis IDs, typed content, origin, extraction confidence, separate verification/review states, original rationale/source text/assumptions/dependencies, revisions, and timestamps. The nested `content` object carries category, title, description, requirement type, target, unit, tolerance, minimum, maximum, and priority.

All 26 requested categories are supported. Types are BOOLEAN, NUMERIC, RANGE, ENUM, TEXT, INTERFACE, DIMENSION, DURATION, and QUANTITY. `EngineeringValue` is a tagged union:

```json
{"kind":"NUMBER","value":72}
{"kind":"BOOLEAN","value":true}
{"kind":"RANGE","value":{"minimum":-20,"maximum":60}}
{"kind":"DIMENSIONS","value":[45,35]}
{"kind":"TEXT","value":"LTE Cat-1 bis"}
{"kind":"LIST","value":["USA","Canada"]}
```

Units remain separate. `minimum: 72, unit: "h"` captures a minimum runtime without asserting an actual runtime. Values are finite, types must match their targets, scalar bounds must be ordered, and dimensions require two or three positive axes. This is not a physical-units engine. Dimension constraint direction is preserved in the title/description; no dimension feasibility calculation is performed.

Priorities include MANDATORY, HIGH, MEDIUM, LOW, OPTIONAL, and UNRESOLVED. Manual entry defaults to UNRESOLVED. Approval requires the engineer to resolve priority. Origins are USER_STATED, AI_INFERRED, and ENGINEER_ADDED. AI cannot declare an engineer-added origin, supply IDs, set review status, or set verification status. Exact source excerpts are validated against the submitted input; inference remains visibly separate. Extraction confidence is never treated as engineering correctness.

## Extraction and structured output

```text
POST analyze → existing configured AiProvider snapshot
             → structured output adapter
             → JSON schema validation
             → typed/semantic/provenance validation
             → transaction: IDs, drafts, metadata, issues, relationships
             → engineer review
```

The dedicated prompt prohibits component/architecture recommendations, arbitrary invented numbers, manufacturer research, and engineering verification. Product-specific gaps, ambiguity, assumptions, and AI conflict suggestions come from the configured provider, not a universal canned checklist. No requirements are extracted by heuristic parsing of prose. Markdown fences and malformed JSON fail.

Provider configuration adds `structured_output` with a backward-compatible default of `JSON_SCHEMA`. The adapter sends strict `response_format: json_schema` and the closed schema. An endpoint lacking schema support can be explicitly configured as `JSON_OBJECT`; the system message still supplies the same schema and all backend validation remains mandatory. `UNSUPPORTED` fails with a controlled capability error. There is no silent downgrade, provider-specific domain model, automatic retry, or native Anthropic/Gemini adapter. The transport follows [official OpenAI structured-output documentation](https://developers.openai.com/api/docs/guides/structured-outputs?api-mode=chat): objects are closed, every field is required, and nullable values represent unknowns. Numeric bounds/reference-index constraints are validated in Rust rather than using provider-restricted schema keywords. A connection test proves connectivity only, not structured extraction capability.

The validator supports the deliberately limited keywords used by the checked-in schema and fails closed on unsupported keywords. Semantic checks additionally bound text, counts, references, engineering values, and source excerpts. An extraction must contain 1–100 requirements. Malformed/empty/forged data saves no analysis, issue, requirement, or sequence reservation. A provider response echoing a configured credential is rejected even when the echo uses JSON Unicode escapes. Errors never include upstream response bodies.

One extraction request runs at a time per backend process. Provider locks are released before network I/O. Metadata records the provider/model snapshot and `requirements-v1` prompt version. Structured logs record project ID, provider/model, outcome/counts, and duration without requirement text, response bodies, or credentials.

## Lifecycle and baseline

```text
AI or manual draft → PENDING_REVIEW
edit               → MODIFIED_BY_ENGINEER + UNVERIFIED
human review       → APPROVED / REJECTED / NEEDS_CLARIFICATION / PENDING_REVIEW
baseline           → only active APPROVED requirements
```

Approval changes review only. Every Milestone 2 requirement starts UNVERIFIED. Editing keeps its ID, original origin, original excerpt, confidence, rationale, and analysis link, increments content/review revisions, and invalidates previous approval. Approval decisions are checked under a SQLite write transaction so a concurrent update cannot race the contradiction check. Mutation requests supply `expected_revision`; stale requests receive `409 STALE_REQUIREMENT`.

Each project has a persistent monotonic counter. Transactions allocate IDs; deleted IDs are never reused or renumbered. Soft deletion retains original rows and future relationship targets while excluding them from active lists/baselines.

Repeated analysis appends new unapproved drafts and preserves earlier human decisions. Engineers must review possible duplicates. There is no automatic baseline replacement, bulk approval, extraction deduplication, or full historical configuration-management system.

## Persistence

Migration `0002_requirements.sql` creates normalized tables for project counters, analyses, engineering requirements, requirement assumptions, dependencies, analysis issues, AI conflict records, and conflict membership. Foreign keys scope requirement relationships to the same project. Typed target values use a small JSON column; the project workspace is not stored as one JSON blob. Existing project rows and the original migration are unchanged. Migrations run automatically on normal backend/Tauri startup.

Missing information and ambiguities persist question, reason, category, original excerpt, importance, status, and answer. Answer, dismiss, and not-applicable decisions are stored. A separately requested re-analysis submits the original analysis input plus the engineer's question-specific clarification. It appends drafts; it does not reconcile or approve them.

Assumptions remain separate. “Accept as requirement / Edit” opens an editable draft conversion. The backend atomically marks the assumption accepted and creates a PENDING_REVIEW, AI_INFERRED, UNVERIFIED requirement preserving analysis/source provenance. Repeated conversion is rejected. Approval is another explicit action.

## Conflict handling

AI conflict suggestions reference extraction indices, which the backend translates to stable IDs. Suggestions are labelled AI SUGGESTED and apply only while the original linked content remains unchanged and active. Original analysis conflict records stay stored for future audit/history work.

RULE DETECTED scalar conflicts compare requirements only when project, category, normalized title, and exact unit match. Non-overlapping scalar intervals/equality targets are contradictions. Rejected/deleted rows are excluded. No unit conversion, synonym matching, RF/electrical feasibility, or vector-dimension inference occurs. Clear scalar contradictions block approval until the engineer edits/rejects/deletes the conflicting constraint. No automatic winner is chosen. Neither AI nor rule findings promote verification.

## HTTP API

All routes retain `X-PCB-Client: desktop-v1`, JSON bodies, and existing origin/Host controls.

| Method | Route below `/api/projects/{project_id}` | Body / behavior |
| --- | --- | --- |
| POST | `/requirements/analyze` | `{ "text": "..." }`; append validated extraction drafts |
| GET | `/requirements` | Full persisted requirements workspace and analysis metadata |
| GET | `/requirements/baseline` | Active engineer-approved requirements only |
| POST | `/requirements` | `{ "content": {...} }`; manual ENGINEER_ADDED draft |
| PATCH | `/requirements/{requirement_id}` | `{ "content": {...}, "expected_revision": 1 }`; preserve provenance, reset approval |
| DELETE | `/requirements/{requirement_id}` | `{ "expected_revision": 1 }`; soft-delete |
| POST | `/requirements/{requirement_id}/approve` | `{ "expected_revision": 1 }` |
| POST | `/requirements/{requirement_id}/reject` | `{ "expected_revision": 1 }` |
| POST | `/requirements/{requirement_id}/review` | `{ "status": "NEEDS_CLARIFICATION", "expected_revision": 1 }`; also approve/reject/reopen |
| PATCH | `/requirement-issues/{issue_id}` | `{ "status": "ANSWERED", "answer": "..." }`; or dismiss/not applicable/reject/reopen |
| POST | `/requirement-issues/{issue_id}/accept` | `{ "content": {...} }`; convert an open assumption to a draft |

Analysis/list/mutation responses contain `requirements`, `analyses`, `missing_information`, `ambiguities`, `assumptions`, and `conflicts`. Invalid projects/requirements/issues return controlled 400/404 errors; project IDs are checked before provider calls. Every query/mutation filters project ownership. Invalid structured output returns a sanitized error; provider authentication, timeout, rate-limit, unavailable transport, and unsupported capability errors use the existing envelope. No general completion endpoint or verification mutation was added.

Example manual content:

```json
{
  "content": {
    "category": "BATTERY",
    "title": "Battery runtime",
    "description": "Minimum operating time between charges",
    "requirement_type": "DURATION",
    "target": null,
    "unit": "h",
    "tolerance": null,
    "minimum": 72,
    "maximum": null,
    "priority": "HIGH"
  }
}
```

## Frontend

The existing Requirements page now calls the real analysis endpoint for a saved live project. Results remain on that page. The workbench shows extraction history, typed targets, origins, confidence, source details, review actions, gaps/ambiguities/assumptions/conflicts, and manual creation. Original analysis input can be loaded into the editor. Save as new project is explicitly labelled because the existing project API has no update operation.

Engineering Requirements defaults to the approved baseline filter, with a toggle to review all drafts. Search and category/priority/origin/review filters are available. Dedicated components provide the register, typed form, provenance details, and issue actions. A shared project-scoped requirements session updates the dashboard and sidebar and suppresses stale responses after project switches. Unknown data after a failed read does not become a fake empty register.

Requirements demo mode remains explicitly isolated and backend-free. All future-stage demos remain unchanged; live projects do not inherit their sample architectures, components, power, verification, or traceability data. GitHub Pages remains frontend-demo-only, with no Rust API or secrets.

## Tests and operation

Domain tests cover serialization, typed validation, stable identifier formatting, origin/priority handling, review-vs-verification, provenance, and conservative contradictions. Mock `AiProvider` tests cover structured extraction, invalid/empty output, gaps/ambiguity/inference, and provider failure. SQL/API tests cover creation, analysis, edits, approval/rejection/clarification, baseline, soft deletion, stale revisions, invalid identifiers, project isolation, atomic rollback, concurrent IDs, issue answers, assumption conversion, dependencies, AI conflict relevance, and database reopen persistence. Adapter tests assert schema/object transport and credential redaction, including escaped echoes.

Vitest covers loading/error/result rendering, source/origin badges, edits/review, baseline display, manual additions, project switches, and existing Milestone 1 behavior. Real API integration and browser workflow checks use disposable SQLite and local mock providers; no paid/live AI service is needed. See `validation.md` for actual results and limitations.

Run from the repository root:

```sh
cargo run -p pcb-server --locked
```

In another terminal:

```sh
cd frontend
npm ci
npm run dev
```

Open `http://127.0.0.1:5173`, configure the provider/base URL/model/structured-output mode in AI Settings, save the write-only key, create/select a project, then analyze and review. Backend startup config still uses optional `PCB_CONFIG` and backend-only `PCB_AI_API_KEY`. Public frontend variables remain `VITE_API_BASE_URL`, `VITE_DEMO_MODE`, and `VITE_BASE_PATH`; never put credentials in them. Native desktop development still uses `npm run desktop:dev` in `frontend`.

Validation:

```sh
cargo fmt --all -- --check
cargo check --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cd frontend
npm run lint
npm run format:check
npm test
npm run build
```

## Known limits and next scope

No real paid provider was used for validation: actual extraction quality, provider/model-specific schema support, and inference semantics still need an engineer pilot with the configured provider. Exact source matching proves the excerpt exists, not that a numeric interpretation or classification is correct. Conflicts are conservative scalar checks only. Analysis appends potentially duplicate drafts; there is no automatic reconciliation. Lists/history are not paginated yet. Prompt/schema version is checked into the backend, not a UI-editable prompt. There is no automatic retry, full immutable requirement revision history, multi-user authentication, unit conversion, or engineering verification. General project metadata still uses Milestone 1 session state. The native desktop UI and remote GitHub workflow were not exercised interactively.

Recommended Milestone 3: define trusted source/evidence provenance and manufacturer reference architecture research driven by the approved baseline; preserve tier classification, exact citations, unresolved values, and explicit engineer decisions. Do not start component selection, power calculations, or verification before their later milestones.
