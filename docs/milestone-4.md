# Milestone 4: evidence-based architecture decisions

Milestone 4 extends the existing Rust/Axum/SQLx and React application. It consumes Milestone 2 approved requirements and Milestone 3 approved research. It does not implement functional block decomposition, component selection, power calculations or system verification.

The engineering boundaries are mandatory:

- AI RECOMMENDED ≠ ENGINEER SELECTED.
- REFERENCE ARCHITECTURE ≠ COMPLETE SYSTEM ARCHITECTURE.
- EVIDENCE FOUND ≠ SYSTEM VERIFIED.
- UNKNOWN ≠ PASS.
- HIGH SCORE ≠ MANDATORY REQUIREMENTS SATISFIED.

## Modules and domain

`pcb-domain::comparison` owns typed vocabularies, architecture/capability input validation, coverage, eligibility, feasibility, normalization, weighted aggregation and ordinal risk scoring. `pcb-server::comparison::service` owns project relationships, composition, criteria/ratings, evaluations, risk review and human selection. `comparison::ai` owns structured candidate/recommendation requests and semantic validation. HTTP routes parse closed request DTOs and delegate. `comparison::store` persists and loads normalized records, immutable audit snapshots and dependency fingerprints. Existing provider adapters are reused unchanged.

`SystemArchitecture` has project-scoped stable SYSARCH IDs, name/description, type, origin, status, revision, timestamps, contributing reference IDs, capabilities, assumptions and limitations. Type is MANUFACTURER_REFERENCE, COMPOSITE_REFERENCE, CUSTOM_PROPOSED or ENGINEER_DEFINED. Origin is MANUFACTURER, AI_PROPOSED or ENGINEER_CREATED; origin is never approval. Manual and reference-derived proposals have ENGINEER_CREATED origin; AI generation forces AI_PROPOSED. A manufacturer-derived wrapper is still a proposed system; its linked original ARCH record remains separate and unmodified.

Status supports DRAFT, READY_FOR_COMPARISON, UNDER_REVIEW, SELECTED_BY_ENGINEER, REJECTED and SUPERSEDED. Direct edits/transitions cannot assign SELECTED_BY_ENGINEER. That effective status derives only from a current explicit selection baseline. Revision checks prevent lost edits; rejecting a candidate never renumbers another candidate. Comparison sessions contain 2–4 distinct active project candidates. Backend transaction counters allocate SYSARCH, CAP, ASSUM, RISK, CMP, EVAL, REC and SEL identifiers.

Capabilities describe functions independently of chosen components, including processing, cellular, GNSS, BLE, Wi-Fi, power, charging, battery, USB, sensors, storage, security, RF, debug and user interface. Each has stable ID, descriptive text, requirement and evidence links, assumptions and limitations. Coverage is derived rather than accepted as a caller-supplied pass flag.

## Composition and evidence

Create a candidate manually, derive one from an approved reference, combine 2–8 approved references, or request a structured AI proposal. Composition retains source ARCH IDs and their approved evidence/requirement mappings. Composite candidates receive an explicit NOT_VERIFIED integration assumption, limitation and RULE_DETECTED integration risk with unknown likelihood/impact. Matching individual patterns never proves power-domain, interface, RF or electrical compatibility.

Only current approved requirements enter coverage. Evidence must exist in the same project, be approved, link to the mapped requirement's current approved content revision, and retain an approved authoritative retrieved source with matching SHA-256. Manufacturer-derived references must remain effectively approved. A stale reference cannot silently keep its former supporting coverage. Evidence attached to a capability must relate to at least one of that capability's mapped requirements; a claim for a different requirement cannot transfer support.

Coverage resolves each approved requirement against each architecture:

| Available linked current evidence | Coverage |
| --- | --- |
| Supporting and contradicting evidence | CONFLICTING |
| Contradicting evidence alone | NOT_SUPPORTED |
| Supporting evidence | SUPPORTED |
| Partial evidence | PARTIALLY_SUPPORTED |
| No adequate evidence, or no capability mapping | UNKNOWN |

Cells retain evidence IDs, explanation, assessment method and missing information. A missing mapping is separately flagged. The UI opens requirement/capability context, stored exact quotations and source locators. SUPPORTED means support in available research; it does not verify the assembled system.

## Mandatory constraints and preliminary feasibility

Eligibility uses only mandatory requirements, in this precedence:

1. Any NOT_SUPPORTED → INELIGIBLE.
2. No mandatory requirements, or any UNKNOWN → INSUFFICIENT_EVIDENCE.
3. Any PARTIALLY_SUPPORTED or CONFLICTING → CONDITIONALLY_ELIGIBLE.
4. Otherwise → ELIGIBLE.

Thus an unknown requirement requires investigation rather than automatic rejection. Confirmed failure dominates every score. Conflict remains visible even where another unknown determines overall eligibility.

Preliminary feasibility is NOT_FEASIBLE for ineligible candidates, INSUFFICIENT_EVIDENCE for insufficient eligibility, CONDITIONALLY_FEASIBLE for conditional eligibility, unresolved assumptions/limitations or active risks, and FEASIBLE_WITH_AVAILABLE_EVIDENCE otherwise. These are preliminary evidence assessments, not physical verification. Accepting an assumption for planning never verifies it.

## Criteria, ratings and reproducible scoring

Criterion categories cover requirement coverage, power, mechanical, cost, processing, interfaces, RF, supply chain, engineering risk and other. Each criterion stores ID, name, description, enabled flag, percentage weight, direction, evaluation method, normalization method, explicit bounds/target and unit. Directions are HIGHER_IS_BETTER, LOWER_IS_BETTER, TARGET_MATCH and QUALITATIVE. Methods are DETERMINISTIC, EVIDENCE_BASED, ENGINEER_RATED and AI_ASSISTED.

The Rust service accepts 1–20 unique criterion IDs, finite weights in [0,100], nonnegative values, and an enabled total of 100 within 1e-6. Disabled weights do not contribute. AI cannot edit this configuration. Weight-only/enabled edits retain ratings. Changes to a criterion's definition invalidate its current ratings; prior evaluations retain their original definitions and ratings.

Normalization is explicit and clamped to [0,100]:

- MIN_MAX: `100*(value-min)/(max-min)`; invert for lower-is-better.
- THRESHOLD_BASED: 0/50/100 against the saved lower and upper bounds; invert for lower-is-better.
- TARGET_BASED: `100*(1-abs(value-target)/max(target-min,max-target))`.
- ENGINEER_RATED: a deliberate 0–5 rating multiplied by 20; invert for lower-is-better.

Bounds must be finite and strictly ordered; targets must lie inside them. Qualitative criteria require engineer ratings. TARGET_MATCH requires target normalization. Automatic deterministic scoring is limited to coverage: when every coverage cell is assessed and nonconflicting, Supported=1, Partial=0.5 and NotSupported=0; percentage is their arithmetic mean. Any unknown/conflicting coverage leaves that criterion UNKNOWN. Other categories require independent assessment. AI_ASSISTED stays UNKNOWN in the deterministic engine.

Engineer ratings require rationale and retain actor, timestamp and optional evidence. Evidence-based numeric ratings require an exact stored numeric evidence value and matching unit tied to that architecture. No unit conversion, estimated cost, fabricated power, size or availability is inferred. An engineer preference rating is not a measured physical value.

`known_contribution = Σ(normalized_score * weight/100)` uses assessed criteria only. Completeness is the sum of assessed enabled weight percentages. Unknown values remain null; remaining weights are never renormalized. A final weighted total appears only at 100% completeness and without INELIGIBLE status. Eligibility/feasibility and unresolved issues remain separate even when a total exists. The real aggregation test reproduces the illustrative 80.75/100 example; that figure is never seeded into production candidates.

Every evaluation appends an immutable EVAL run with frozen requirement, architecture, criterion, rating, source, evidence, reference, risk and severity-band inputs, alongside raw/normalized scores, contributions, completeness, coverage and uncertainty. UI exposes the latest matrix, frozen inputs and all prior run snapshots.

## Risk register

Risks have stable RISK IDs, architecture/project scope, category, description, optional likelihood/impact, mitigation, evidence IDs, origin, revision, review state and timestamps. Origins distinguish AI_IDENTIFIED, RULE_DETECTED and ENGINEER_ADDED. Categories cover electrical, power, RF, firmware, mechanical, thermal, regulatory, supply chain, manufacturing, integration, reliability and other.

Rust validates likelihood and impact as integers 1–5. Score is their product, 1–25; either unknown input means UNKNOWN score/severity. Default inclusive severity thresholds are Medium≥5, High≥10, Critical≥17; lower scores are Low. Project thresholds must be ordered within 1–25. These ordinal scores are not failure probabilities. Edit resets review to PENDING_REVIEW. Engineers can approve, dismiss or mitigate, retaining origin.

AI recommendation risk text enters the register only through an explicit import action. Imported risks retain AI_IDENTIFIED origin and unknown ratings until deliberately assessed. AI-identified risks/estimates remain visibly separate from reviewed failures.

## Provider-neutral AI

The existing `AiProvider::structured` abstraction supplies strict schema or compatible JSON-object mode according to saved provider configuration. Dedicated architecture prompt and two closed schemas handle proposals and recommendations. Prompts treat document text as untrusted data and prohibit changes to approved requirements, review statuses, weights or selection.

Each operation has one provider call, the shared single analysis slot, a 30-second deadline and 96,000-byte context budget. Existing adapter response limits and credential redaction remain. Unsupported providers, schema violations, invalid references, timeout and provider failures produce controlled errors and no partial candidate/recommendation save.

Candidate generation receives approved requirements/evidence/reference metadata; persistent IDs come from Rust. Recommendations receive candidates, saved criteria and a current deterministic evaluation. Results retain outcome, recommended IDs, rationale, strengths, weaknesses, risks, unresolved questions, evidence IDs, confidence, provider/model and evaluation ID. IDs must belong to the comparison/project; evidence must be current, relevant and tied to the compared architectures. Confirmed ineligible candidates cannot become AI winners. A recommendation outcome requires cited evidence for every recommended candidate. INSUFFICIENT_EVIDENCE can contain no winner or citations rather than invent them. Confidence measures reasoning confidence, never engineering verification.

Reviewing an AI recommendation changes only its review record. It cannot select a system or overwrite scores, weights or evidence approval. Existing OpenAI/OpenRouter/Ollama/OpenAI-compatible protocol support is retained; native Anthropic/Gemini support is not added.

## Human selection, baseline and staleness

The selection dialog requires rationale, current comparison/evaluation IDs and the expected dependency fingerprint. Explicit acknowledgment is mandatory for mandatory failures, conflicts, unknowns, incomplete scoring or open risks. Selection with acknowledged issues is allowed as a planning decision, while ineligibility and lack of verification remain visible. There is no automatic selection endpoint driven by scores or AI.

Selection records LOCAL_ENGINEER (the application's existing single-user local actor), timestamp, architecture ID/revision, comparison and evaluation IDs, rationale, acknowledgment, recorded risks, unverified requirements, requirement/evidence revisions and a frozen system snapshot. Rust adds the actual unresolved risks and unverified requirements, so blank optional annotation fields cannot erase warnings. Older selections are preserved as SUPERSEDED. There is no authenticated multi-user identity claim.

SHA-256 fingerprints include project requirements/content/review state, source status/hash/revision, evidence and reference revisions/reviews, candidate revisions/status, risks/bands, criteria, ratings and assumption decisions. Context assembly retries concurrent changes; writes check the fingerprint transactionally. Selection also checks the latest evaluation inside its write transaction. Evaluations, recommendations and selections themselves are excluded from fingerprint inputs so saving a decision does not invalidate itself.

A dependency change makes prior comparisons/evaluations and current selections STALE_REVIEW_REQUIRED on read. History is preserved. Reevaluation and a new explicit selection are necessary; `GET selected` returns null while the baseline is stale. Invalidation is deliberately conservative across the entire project, including other candidates/comparisons, rather than minimal dependency-specific invalidation. The UI refreshes on load/actions/manual refresh, not by external-change push notifications.

## Database

Migration `0004_comparison.sql` adds normalized system architectures, reference links, capabilities, requirement/evidence mappings, assumptions/limitations, risks/evidence/settings, comparison sessions/members/criteria/ratings/evidence, evaluation runs/results/coverage/scores, recommendations, selections and selection requirement/evidence revisions. Composite project foreign keys prevent cross-project relationships. Existing research counters allocate stable IDs transactionally.

Live relational data is normalized. Bounded leaf string arrays and immutable typed audit/result snapshots use JSON text; they do not replace the relational live model. No provider key is stored in these records. Migrations apply through existing SQLx startup; no manual schema creation is needed.

## APIs

All paths below start with `/api/projects/{project_uuid}`. Existing Milestone 3 `/architectures` remains the reference-architecture API; Milestone 4 uses `/system-architectures` to avoid changing that established contract. Standard host/origin/client-marker protections and JSON errors remain. Mutations use closed DTOs; IDs are validated in project scope.

| Method | Path | Contract |
| --- | --- | --- |
| GET | `/comparison-workspace` | Typed workspace plus live candidate assessments |
| GET / POST | `/system-architectures` | List / create `ArchitectureInput`; returns assigned ID |
| POST | `/system-architectures/from-references` | `{name, reference_ids}` |
| POST | `/system-architectures/generate` | Structured AI proposal |
| GET | `/system-architectures/selected` | Current selection or null |
| GET / PATCH | `/system-architectures/{id}` | Detail / `{input, expected_revision, status}` |
| PATCH | `/system-architectures/{id}/status` | `{expected_revision, status}`; selected status prohibited |
| GET | `/system-architectures/{id}/coverage` | Live coverage/eligibility/feasibility |
| GET / POST | `/system-architectures/{id}/risks` | Register / `RiskInput` |
| PATCH | `/system-architectures/{id}/risks/{risk}` | `{input, expected_revision}` |
| POST | `/system-architectures/{id}/risks/{risk}/review` | `{expected_revision, status}` |
| PATCH | `/system-architectures/{id}/assumptions/{assumption}` | `{status}` planning review only |
| PUT | `/comparison-risk-bands` | `{medium, high, critical}` |
| GET / POST | `/comparisons` | List / `{name, architecture_ids}` |
| GET | `/comparisons/{comparison}` | Session with evaluation/recommendation history |
| PUT | `/comparisons/{comparison}/criteria` | `{expected_revision, criteria}` |
| PUT | `/comparisons/{comparison}/ratings` | `RatingInput`; null value clears assessment |
| POST | `/comparisons/{comparison}/evaluate` | Append deterministic run |
| POST | `/comparisons/{comparison}/ai-analysis` | Append validated recommendation |
| POST | `/comparisons/{comparison}/recommendations/{rec}/review` | `{status}` REVIEWED or REJECTED |
| POST | `/comparisons/{comparison}/recommendations/{rec}/risks` | `{architecture_id, risk_index}` explicit AI-risk import |
| POST | `/system-architectures/{id}/select` | `{comparison_id, evaluation_id, expected_fingerprint, rationale, acknowledged, known_risks, unverified_requirements}` |

`ArchitectureInput` contains `{name, description, architecture_type, reference_ids, capabilities, assumptions, limitations}`. Each capability contains `{kind, name, description, requirement_ids, evidence_ids, assumptions, limitations}`. `RiskInput` contains `{category, description, likelihood, impact, mitigation, evidence_ids}`. Rating/criterion contracts are defined by the typed Rust models and matching frontend transport types.

## Frontend and operation

Saved-project Architecture Comparison is a live API workbench; the original demo is isolated in `DemoArchitectureComparisonPage`. Tabs expose candidates, coverage/filter/details, criteria/ratings, decision matrix/history, risk register, AI recommendations and selection history. Loading, empty, busy, validation, network, stale and project-switch states are explicit. Blue human selection and purple AI recommendation panels distinguish authority. Milestone 3's approved reference detail offers Add to Architecture Comparison.

Dashboard shows real candidate/evaluation counts, comparison status, selected architecture, mandatory support, open risks, score completeness and stale/current selection status. Functional blocks and later stages remain unimplemented in live mode.

From repository root:

```sh
cargo run -p pcb-server
```

In another terminal:

```sh
cd frontend
npm ci
npm run dev
```

Open `http://127.0.0.1:5173`. Default API is port3030, SQLite `data/pcb-architect.db`. Use AI Settings for the existing provider configuration; manual comparison needs no AI credentials. AI actions explicitly send project context to that configured provider and may incur its charges. Credentials stay backend-only. Desktop remains `cd frontend && npm run desktop:dev` with no standalone API on3030. See README for prerequisites and environment variables.

## Testing and browser example

Normal checks:

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cd frontend
npm run lint
npm test
npm run build
```

Desktop: `cargo check --manifest-path desktop/Cargo.toml --locked` after frontend build. Backend tests use isolated SQLite plus local mock providers. Frontend jsdom tests use a single worker to avoid simultaneous lazy-route startup exhausting test deadlines on constrained hosts. No assertions or existing tests were removed.

For an isolated browser walkthrough, run `cargo run -p pcb-server --example milestone4_smoke`. It prints a fresh disposable `/private/tmp/pcb-m4-smoke-<uuid>.db`, project UUID and API port3137. Then run `VITE_API_BASE_URL=http://127.0.0.1:3137 npm run dev` in frontend. This is an explicitly labeled SYNTHETIC software fixture with synthetic sources/reference patterns and a local mock AI. It is never real manufacturer compliance evidence and never modifies the default application database. Stop both processes after use; the disposable database remains inspectable.

The walkthrough created three conceptual candidates, linked approved fixture references, set weights35/15/20/15/10/5, evaluated, entered a deliberate engineer preference4/5 yielding normalized80 at15% completeness, inspected missing mappings/risks, received and reviewed INSUFFICIENT_EVIDENCE, saved an acknowledged human selection, reloaded it, edited REQ-007 and verified stale evaluation/selection with preserved history. One fixture contains explicit contradicting LTE evidence; its candidate stays INELIGIBLE regardless of ratings. Switching to a second saved project showed no inherited architectures or baseline. The separate integration tests exercise write-only credentials against the real Rust API/local mock; no paid provider was called.

## Practical limits and next milestone boundary

This is preliminary architecture decision support. It cannot prove electrical compatibility, runtime, regulatory compliance, antenna coexistence, thermal behavior, firmware suitability or actual component availability/cost. Exact stored numeric evidence is not a physical measurement of the proposed composite. Engineers own claim interpretation and verification.

Provider output quality is not guaranteed by schema/ID checks; claims still require review. No paid provider was exercised in validation. No automatic physical simulation, dependency-specific invalidation, cross-process live push, pagination of long audit histories, authenticated multi-user roles or evidence unit conversion is implemented. Project-wide fingerprints can require extra reevaluations. Source refresh/review retains existing Milestone 3 limitations.

Recommended Milestone 5, after separate authorization: consume only a current explicitly selected baseline, decompose capabilities into required functional blocks, define interfaces/dependencies and evidence gaps, preserve provenance and obtain human block review. Do not infer a BOM, verified power system or compliance from the selection. Milestone 5 has not been started.
