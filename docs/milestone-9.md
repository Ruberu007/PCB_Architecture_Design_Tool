# Milestone 9 — Requirement verification

Development implementation: 2026-10-22, Asia/Colombo. Full acceptance remains open for native-browser visual verification, the complete real-part wearable/DAQ walkthroughs and the unmapped checks identified below. Milestone 10 is not implemented.

## Architecture and invariants

`pcb-domain::verification` owns plans, methods/scopes, many-to-many implementation links, checks, calculations, coverage, issues, manual evidence, assumptions, reviews and verification baselines. `planning` proposes criteria from approved M2 content. `engine` evaluates frozen approved M4/M5/M6/M8 revisions. `pcb-server::verification` coordinates project-scoped persistence, asynchronous runs, revision guards, advisory AI and human approval. React uses these live APIs; the explicitly labelled demo remains separate.

- COMPONENT SELECTED ≠ REQUIREMENT VERIFIED.
- DATASHEET VALUE ≠ PHYSICAL TEST RESULT.
- ANALYTICAL PASS ≠ PRODUCT CERTIFICATION.
- ENGINEER APPROVAL ≠ ALL REQUIREMENTS PASS.
- UNKNOWN ≠ PASS; ACCEPTED RISK ≠ VERIFICATION PASS.

The engine does not alter approved requirements, selected parts, component quantities, functional allocations or power records. There is no missing-component detection stage added by M9.

## Plans, methods, scopes and mappings

Every current approved requirement appears in coverage, including requirements with no plan/result. Generate Plans creates only missing or requirement-revision-stale draft plans. Engineers review method, scope, criteria, exact selections, optional peer/interface/power node, quantity treatment, operating conditions and rationale. Existing M5 requirement/block allocations and M8 component/block allocations are derived as links without copying them into new upstream records. Explicit additional links are separately audited. Several blocks can share one selection; physical quantities count once.

Methods: ANALYSIS, INSPECTION, TEST, DEMONSTRATION, CERTIFICATION, OTHER. Scopes: component, interface, functional block, power architecture, system architecture, physical hardware and regulatory. Inspection/test/demonstration/certification use performed and reviewed external evidence of the exact method, scope, parameter, conditions and component-baseline revision. OTHER is explicitly unresolved. A mismatched scope cannot produce a requirement PASS. Draft/needs-mapping plans produce NOT VERIFIED.

Generated approved numeric targets, units, mandatory check keys and critical flags cannot be weakened. Unknown primary parameter mappings can be mapped explicitly. Unknown supplemental acceptance values can be linked to another current approved requirement with matching parameter, typed target, operation and unit. Without that reference they remain unresolved rather than invented from component specifications. Clock/pin/role feasibility uses reviewed implementation analysis records and cannot be established by component capability alone. Composite ADC plans retain clocking, simultaneous sampling and data-path evidence needs. Interface plans retain roles, logic, rate and pin availability. These unmapped checks can intentionally prevent a full requirement PASS until the approved requirement and implementation evidence establish a measurable criterion.

## Deterministic checks

M7's existing compatibility engine is reused for numeric minima/maxima, ranges, capability/protocol lists, units, recommended operating voltage/temperature, guaranteed current/performance and dimensions. Conditions preserve mode, voltage/temperature ranges, supply domain, sampling interpretation and basis. Absolute maximum ratings are excluded from normal operation. Typical values cannot supply guaranteed maxima/minima. Exact identity, current parameter review/revision, source hash/document revision and current trust policy are checked by the server. Conflicting applicable values remain NOT VERIFIED.

M9 adds additive physical channel/capacity calculations, endpoint logic thresholds, conservative ADC serialized-throughput calculations, current-to-source/rail checks and existing M6 power/runtime output comparisons. Quantities never multiply sample rates or turn aggregate sampling into per-channel sampling. ADC demand uses channel maximum × device quantity × required per-channel S/s × serialized output-word maximum × framing factor, compared with the mapped host guaranteed capacity. Word width is never assumed equal to ADC resolution. The actual approved functional interface and endpoint component allocations are required. Electrical thresholds include both directions for bidirectional links and I/O voltage tolerance; pin routing and timing remain separate requirements. Unspecified/input-only direction needs clarification.

M6 `PowerBudgetService` is recomputed from frozen approved records and architecture margin settings. Original formulas, converter losses, scenarios, traces, source/rail/stage margins and runtime inputs are retained. Explicit input assumptions produce warnings; unknown or mismatched component power impacts remain unresolved. M3 manufacturer-evidence references must be current, reviewed, hash-matched and trusted; records are never turned into new manufacturer claims. A known analytical failure remains FAIL even if other critical evidence is absent. Current-only checks do not establish full rail headroom or transient response and retain that limitation.

Mechanical package checks use reviewed component dimensions. PCB/enclosure fit needs scoped inspection; environmental/IP67 behavior needs actual appropriate test evidence; carrier/regulatory acceptance needs applicable certification evidence. Datasheet capability does not establish those product-level outcomes.

## Evidence, calculations and assumptions

Manufacturer parameters reuse M3/M7 source/evidence structures with excerpts and supplied locators. No pages, sections, variants, test results or certifications are generated to fill gaps. Manual records reuse `EngineeringSource`/`EngineeringEvidence`, with engineer, actual date, report reference, performed flag, method/scope, typed value, conditions and exact `COMPBASE-ID@version`. Attachments are **UNAVAILABLE_METADATA_ONLY**: references are local declarations, not uploaded/authenticated reports. Saving/editing returns evidence to pending review. A separate engineer review and subsequent verification run are required.

Calculations record formula, typed inputs/units/conditions, source hashes/document revisions, result/unit, assumptions, engine version and time. Actual-value units are stored separately from requirement units. M2 assumptions and accepted/unaccepted M9 assumptions remain visible; acceptance never creates an electrical fact. No real measurements were entered during implementation testing.

## Results, coverage and issues

Outcome precedence: mandatory FAIL, missing critical mandatory information → NOT VERIFIED, other unresolved/warning checks → WARNING, otherwise all PASS. Execution state (NOT_RUN/COMPLETED/STALE) is separate from outcome; run state (QUEUED/RUNNING/COMPLETED/PARTIAL/FAILED/CANCELLED) is separate again. Stale outcomes remain inspectable but do not count as current evaluations or passes.

Coverage uses every approved requirement as denominator. Planning coverage counts current content-revision plans. Evaluation coverage counts completed current results, including completed NOT VERIFIED assessments; not-run/stale are excluded. PASS/FAIL/WARNING/NOT VERIFIED percentages use all approved requirements; PASS among evaluated has its own explicitly stated denominator. Evidence presence is separately counted and never treated as verification success.

Nonpassing checks generate scoped issues with requirement/result/evidence IDs, reason, severity and origin. Reviews can mark under review or accepted risk without hiding the original finding or changing the computed outcome. Severity is deliberately conservative (HIGH for failed or missing critical checks, MEDIUM otherwise); no invented quantified safety severity.

## Runs, approval, versioning and change impact

Runs use a bounded single computation slot and a bounded worker timeout. Inputs are frozen before execution, including requirements, plans, links, assumptions, manual evidence, effective parameters, trust policy, upstream baselines and recomputed power calculation. GET run inputs exposes these snapshots for audit. Cancellation is checked transactionally before executing and before persistence. Restarted active runs become PARTIAL. Provider errors and worker failures are controlled, with historical inputs retained.

Global fingerprints include upstream content, selected component-baseline revisions, technical inputs, source/evidence revisions and trust policy. Input changes invalidate current reports. Per-requirement dependency fingerprints allow affected-only runs to reuse unchanged calculations under a consistent new revision set, with fresh result IDs and pending human review. Request Reverification prevents reuse for that result. Selected-only runs leave changed unrequested results NOT_RUN; they do not mix old results into new coverage. Interface changes currently invalidate conservatively rather than computing the smallest possible dependency graph.

Review is append-only and audited: comments, review, warning acknowledgment, under review, risk acceptance, exception, request reverification. Every report result needs exact current human review. Every non-PASS needs an explicit exception, known risk and corrective action; simple acknowledgment is insufficient. Confirmed FAIL cannot be converted into PASS by review or AI. Approval freezes a stable VBASE identifier with monotonically increasing immutable revisions and the exact run/plans/links/reviews/assumptions/manual records. Previous revisions become superseded; changed inputs make the latest approval stale. Actor attribution is local and unauthenticated, as in M8.

## Database and API

`0009_verification.sql` adds normalized project-scoped plan/evidence requirements, implementation links, manual source/evidence/requirement links, assumptions/links, runs/input snapshots, results, checks/requirement links, calculations, issues, reviews, baseline headers/revisions/items, AI advice and audit tables. Composite foreign keys enforce project ownership. A partial unique index prevents overlapping active project runs. M1–8 tables and interfaces remain intact.

Under `/api/projects/{project}/verification`:

| Endpoint | Operation |
| --- | --- |
| `workspace` | GET complete live workspace |
| `plans`, `plans/{id}`, `plans/generate` | GET/POST, PATCH, POST |
| `links`, `links/{id}` | GET/POST, PATCH |
| `run` | POST all/selected/affected-only run |
| `runs`, `runs/{id}`, `runs/{id}/inputs` | GET run history, current projection, frozen audit inputs |
| `runs/{id}/cancel` | POST cancellation |
| `results`, `results/{id}`, `checks`, `coverage`, `issues` | GET |
| `evidence`, `evidence/{id}`, `evidence/{id}/review` | POST, PATCH, POST review |
| `assumptions`, `assumptions/{id}` | POST, PATCH |
| `review`, `approve` | POST append review / human report approval |
| `baseline`, `history` | GET latest report / immutable audit |
| `analyze-ai` | POST closed advisory suggestion |

Input mutations require expected fingerprint, optional expected record revision and actor. Approval also requires the exact review stamp. Existing loopback host/origin/client protections and write-only AI credentials remain enforced. Advisory AI is schema-closed, bounded, scoped to current requirement/evidence references, timed and unable to set outcomes, select parts, create measurements or approve reports. Normal tests use mocks and require no paid AI calls.

## Frontend workflow and tests

Select saved project → Requirement Verification → enter local engineer name → Generate Plans → review each plan and mapping → Run all/selected/affected → inspect matrix, requirements, checks, actual/required units, evidence and calculations → record/review real external evidence as applicable → re-run → review outcomes or record explicit exceptions → approve report. Dashboard summarizes live coverage/results/latest run/baseline. Run history and frozen baseline results are read-only. Progress reflects real API states with polling; there is no simulated percentage.

Tests cover numeric boundaries, source/conditions/conflicts, quantity deduplication, aggregate/per-channel distinction, scope/draft controls, logic tolerance, power/runtime assumptions/failure, manual metadata review, closed AI errors/invented IDs, fingerprint conflicts, project isolation, approval exceptions, reopening, history, UI filters/calculation display/review/approval/errors, and an opt-in React-to-real-Rust workflow. See the report for exact validation outcomes and gaps. These synthetic tests establish software behavior, not real product capability.

## Run locally

Two terminals, repository path as shown. Existing `run-local.sh` supports this machine's installed Node runtime without `npm` on PATH.

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool"
cargo run -p pcb-server --locked
```

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
./run-local.sh
```

Open `http://127.0.0.1:5173`. Default backend: `http://127.0.0.1:3030`; select a saved project. Current approved matching M2/M4/M5/M6/M8 inputs are required to run verification. `PCB_DATABASE_URL`, `PCB_PORT`, `PCB_CONFIG` and `VITE_API_BASE_URL` retain their existing meanings.

Optional isolated integration harness (creates a new disposable synthetic DB; never uses user projects):

```sh
PCB_VERIFICATION_FIXTURE=1 cargo test -p pcb-server --test verification serve_verification_fixture --locked -- --ignored --nocapture
```

It serves localhost:3139 and writes `/private/tmp/pcb-m9-fixture.json`. Set `PCB_VERIFICATION_TEST_API_BASE_URL=http://127.0.0.1:3139` and `PCB_VERIFICATION_TEST_PROJECT_ID` to its printed ID, then run the frontend `verification.integration.test.tsx` with Vitest. Use a fresh harness DB for each run; the test intentionally leaves the approval stale after changing an assumption.

## Remaining acceptance work

Native-browser visual/manual acceptance remains pending. Complete real manufacturer-backed wearable and high-speed DAQ systems are not established by the isolated synthetic workflow. Existing M7/M8 evidence/mapping limitations still apply. Supplemental clocking, interface direction/roles, pin availability, sequencing/transient response, full package/PCB fit and certification mapping may remain NOT VERIFIED rather than accepting invented criteria. External report uploads/authentication and an automated hardware test runner are not implemented. Mechanical/environmental/regulatory evidence support is metadata-based. These limits are visible in plans/results and must be resolved before claiming the complete milestone acceptance checklist or a verified product.
