# Milestone 7: component recommendation workbench

Status: implementation and automated checks are available; full milestone acceptance remains pending the limitations in the [status report](milestone-7-report.md). Candidates never become final component selections in this milestone.

Run the ordinary application in two terminals:

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool"
cargo run -p pcb-server --locked
```

```sh
cd "/Volumes/Mili External/PCB Tools for Design/PCB_Architecture_Design_Tool/frontend"
./run-local.sh
```

Open `http://127.0.0.1:5173/#/components`. `run-local.sh` uses installed Node/dependencies, including the local Codex runtime when npm is absent. On a clean machine install Node/npm and run `npm ci` first.

Select a saved project with a current selected architecture, approved functional baseline and approved power baseline. Historical candidates remain inspectable when prerequisites become stale. The demo is separate and does not supply live candidates.

1. Choose a functional block and **Search Components** to inspect generated criteria. Requirements, interfaces and power baseline provide constraints; unmapped text remains NOT VERIFIED. Manufacturer preferences and additional engineer criteria are explicit.
2. Configure `PCB_SEARCH_API_KEY` for the existing Brave Search provider or use **Manual Import** with the actual manufacturer, exact orderable MPN and public manufacturer/distributor document URLs. No search provider means automatic discovery is unavailable; manual URL retrieval still works. AI configuration remains in the existing AI Settings page.
3. Research runs in the backend with bounded sources, queries, document bytes, parse/AI timeouts and shared concurrency limits. Progress, partial errors and cancellation remain visible. A discovered URL or search snippet is never identity/specification evidence.
4. Inspect **Datasheet / Evidence / Review**. Identity requires exact MPN text in a fetched authoritative document, including ordering suffixes. Related-family documents are retained as project sources but cannot support a candidate unless they independently establish its exact identity. Fetched titles and short technical headings retain locators.
5. Add or correct parameters using actual stored chunks, exact excerpts, units, min/typ/max and conditions. All parameters start pending review. Review separately; absolute maximum is excluded from recommended operating checks. Typical current is not a guaranteed maximum. A reviewed parameter does not constitute physical verification.
6. Evaluate candidates and compare matrices. Critical unknowns prevent eligibility; a mandatory failure cannot be averaged away. Explicit ranking weights apply only to known supported checks. Price, stock and lead time are UNKNOWN because no distributor integration is configured.
7. Generate an AI recommendation only from current candidate evaluations and reviewed evidence. Unknown IDs and positive recommendations for failing/insufficient candidates are rejected. Engineer review/rejection/investigation and rationale remain separate.
8. Record a reviewed candidate baseline. This freezes candidate decisions, component/parameter/source snapshots, identity evidence, evaluations, rankings and upstream references. New inputs make historical outputs stale. It does not select an MPN or edit the approved power architecture; reviewed power parameters produce future update proposals only.

## Implementation boundaries

`pcb-domain::components` contains typed values/units/conditions and the deterministic compatibility/ranking engine. `pcb-server::components` contains planning, retrieval/orchestration, persistence, review and recommendation guards. Migration `0007_components.sql` uses project-scoped normalized tables and existing ID counters.

The M3 search/fetch/parser/trust registry, shared EngineeringSource/EngineeringEvidence models, structured AI provider, schema validator and concurrency gates are reused. Downstream source/evidence snapshots have component tables because adding M7 sources to M3 tables would invalidate the approved M3–M6 input fingerprints. This namespace separation preserves upstream baselines while retaining the same provenance models and parser behavior.

All endpoints below are under `/api/projects/{project_id}` and retain the existing local API request/origin policy.

| Method | Path | Purpose |
|---|---|---|
| GET | `/component-workspace` | Current inputs, historical outputs and prerequisite state |
| POST | `/component-search-plans` | Derive and persist search criteria |
| POST | `/component-research` | Start bounded research from a plan |
| GET / POST | `/component-research/{id}` / `/{id}/cancel` | Progress / cancellation |
| POST | `/components/import` | Exact-part manual import and retrieval |
| GET | `/components`, `/components/{id}` | Candidate identities |
| GET / POST | `/components/{id}/parameters` | Inspect / add grounded parameters |
| PATCH | `/components/{id}/parameters/{parameter_id}` | Revision-checked correction |
| POST | `/component-parameters/{id}/review` | Explicit parameter decision |
| GET | `/components/{id}/evidence`, `/component-sources/{id}/chunks` | Provenance |
| GET / POST | `/components/{id}/compatibility` / `/components/{id}/evaluate` | Results / deterministic evaluation |
| GET / POST | `/component-candidates` / `/{id}/review` | Candidate list / review, rejection or investigation |
| GET / PUT | `/component-comparison` / `/component-ranking` | Comparison / explicit weights |
| GET / POST | `/component-recommendations` / `/generate` | Saved / new AI recommendation |
| POST | `/component-candidate-baselines` | Immutable reviewed alternatives |

## Disposable real-document check

```sh
cargo run -p pcb-server --example milestone7_smoke --locked
# frontend terminal:
VITE_API_BASE_URL=http://127.0.0.1:3137 ./run-local.sh
```

Run `python3 scripts/milestone7_live_check.py` from the repository root while the fixture server is running to import the two real test identities and write the retrieval log. It refuses projects without the synthetic fixture label.

This creates new temporary SQLite projects with explicitly synthetic wearable/DAQ planning baselines. It seeds no component facts or manufacturer documents. Its local AI returns no electrical specifications and no positive recommendation. Import actual exact parts and URLs through the UI; real documents are fetched by the production fetch/parser path. The recorded [live check](milestone-7-live-check.json) is an identity/retrieval check, not project suitability or hardware verification. Official GNSS and ADC documents remain authoritative only for claims actually quoted and reviewed.

Automated checks use `cargo test --workspace --locked`, strict Clippy, TypeScript, ESLint, Vitest and Vite. The optional React/real-Axum test uses `PCB_COMPONENT_TEST_API_BASE_URL=http://127.0.0.1:3137` with `vitest run src/test/components.integration.test.tsx` after importing the two real-document check candidates. It changes only the disposable fixture. Native-browser visual verification remains outstanding.
