# PCB Architect AI — 0.1.0 release candidate

A local engineering workspace for capturing product requirements and configuring a provider-neutral AI connection. The engineer retains final decision authority. No engineering claim is verified by an AI response.

Implemented: structured power architecture, source/rail/converter/load/scenario planning, deterministic Rust budgets and battery estimates, electrical provenance, power review and immutable baselines, plus selected-architecture functional decomposition, functional blocks/hierarchy/dependencies/interfaces, requirement allocation, missing/supporting-function review and versioned human functional baselines, plus evidence-based system architecture comparison, composite candidates, mandatory eligibility, preliminary feasibility, configurable weighted scoring, risk review, structured AI recommendations and versioned human selection, plus source discovery, trusted public HTML/PDF retrieval, grounded evidence, requirement coverage, engineer review, reference architecture candidates, and persisted typed requirements, structured AI extraction, missing-information/ambiguity/assumption review, engineer approval and baseline APIs, plus the existing Rust workspace, Axum/Tokio API, SQLite projects, modular `AiProvider` trait, one OpenAI-compatible protocol adapter, manual provider configuration, connection testing, React/TypeScript integration, a Tauri desktop shell, structured errors, tracing, and automated tests.

The complete engineering frontend foundation is implemented: all workflow pages, tables, engineer decisions, traceability panels, and React Flow diagrams. Requirements and Engineering Requirements use the real Milestone 2 backend for live projects. Reference Architectures now uses the real Milestone 3 research backend. Architecture Comparison now uses the real Milestone 4 backend; Functional Blocks now uses the live Milestone 5 backend. See [Milestone 5 architecture and operation](docs/milestone-5.md) and the [31-point validation report](docs/milestone-5-report.md). Power Architecture now uses the live Milestone 6 backend; see [power architecture and operation](docs/milestone-6.md) and the [37-point report](docs/milestone-6-report.md). Native-browser visual verification remains pending. Component Recommendations now uses the live Milestone 7 backend for saved projects: real document retrieval, exact-part identity, grounded parameter review, compatibility matrices, comparison and reviewed candidate baselines. See [Milestone 7 operation](docs/milestone-7.md) and the [37-point status report](docs/milestone-7-report.md) for validation and outstanding work. Human Component Selection now uses the live Milestone 8 backend: reviewed candidate choices, quantities/instances, many-to-many allocation, alternatives, decisions, integration and power review, controlled exceptions and immutable approval revisions. See [Milestone 8 operation](docs/milestone-8.md) and [34-point status report](docs/milestone-8-report.md). Requirement Verification now uses the live Milestone 9 backend: scoped plans and mappings, deterministic checks, evidence/calculation inspection, coverage, asynchronous runs, human review/exceptions and immutable report revisions. See [Milestone 9 operation](docs/milestone-9.md) and [38-point implementation report](docs/milestone-9-report.md). Hardware Completeness is now available within Verification: evidence-traced functions/dependencies, deterministic investigations, engineer review, resolution proposals, immutable assessments and change detection. See [Milestone 10 operation](docs/milestone-10.md) and [40-point report](docs/milestone-10-report.md). Engineering Traceability now projects M2–M10 records into a live matrix and typed graph, with forward/backward paths, component justification, dry-run impact, reviews, versioned assessments and CSV/JSON exports. See [Milestone 11 operation](docs/milestone-11.md) and [43-point report](docs/milestone-11-report.md). Full milestone acceptance remains pending native-browser and complete real-part wearable/DAQ verification. See [Milestone 4 architecture and workflow](docs/milestone-4.md) and the [30-point validation report](docs/milestone-4-report.md). See [Milestone 3 research and operation](docs/milestone-3.md) and [validation report](docs/milestone-3-report.md). See [Milestone 2 architecture and workflow](docs/milestone-2.md) and [frontend architecture and operation](docs/frontend.md).

System Diagram now uses live M2–M11 source records for versioned diagrams, layout/review, final architecture baselines and SVG/PNG/JSON/CSV/PDF/ZIP engineering handoff. See [Milestone 12 operation](docs/milestone-12.md) and [52-point implementation report](docs/milestone-12-report.md). Full acceptance remains pending the native-browser and complete wearable/DAQ checks documented there.

## Release artifacts and user guides

See [release validation](PCB_Architect_AI_Release/Release_Validation_Report.md), [build/signing instructions](PCB_Architect_AI_Release/Build_Instructions.md), and the illustrated guides under `PCB_Architect_AI_Release/Documentation`. Native platform status is explicit; prepared CI does not imply an installer was built/tested. No public hosted site or automatic updater is enabled. Desktop installers, when validated for your platform, require no Rust/Node/Python or manual backend startup.

## Run in a browser

Prerequisites: current stable Rust (edition 2024; developed with Rust 1.96), Node.js 24 LTS, and npm. Desktop additionally needs the [Tauri platform prerequisites](https://v2.tauri.app/start/prerequisites/).

From the repository root:

```sh
cargo run -p pcb-server
```

In another terminal:

```sh
cd frontend
npm ci
npm run dev
```

If this machine reports `npm: command not found`, the checked-in dependencies can run using `cd frontend` then `./run-local.sh`. It uses Node on PATH or the installed Codex Node runtime, without downloading packages. On a clean checkout, install Node/npm and run `npm ci` first. For isolated synthetic M6 wearable and DAQ projects use `cargo run -p pcb-server --example milestone6_smoke --locked` and `VITE_API_BASE_URL=http://127.0.0.1:3137 ./run-local.sh` in frontend.

Open <http://127.0.0.1:5173>. The API listens on `127.0.0.1:3030`; projects persist in `data/pcb-architect.db`. No API key is needed to create projects. Enter provider settings in the UI, save, then test the connection. An initial page-load failure has a Retry button.

## Run as a desktop app

```sh
cd frontend
npm ci
npm run desktop:dev
```

The Tauri shell embeds the existing Rust API, reserves a dynamic loopback port, requires a per-launch authorization token, probes health before creating the window, and stops its server on exit. A data-directory lock prevents duplicate desktop instances. Projects use the OS per-user application-data directory under `com.pcbarchitect.ai`, separate from the browser development database; existing-data launches create a consistent SQLite backup before migrations. No development database is imported automatically.

From `desktop/`, run the installed Tauri CLI (`node ../frontend/node_modules/@tauri-apps/cli/tauri.js dev` or `build`). Installer targets are configured; signing/notarization is not implied. See the release report for actual artifacts and tested platforms. The desktop crate remains excluded from the core workspace; validate it separately with `cargo check --manifest-path desktop/Cargo.toml` after building frontend assets. Windows x64 EXE/MSI and Linux x64 AppImage/DEB/RPM candidates are now built; installed NSIS and DEB lifecycle checks passed on native CI runners. See [native platform validation](PCB_Architect_AI_Release/Native_Platform_Validation.md) for exact acceptance and security limits. macOS Intel still requires its native runner.

## AI configuration

Choose the provider, full API base URL (including `/v1` if required), and exact model name. Nothing chooses a model or supplier for you.

| Provider setting | Implemented support |
| --- | --- |
| `OPENAI`, `OPENROUTER`, `OLLAMA`, `OPENAI_COMPATIBLE` | Configurable Responses or Chat Completions protocol adapter |
| `ANTHROPIC`, `GOOGLE_GEMINI`, `CUSTOM` | Recognized, unavailable until a native adapter is added |

Choose **Responses** (`POST <base_url>/responses`) or **Chat Completions** (`POST <base_url>/chat/completions`) explicitly. The supplied base path is preserved; the app never inserts `/v1`, silently switches models/providers, or automatically falls back. New UI settings default to Responses; existing saved configurations retain Chat Completions until edited. `gpt-5.5-pro` requires Responses. See [provider protocols and diagnostics](docs/provider-protocols.md).

Use **List models** to call `GET <base_url>/models`, then **Test connection** for a plain-text generation test. A successful plain-text test unlocks the separate structured JSON test. Every diagnostic shows the exact request URL, method, upstream HTTP status and bounded failure body with the configured key redacted. Catalog visibility does not prove generation/endpoint support. Generation tests can incur charges, including reasoning tokens. Responses test budgets default to 4096 output/reasoning tokens; timeout defaults to 180 seconds and can be set to 5–600 seconds. Tests never send project text. No live paid provider was used in automated tests.

**Standalone/browser-server UI settings are session-only.** Desktop UI settings and keys use the operating-system credential store with no plaintext fallback. A saved OS entry takes precedence; explicit PCB_CONFIG/PCB_AI_API_KEY startup configuration is preserved when no OS entry exists. Use Remove saved provider to remove stored credentials.

For the standalone server, Saving replaces the entire configuration, including the key. Re-enter the key when saving; an empty key explicitly clears it. The frontend clears the password field after submission and never writes it to browser storage. The backend never serializes the credential, stores it in SQLite, or returns it in errors. `GET /api/ai/config` exposes only `has_api_key`. Keys remain in backend process memory while in use; zeroization is best effort and is not a guarantee against memory inspection or copies made by HTTP libraries.

For repeatable startup, copy `config/example.toml` to ignored `config/local.toml`, edit the non-secret fields, and supply the key through the process environment:

```sh
export PCB_CONFIG="$PWD/config/local.toml"
# Set PCB_AI_API_KEY through your shell's hidden prompt or secret manager.
cargo run -p pcb-server
```

In zsh, a hidden prompt avoids putting a literal key in shell history:

```sh
read -s 'PCB_AI_API_KEY?Provider API key: '
export PCB_AI_API_KEY
```

Backend `.env` files are not automatically loaded. Vite loads public frontend mode files; credential-bearing local overrides remain ignored. Never put credentials in `VITE_*`, TOML, source code, or a URL. `PCB_AI_API_KEY` is read only when `PCB_CONFIG` supplies an AI configuration. With no `PCB_CONFIG`, the app starts unconfigured. Invalid startup configuration fails without printing its contents.

| Variable | Default / purpose |
| --- | --- |
| `PCB_CONFIG` | Optional path to a non-secret TOML configuration |
| `PCB_AI_API_KEY` | Optional backend-only credential; required for OpenAI/OpenRouter |
| `PCB_DATABASE_URL` | `sqlite://data/pcb-architect.db`; custom parent directories must exist |
| `PCB_PORT` | `3030`; standalone server always binds IPv4 loopback |
| `RUST_LOG` | `pcb_server=info,tower_http=info` for standalone server |
| `VITE_DEMO_MODE` | `true` enables frontend-only preview; no API calls |
| `VITE_BASE_PATH` | `/`; static hosting asset prefix |
| `VITE_API_BASE_URL` | Public API root without `/api`; development defaults to `http://127.0.0.1:3030`; desktop injects its runtime address/token |

Requirement analysis sends the submitted product text to your configured provider, can incur charges, and saves only unapproved, unverified drafts. The engineer must review each requirement. **ENGINEER APPROVED ≠ ENGINEERING VERIFIED.**

Structured extraction defaults to strict JSON schema. If your compatible endpoint supports only JSON object mode, select that explicitly in AI Settings. Backend schema and semantic validation apply in both modes; unsupported/invalid output is not saved. No native Anthropic/Gemini adapter was added.

The connection test makes a real, small completion request to the saved model and can incur charges. It sends only a connection probe, not project requirements. Success means the selected model responded; it does not verify model quality or engineering facts.

## Validation

```sh
cargo fmt --all -- --check
cargo check --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cd frontend
npm ci
npm run lint
npm test
npm run build
```

Tests use isolated SQLite databases and local mock providers. They cover project validation, persistence, verification-state injection, provider configuration, protocol requests, credential redaction, unsafe URLs, redirects, malformed/oversized responses, upstream errors, and browser-origin protection. No real credentials are needed.

See [architecture](docs/architecture.md), [API contract](docs/api.md), [validation results](docs/validation.md), and [next milestone](docs/milestones.md). GitHub Actions configuration is included; remote creation and publishing are not performed.

## Frontend-only preview

```sh
cd frontend
npm ci
npm run dev:demo
```

For static assets, run `npm run build:demo`. Hash routing supports static hosting. The manual GitHub Pages workflow builds only the demo; it does not host the Rust API. Enable Pages with GitHub Actions after pushing the repository, then run **Frontend demo preview**. Nothing has been published. A production build without an API URL safely enters preview mode. See [frontend details](docs/frontend.md) for deployment limitations and integration checks.
