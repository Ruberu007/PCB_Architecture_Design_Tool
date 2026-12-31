# Milestone 6 — Power architecture

Implementation and automated validation dated 2026-10-21. Manual native-browser visual verification remains pending: no browser connector was available and the Safari automation attachment timed out. The real-API UI workflow tests described below passed; they run React in jsdom and are not browser screenshots or hardware verification.

## Boundaries and prerequisites

The existing Rust domain, Axum service, SQLite store, provider abstraction and React workspace are extended. Saved projects use the live power backend. Explicit demo mode keeps the original demo page. Milestones 1–5 remain supported; component/regulator/battery MPN selection and Milestone 7 are not implemented.

A current M4 architecture selection and current M5 approved functional baseline are required for mutations and calculations. A missing or stale prerequisite gives navigation to the earlier workflow. Historical records and calculations remain inspectable. No baseline is silently manufactured for normal projects.

## Typed inputs

`pcb_domain::power::Entity` is a closed tagged union of SOURCE, RAIL, STAGE, LOAD, MODE, PROFILE, SCENARIO, PATH, SEQUENCE, BATTERY and CHARGING. Each entity is a separate versioned record. Permanent IDs come from the existing transactional project counters and survive edits. Draft deletion never recycles IDs. Reviewed records are rejected rather than deleted.

Every electrical quantity contains nullable value, validated unit, origin, evidence IDs and rationale. `null` means UNKNOWN. Voltage contains minimum, nominal and maximum. The validated unit layer normalizes V/mV, A/mA/uA, W/mW/uW, Wh/mWh, Ah/mAh, h/min/s and percent/ratio before arithmetic. Nonfinite or negative inputs, incompatible dimensions, reversed known voltage ranges, invalid efficiency, invalid duty fractions and nonpositive known battery capacity/energy are rejected. No numeric clamping or missing-value substitution is performed.

Sources support battery, USB, DC, PoE, AC/DC, solar, supercapacitor and other types. Source capacity/chemistry is represented by a linked battery model. Rails have voltage ranges, current limits, peak limits and tolerance. A stage identifies its input source/rail and output rail, functional conversion type, input range, limits, efficiency model, IQ, shutdown current, dropout and pulse/transient assumptions. Functional loads link approved baseline blocks to rails; multiple loads can link one block to different rails.

Modes are project-specific, including custom and startup modes. Each load/mode profile stores typical, maximum, peak, duration and inrush. Scenarios map loads to modes, select active stages and source paths, record duty fractions and explicit peak concurrency. Scenario IQ overrides allow state-specific converter current. Missing profiles, unknown IQ or unknown efficiency remain unknown results. Startup peak calculations include declared inrush.

PATH records preserve priority, selection group, condition, power-path functional block, transition behavior, hold-up time and transition time. Each scenario explicitly selects its paths; priority is metadata for the engineer, not an implicit ideal-diode controller. Mutually exclusive paths in one group cannot be selected together. Independent source capacities are never merged to manufacture capacity. A rail without a route to a selected source cannot yield a valid system power estimate.

SEQUENCE records preserve predecessor/successor rails, condition, delay and evidence. Conversion and sequencing cycles, duplicate edges, duplicate profiles, invalid assignments and cross-architecture/project references are rejected or reported. Layout positions do not affect electrical calculations.

## Calculation model

All authoritative arithmetic is Rust code in `power/engine.rs`, independent of HTTP and AI.

| Quantity | Equation / behavior |
| --- | --- |
| Load power | `P = Vrail × Iprofile` |
| Current | `I = P / V`, positive known voltage required |
| Rail output | Direct load watts + downstream converter input watts |
| Converter input | `Pout / eta + Vin × Iq` |
| LDO input | `Vin × (Iout + Iq)` when declared dropout is satisfied |
| LDO loss | `(Vin − Vout) × Iout + Vin × Iq` |
| Converter dissipation | `Pin − Pout`; no junction-temperature claim |
| Direct path | Equal nominal voltages required; explicit IQ included |
| Disabled stage | Explicit shutdown current; unknown is not zero |
| Current/power margin | Available − maximum required; percent divides by known positive available capacity |
| Average source power | Sum of scenario source watts × duty fraction |
| Nominal battery energy | Declared Wh, or approximate `Vnom × Ah` |
| Usable energy | Nominal energy × declared usable fraction |
| Runtime | Usable Wh / duty-weighted battery source W |
| Required nominal energy | Average battery W × target hours / usable fraction |
| Required capacity | Required nominal Wh / nominal battery V |

Cascaded conversion is evaluated through watts, not by summing currents at different voltages. Downstream power and losses are counted once. Constant and tabulated load-dependent efficiency are supported. Tables interpolate only inside characterized bounds. Buck/boost direction, LDO dropout and preliminary voltage-range containment are checked. Unknown range checks remain NOT_VERIFIED even if nominal arithmetic is possible.

Typical, maximum and peak are separate. Simultaneous peaks require an explicit policy; explicit groups evaluate one event at a time with other loads at their declared maximum, then take the maximum system event. Unknown concurrency leaves peak power UNKNOWN. Duty totals must equal 100% within `1e-6`; invalid totals are not renormalized. Zero-duty scenarios still support peak assessment but do not contribute average power.

Battery chemistry/configuration, independent continuous/peak limits, pulse duration, temperature constraints and runtime target are preserved. A linked runtime requirement must be a current approved structured numeric time target that matches the entered target. Arbitrary text is not parsed into an invented target. Source-specific average power already includes conversion losses; efficiency is not applied again. Nonfinite derived estimates become unknown.

CHARGING records preserve input/battery/block references, charge voltage/current, termination, temperature, timing and power-path requirements. Charging consumption must be represented by an explicit functional load/profile in charging scenarios; storing a charger requirement does not silently add a charging load or simulate charging algorithms.

## Review, provenance and history

Calculations store input revisions, formula traces, units, result, assumptions, warnings and timestamp. Each immutable calculation retains original declared quantities and evidence. Unknown results never receive a verified status. Manufacturer-origin numbers require current approved structured numeric M3 evidence with compatible units and matching normalized value; a quoted document with an unrelated number is insufficient.

Issues identify missing information, load allocation gaps, voltage/current/power limits, source selection, transient/pulse uncertainty, startup, sequencing and battery constraints. A risk decision requires rationale and does not alter arithmetic. Resolving a rule issue requires correcting inputs and recalculating; acceptance preserves the failure/unknown result.

Human approval requires the exact reviewed input fingerprint, current validation, rationale and explicit acknowledgment of unresolved issues, assumptions and unverified inputs. Invalid topology blocks approval. Other acknowledged planning exceptions remain visible. The immutable baseline contains approved records, selected architecture and functional baseline references, the frozen calculation and known issues. Draft/rejected records remain visible in calculation audit inputs, not promoted to approved baseline records.

Fingerprints include upstream requirement/evidence/selection/functional state, functional baselines, power inputs, reviews and configuration revision. Edits make previous calculations and approval STALE without modifying their frozen snapshots. Approval/calculation output creation does not invalidate itself. Changes conservatively invalidate the project power workspace; this is not incremental dependency recomputation.

## AI boundary

The existing provider interface receives a dedicated untrusted-data system instruction, current functional baseline, approved requirements/evidence and existing records. Closed schema validation, bounded context (96,000 prompt bytes), a 150-second timeout and the existing shared AI concurrency gate apply. Temporary keys are resolved into backend IDs in one transaction. Invalid output rolls back the entire proposal and its counters.

AI may propose typed concepts and assumptions. Proposed electrical quantity values may be planning estimates. The backend always stores them with AI_SUGGESTED origin, whatever origin the model claims, and records enter PENDING_REVIEW. A runtime target is copied from the linked approved requirement, never from the model. (Until December 2026, AI values had to be null.) A refused proposal is requested once more with the reason. AI cannot patch existing inputs, write calculation outputs, approve a baseline or select parts. Provider errors use the existing redacted error boundary. No paid provider was used for tests. Native adapters unavailable in earlier milestones remain unavailable.

## Persistence and API

Migration `0006_power.sql` adds architecture metadata, typed per-entity records, normalized FK graph links, revision audit, immutable calculations/validation markers, approved baselines and issue reviews. The live graph is not one unstructured system JSON blob. Typed per-record payloads hold bounded nested quantities/scenario data; frozen calculation/baseline JSON is an audit snapshot. Existing project ownership/scoping and local-host/origin/client protections are retained.

All routes are below `/api/projects/{project_id}`:

| Method | Path | Purpose |
| --- | --- | --- |
| GET | `/power-workspace` | Prerequisites, inputs, history, schema/templates |
| GET/POST/PATCH | `/power-architecture` | Load/create/edit metadata and warning margin |
| GET/POST | `/power-records` | List/create typed sources, rails, converters, loads, modes, profiles, scenarios, paths, sequencing, batteries, charging |
| PATCH/DELETE | `/power-records/{id}` | Revision-checked edit / never-reviewed draft deletion |
| POST | `/power-records/{id}/review` | Rationale and revision-checked review |
| GET | `/power-records/{id}/history` | Original revisions and decisions |
| POST | `/power-architecture/suggest` | Atomic AI draft proposal |
| POST | `/power-architecture/calculate` | Persist deterministic estimate |
| POST | `/power-architecture/validate` | Calculate and mark current validation |
| GET | `/power-architecture/budget` | Latest calculation, including effective stale status |
| GET | `/power-architecture/battery-runtime` | Latest runtime estimates |
| GET | `/power-architecture/issues` | Latest engineering issues |
| POST | `/power-architecture/issues/{id}/review` | Human issue decision |
| POST | `/power-architecture/approve` | Acknowledged immutable baseline |
| GET | `/power-architecture/baseline` | Current baseline, or null |

The typed-record API is the shared CRUD equivalent of separate source/rail/load/scenario endpoints. Clients cannot set record IDs, review state, origin metadata or calculated results through input creation.

## Frontend and tests

The live page includes overview/configuration, React Flow graph, source/rail/converter/load/mode/profile/scenario/path/sequence/battery/charging registers and structured editors, scenario budget, battery analysis, formula details, evidence links, issue decisions and human approval/history. The graph has pan/zoom/fit, node/edge details and load/converter visibility controls. Node positions are generated presentation metadata. The dashboard shows current power, runtime, completeness, warnings and approval status.

Unit/API tests cover unit conversion, unknowns, efficiency, cascades, loss, margin, voltage, peak grouping, startup, battery runtime/sizing, source selection, overflow, prerequisites, IDs, reference scoping, AI output/error rollback, numeric evidence, revision history, database reopening and upstream invalidation. UI tests exercise graph/table rendering, structured input creation, scenarios, unknowns, warnings, formulas, approval and errors. Opt-in tests use the real Axum server with React/jsdom, including approval/reload/staleness and a seven-rail DAQ budget.

All synthetic values are software fixtures, not actual device specifications. Missing pulse, thermal, support-load and transition characterization remains visible in fixtures. No hardware feasibility conclusion follows from fixture success.

## Run on this machine

Normal application, terminal 1:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool"
cargo run -p pcb-server --locked
```

Terminal 2 (existing frontend dependencies are installed; this launcher works without npm on PATH):

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
./run-local.sh
```

Open `http://127.0.0.1:5173/#/power-architecture`. The normal API is port 3030 and database `data/pcb-architect.db`. Create/select a saved project, approve requirements, select its architecture, and approve its functional baseline before editing power inputs.

For disposable synthetic wearable and DAQ projects instead:

```sh
# Repository root, terminal 1; each invocation creates a new /private/tmp database.
cargo run -p pcb-server --example milestone6_smoke --locked
# frontend, terminal 2; stop any previous Vite instance first.
VITE_API_BASE_URL=http://127.0.0.1:3137 ./run-local.sh
```

The fixture logs its temporary database and two project IDs and uses a local mock AI. It never seeds the normal database. Restart it before repeatable integration runs. With Node/npm on PATH, normal checks are `npm run lint`, `npm test`, `npm run build`. With this machine's existing runtime, set:

```sh
NODE="$HOME/.cache/codex-runtimes/codex-primary-runtime/dependencies/node/bin/node"
# From frontend:
"$NODE" node_modules/eslint/bin/eslint.js . --max-warnings 0
"$NODE" node_modules/typescript/bin/tsc -b
"$NODE" node_modules/vitest/vitest.mjs run
"$NODE" node_modules/vite/bin/vite.js build
# Against a freshly started milestone6_smoke fixture only:
PCB_POWER_TEST_API_BASE_URL=http://127.0.0.1:3137 "$NODE" node_modules/vitest/vitest.mjs run src/test/power.integration.test.tsx
```

## Limits and remaining verification

AI SUGGESTION ≠ VERIFIED ELECTRICAL VALUE. CALCULATED ESTIMATE ≠ MEASURED RESULT. AVERAGE CURRENT ≠ PEAK CURRENT. BATTERY CAPACITY ≠ GUARANTEED RUNTIME. APPROVED POWER ARCHITECTURE ≠ VERIFIED HARDWARE.

No detailed transient/charging/thermal simulation, discharge-curve integration, component selection or physical verification is performed. Charging and support consumption need explicit load profiles. Source priority does not implement a controller. Manufacturer evidence must still be checked for the correct device, condition and parameter by an engineer. Invalidation is conservative; layouts are not persisted. UI registers use a common typed input view rather than separate part-selection workflows.

The requested native-browser visual walkthrough is pending due to the unavailable browser connection/Safari timeout. Automated real-API UI tests do not substitute for native layout, zoom/pan or screenshot inspection. Milestone 6 is not reported as fully signed off while that verification remains pending.
