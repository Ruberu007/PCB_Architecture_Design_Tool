# Project validation

## Milestone 2 — 2026-10-14

Validated the persisted requirements workflow using Rust, Vitest, a disposable SQLite database, real Axum API, and local mock AI providers. No paid/live AI call or real API credential was used.

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | Passed |
| `cargo check --locked` | Passed |
| `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | Passed |
| `cargo test --workspace --locked` | Passed: 34 tests (7 adapter, 9 domain, 1 schema, 5 foundation API/storage, 12 extraction/service/API/storage), plus doc tests |
| `cargo check --manifest-path desktop/Cargo.toml --locked` | Passed |
| Frontend lint / format check | Passed |
| Frontend tests with `PCB_TEST_API_BASE_URL=http://127.0.0.1:3031` | Passed: all 39 tests across 7 files, including 2 real Rust API integration tests |
| Frontend tests without a real API URL | Passed: 37 isolated tests; 2 integration tests intentionally skip |
| Production / demo-subpath / desktop frontend builds | Passed |
| Browser extraction lifecycle | Passed: configure/test provider, create project, analyze, render requirements/gaps/ambiguity/inference, inspect/edit/review, manual add, approved register, reload, stable IDs |
| Browser additional review lifecycle | Passed: persisted answers, assumption conversion, explicit approval, soft deletion, next ID without reuse, manual follow-up, project isolation and reload |
| Invalid provider result | Controlled error and no new persisted extraction records |
| Credential checks | Password field cleared; no credential in configuration/requirements API responses; escaped JSON credential echoes rejected in adapter tests |
| Responsive live register checks | Passed at widths 1920, 1440, 1080, and 768; no document overflow |
| axe default live requirements/baseline page checks | No detected WCAG A/AA violations |
| Browser runtime | No uncaught JavaScript errors |

Backend tests required approved local socket access for mock provider servers. UI integration used only `/private/tmp/pcb-milestone2-e2e-20261014.db` on port 3031, leaving the normal project database untouched. Browser evidence and scripts are in ignored `build/milestone2-*.png`, `build/milestone2-*-results.json`, and `build/milestone2-*.cjs`. Temporary Playwright/axe tooling is outside the repository. Both temporary application servers were stopped after validation.

This was browser-driven end-to-end validation with mocked AI and real persistence, not a live model quality evaluation. Exact source matching does not validate interpretation correctness. Conflict checking handles directly comparable scalar constraints only; no electrical/physical feasibility is established. Re-analysis appends drafts rather than reconciling duplicates. UI requirement edits/review now persist; project identity metadata and future-stage demos retain their Milestone 1 boundaries. Native GUI interaction, other browsers, full screen-reader audits, and GitHub hosting were not retested. Milestone 3 has not started.

See [Milestone 2 architecture and operation](milestone-2.md).

## Frontend completion audit — 2026-10-14

The complete frontend foundation was already present when this audit began. Existing Rust code, API routes, frontend architecture, and demo workflows were preserved. Changes restore complete requirement drafts from session history, handle malformed API error envelopes, serialize AI refresh/save/test operations, and improve secondary text/status color contrast. No Milestone 2 backend was added.

| Check | Result |
| --- | --- |
| Clean `npm ci --offline` using the existing npm cache | Passed; lockfile preserved |
| `npm run lint` / `npm run format:check` | Passed |
| Frontend tests including disposable real Rust API and local mock provider | Passed: 34 tests across 6 files |
| `npm run build` | Passed after the final palette changes |
| `npm run build:demo` with `/pcb-architect-preview/` asset prefix | Passed |
| `npm run build:desktop` | Passed |
| `cargo fmt --all -- --check` / `cargo check --locked` | Passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed |
| `cargo test --workspace --locked` | Passed: 13 tests, plus doc tests |
| Chromium page/viewport checks | Passed: 70 checks, 14 routes at 2560/1920/1440/1080/768 pixel widths; no document overflow |
| Chromium sidebar and diagram interaction checks | Passed: 13 navigation links, auto layout, fit view, node details, power/interface visibility |
| Demo network isolation and browser runtime | No application API requests or uncaught JavaScript errors |
| axe WCAG 2 A/AA and 2.1 AA checks | No detected violations on the 14 default page views after contrast fixes |

The sandbox initially prevented backend mock servers from binding loopback sockets. The same tests passed with approved local socket access. Frontend integration used port 3031 and a disposable `/private/tmp/pcb-ui-validation-20261014.db` database; no real credentials or paid provider were used. Temporary browser tooling was installed outside the repository. Local screenshots, QA scripts, and JSON results are in ignored `build/frontend-validation-2026-10-14/`.

GitHub Pages has not been published or tested remotely. Native desktop execution and installer packaging were not revalidated during this audit. Browser tests used Chromium; manual screen-reader testing, other browsers, and complete dialog-state accessibility audits remain outstanding. Engineering edits, metadata, decisions, and revision history remain session-only. Live engineering stages correctly show unavailable data rather than inheriting demo results. Backend project saves create new records because no update endpoint exists. Anthropic/Gemini native adapters remain unavailable in the existing backend.

## Earlier validation — 2026-10-11

Validated on 2026-10-11 on macOS arm64 with Rust 1.96.0 and Node 24.21.0.

| Check | Result |
| --- | --- |
| `cargo fmt --all` and subsequent `--check` | Passed |
| `cargo check --locked` | Passed |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Passed, no warnings |
| `cargo test --workspace --locked` | Passed: 13 tests (3 domain, 5 adapter, 5 API/storage) |
| `npm run lint` | Passed, zero warnings |
| `npm run format:check` | Passed |
| Frontend tests with `PCB_TEST_API_BASE_URL` | Passed: 28 tests, including two real Rust API integration tests using a local mock AI provider |
| `npm run build` / `build:demo` / `build:desktop` | Passed: TypeScript and Vite production builds |
| Demo build with `/pcb-architect-preview/` asset prefix | Passed; static hash routing and prefixed asset paths |
| `cargo check --manifest-path desktop/Cargo.toml --locked` | Passed |
| `cargo clippy --manifest-path desktop/Cargo.toml --all-targets --locked -- -D warnings` | Passed |
| `npm run desktop:build -- --debug` in `frontend` | Passed; executable at `desktop/target/debug/pcb-architect-desktop` |
| Live HTTP health and provider catalog | Passed; temporary server stopped afterward |
| Git ignore rules | Credentials, local config, SQLite data, and generated build directories ignored |

The desktop debug executable was rebuilt successfully with the completed UI and explicit desktop API mode. Dependency lockfiles are included for both Rust builds and npm.

The shell had no Node on PATH. The app-bundled Node failed to load a native Rollup module due to macOS library-validation restrictions. An official Node 24 runtime was downloaded to a temporary directory and verified against the official SHA-256 manifest; builds passed with that runtime. Install Node normally to use the README commands in a fresh terminal.

Visual browser testing was unavailable: the Browser runtime reported no connected browsers. The native executable was built but not launched interactively. No live paid AI provider or real API key was used; protocol behavior was tested against local mock HTTP services. Windows/Linux desktop builds and installer packaging were not tested. GitHub Actions is supplied but has not run remotely.

At the time of the earlier Milestone 1 validation, Milestone 2 had not started. See the current Milestone 2 results above.

## Frontend integration reproduction

Use a disposable backend database so test projects and mock AI settings do not alter your workspace:

```sh
PCB_DATABASE_URL=sqlite:///private/tmp/pcb-frontend-integration.db cargo run -p pcb-server --locked
```

In another terminal:

```sh
cd frontend
npm ci
npm run lint
npm run format:check
PCB_TEST_API_BASE_URL=http://127.0.0.1:3030 npm test
npm run build
```

Without `PCB_TEST_API_BASE_URL`, the 37 isolated UI/unit tests run and the two real-server integration tests skip. The integration tests configure a local mock provider and create test projects; use a disposable database and server. The temporary backend used during development was stopped after validation. No browser storage is used for credentials or engineering state.

## Milestone 3

See [Milestone 3 implementation and validation report](milestone-3-report.md) for the research test matrix, public HTML/PDF smoke test, isolated browser walkthrough, supported providers and explicit limits. Automated tests use mocks and do not spend paid AI/search credits.


## Milestone 4 validation — 2026-10-18

Rust65 passing tests plus1 existing ignored public-network smoke test; frontend48 standard tests plus2 opt-in real-API tests passed; fmt/check/strict Clippy/lint/TypeScript/Vite and desktop check passed. Browser tested explicitly synthetic fixtures and a local mock provider, including persisted selection, reload, stale requirement edits and project switch. Initial parallel frontend startup timeouts resolved with one test worker; no assertions removed. See the [30-point report](milestone-4-report.md).


## Milestone 5 validation — 2026-10-18

Rust78 passing tests plus1 existing ignored public-network test; frontend54 standard plus2 opt-in real-API tests passed; fmt/check/strict Clippy/lint/TypeScript/Vite and desktop check passed. Synthetic browser fixture verified generation/review, real graph, evidence-linked missing charging allocation, acknowledged baseline/reload/staleness and project isolation. No paid AI service or real product verification. See [31-point report](milestone-5-report.md).

## Milestone 6 — 2026-10-21

Power architecture implementation adds deterministic unit/graph/battery coverage, API/provenance/AI/reopening/invalidation coverage, normal UI tests and opt-in real-API wearable/DAQ UI tests. Full results and explicit limits are recorded in the [37-point report](milestone-6-report.md). Native-browser visual verification remains pending because no browser connector was available and Safari attachment timed out. Automated React/jsdom tests do not imply a successful native-browser walkthrough or verified hardware.
