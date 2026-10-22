# Frontend foundation

## Architecture

The existing Rust workspace remains intact: `pcb-domain` owns project invariants, `ai-providers` owns provider adapters, and `pcb-server` owns Axum routes and SQLite storage. Tauri embeds the same server. Milestone 1 established the desktop-first engineering workspace. Milestone 2 now adds persisted requirements extraction and engineer review; see [Milestone 2](milestone-2.md).

React 19, TypeScript, Vite, Tailwind 4, Lucide, React Router hash routing, and React Flow form the UI. Locally owned shadcn-style Button primitives use Radix Slot/CVA; accessible dialogs use Radix Dialog. `api/` centralizes transport and existing DTOs; `types/` supplies future engineering contracts; `hooks/` owns session state; `data/demo/` contains every synthetic fixture. `components/` separates common, engineering, layout, and graph components. Graph pages load lazily.

## Pages and reusable UI

All 14 routes are implemented: Dashboard, Requirements, Engineering Requirements, Reference Architectures, Architecture Comparison, Functional Blocks, Power Architecture, Components, Component Selection, Verification (including missing components), Traceability, System Diagram, AI Settings, and Project Settings.

Reusable UI includes the application shell, status/trust badges, filters, tables, panels, metrics, accessible detail sheets, requirement editor, evidence links, component details, demo boundary, typed graph canvas, and custom engineering nodes. Engineering decisions are explicit: architecture selection requires confirmation; component selection permits one candidate per block. AI recommendations and engineer selections have separate badges. Approval never changes evidence to verified.

## Actual integration

The frontend uses only existing routes:

| Route | Use |
| --- | --- |
| `GET /api/projects` | Project selector |
| `GET /api/projects/{id}` | Typed client method available; current selector uses list results |
| `POST /api/projects` | Save natural-language requirements as a new project |
| `GET /api/ai/providers` | Provider catalog and adapter availability |
| `GET /api/ai/config` | Non-secret configuration |
| `PUT /api/ai/config` | Replace session configuration and write-only key |
| `POST /api/ai/test` | Explicit connection probe |

Transport adds the backend's required `X-PCB-Client: desktop-v1` marker, a timeout, and stable error handling. Saving configuration is not a successful connection test. Keys use a password field, clear on submission, and never enter browser storage. Empty keys clear the backend credential. No paid provider was used in testing.

The backend now persists structured requirement analyses, edits, review decisions, gaps, and an approved baseline. A shared project-scoped requirements session drives the two live requirements pages, dashboard counts, and sidebar readiness. The dedicated requirement form, table, provenance panel, and issue views preserve the existing engineering design.

The backend still has no project identity update/revision API: saving an existing draft creates another project. Session input history groups related project saves, but project revision lineage remains unavailable. Structured analysis source text and requirement decisions are persisted. General project metadata and later-stage demo edits/decisions remain session-only. Saving a project never analyzes requirements or calls AI.

## Demo limits

Stages 01–05 use live requirements, research, architecture comparison and functional architecture APIs. Stages 06–11 remain previews; no detailed power calculation, verification, missing-component detection or full traceability backend is implemented. Live projects show unavailable later stages and offer an explicit switch to the demo, rather than inheriting sample results.

Fixtures contain synthetic candidates without real manufacturers, part numbers, or evidence URLs. Unknown electrical values remain unavailable; the 3.3 V value is a product target, not a verified specification. Verification PASS/FAIL samples are visibly demo and their method is NOT_RUN. No source or component evidence is VERIFIED. Human selections and explanatory exceptions cannot promote evidence or complete engineering stages. Demo analysis, real research, and export are disabled placeholders; saved live projects can use actual requirement analysis. Demo sessions make no API calls.

## Environment and commands

Use Node 24 LTS and stable Rust. From the repository root:

```sh
cargo run -p pcb-server --locked
```

In another terminal:

```sh
cd frontend
npm ci
npm run dev
```

Development opens at `http://127.0.0.1:5173`. Public `.env.development` configures the local API. For a backend-free preview, use `npm run dev:demo`. For Tauri, stop the standalone server and run `npm run desktop:dev`; `npm run desktop:build -- --debug` builds the executable. Desktop mode explicitly supplies the loopback API setting and retains the existing CSP.

| Public variable | Purpose |
| --- | --- |
| `VITE_API_BASE_URL` | API origin/root without `/api`; never a provider credential |
| `VITE_DEMO_MODE` | `true` disables all API calls and uses preview mode |
| `VITE_BASE_PATH` | Asset prefix, default `/`, e.g. `/repository-name/` |

Vite variables are build-time settings. `.env.example` documents them. Use ignored `.env.local` or `.env.production.local` for local overrides. Never put AI secrets in any `VITE_*` variable. An absent API URL safely enables demo mode. The existing backend remains a single-user loopback service with local origin guards; changing the frontend URL alone does not make it remotely deployable.

## GitHub Pages

`.github/workflows/frontend-preview.yml` is manual. It runs lint/tests, builds `build:demo` with the configured Pages asset prefix, and deploys only frontend assets. HashRouter keeps route navigation compatible with static hosting. The workflow forces demo mode and an empty API URL: it neither probes visitors' local services nor publishes keys. The Rust backend cannot run in Pages.

No remote or deployment was created. After pushing, select **GitHub Actions** as the Pages source and manually run **Frontend demo preview**. A subpath production build and local browser rendering were checked. Hosted workflow execution remains untested.

## Validation and next step

See [validation](validation.md). Automated tests exercise every route, navigation, filtering, approval boundaries, human selections, keyboard detail sheets, demo isolation, transport errors, graph layout preservation, and the existing real project/AI APIs with a local mock provider. They do not establish responsive viewport appearance.

On 2026-10-14, headless Chromium checked all 14 routes at widths of 2560, 1920, 1440, 1080, and 768 pixels, sidebar navigation, diagram layout/fit controls, node details, and connection visibility. No document overflow, runtime errors, or demo API requests occurred. Automated axe WCAG A/AA checks passed on all 14 default page views after correcting secondary text and badge contrast. These checks do not establish full accessibility compliance or replace manual assistive-technology testing.

Requirement history restores name, description, and requirement text together. AI refresh operations cannot overlap configuration updates or connection probes. Malformed HTTP error envelopes retain a stable `ApiError` rather than throwing an unrelated runtime error. Regression tests cover each behavior.

Milestones 3 and 4 are now implemented; Milestone 5 is implemented; Milestone 6 requires separate authorization.

## Live Milestone 3 research

`ReferenceArchitecturesPage` now renders the real `ResearchWorkbench` for saved projects, with a separately preserved `DemoReferenceArchitecturesPage` for demo mode. `types/research.ts`, `api/research.ts` and `useResearchWorkspace.ts` own typed data, transport, abort handling and session polling. The route is loaded lazily. Sources, evidence, coverage, candidates and session/query history have independent views; detail dialogs expose provenance, quotes and review actions. Failure messages appear inside open dialogs, and project-keyed mounts prevent prior-project data from leaking during switches. Stages after Functional Blocks remain demonstration-only. See [research workflow](milestone-3.md).


## Milestone 4 live architecture workflow

Saved projects use the real Architecture Comparison API workbench, coverage/criteria/matrix/risk/AI/selection tabs, dashboard summary and M3 handoff. Demo remains separate. See [frontend workflow](milestone-4.md#frontend-and-operation).


## Milestone 5 live functional workflow

The project-keyed live FunctionalWorkbench, backend-driven React Flow graph, inspector forms, requirement allocation, issues, explicit approval and stale baseline history replace saved-project demo behavior. DemoFunctionalBlocksPage remains isolated. Dashboard reads real functional metrics. See [frontend and React Flow](milestone-5.md#frontend-and-react-flow).
