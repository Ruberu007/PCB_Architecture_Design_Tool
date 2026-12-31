# PCB Architect AI

Plan a PCB step by step, from a product description to a final engineering package.

You write what the product must do. The app guides you through 8 stages: requirements, architecture, functional blocks, power, parts, checks and diagrams. AI can suggest drafts, but **you make every decision**.

![Home page with the next step and all stages](docs/images/readme/home.png)

> **Approved does not mean verified.** Your approval is a decision, not an engineering test. An AI answer never verifies anything. Unknown values stay "Unknown" until you enter them.

## Contents

- [What the app does](#what-the-app-does)
- [Quick start](#quick-start)
- [Your first project](#your-first-project)
- [Connect an AI model](#connect-an-ai-model)
- [Other ways to run it](#other-ways-to-run-it)
- [Settings](#settings)
- [For developers](#for-developers)
- [Current limits](#current-limits)
- [Documentation](#documentation)

## What the app does

```mermaid
flowchart LR
  A[1 · Requirements] --> B[2 · Architecture] --> C[3 · System design] --> D[4 · Components]
  D --> E[5 · Verification] --> F[6 · Traceability] --> G[7 · Diagrams] --> H[8 · Final package]
```

| Stage | What you do | Result |
| --- | --- | --- |
| **1. Requirements** | Describe the product. Check and approve each requirement. | Approved requirement list |
| **2. Architecture** | Collect manufacturer references (optional). Compare at least two architectures and select one. | Selected architecture |
| **3. System design** | Define functional blocks. Plan power sources, rails and loads. | Approved blocks, power budget and battery estimate |
| **4. Components** | Find candidate parts, compare them and choose the final parts. | Approved part selection |
| **5. Verification** | Check each requirement against evidence. Look for missing hardware. | Verification report |
| **6. Traceability** | Follow each requirement to its block, part, evidence and check. | Traceability matrix, as CSV or JSON |
| **7. Diagrams** | Create, arrange and approve five system diagrams. | Diagrams as SVG, PNG, JSON or CSV |
| **8. Final package** | Approve the final architecture and download it. | Engineering package as PDF, ZIP or JSON |

A stage opens when the stages before it are finished. If you change an earlier stage, the app asks you to review the later stages again. It does not delete your work.

## Quick start

**You need:** stable [Rust](https://rustup.rs) (edition 2024, developed with Rust 1.96), [Node.js 24 LTS](https://nodejs.org) and npm.

**1. Start the server.** In the project folder:

```sh
cargo run -p pcb-server
```

**2. Start the app.** In a second terminal:

```sh
cd frontend
npm ci
npm run dev
```

**3. Open <http://127.0.0.1:5173> in your browser.**

You do not need an API key to start. Your projects are saved on your computer in `data/pcb-architect.db`.

![Welcome page for a new user](docs/images/readme/welcome.png)

<details>
<summary>Something does not work?</summary>

| Problem | What to do |
| --- | --- |
| The page opens but cannot load data | Check that the server from step 1 is running, then select **Retry**. |
| `npm: command not found` | Install Node.js. If `frontend/node_modules` already exists, you can also run `cd frontend` and then `./run-local.sh`. |
| Port 3030 is already in use | Stop the other server. Only one server can use this port. |

</details>

## Your first project

1. On the home page, select **Describe your product**. Write in your own words, then select **Create project**.
2. Turn the text into requirements. Use AI, or add them yourself.
3. Open **Requirement list**. Check each requirement, then approve or reject it. You can approve several together.
4. Go back to **Home**. The blue box always shows your next step.

Each stage page has a **Help** button that explains the page in simple words.

**Requirement list:** check every requirement before you approve it.

![Requirement list with approved requirements](docs/images/readme/requirements.png)

**Power architecture:** the app calculates average and peak power from your inputs.

![Power architecture page with calculated power](docs/images/readme/power.png)

**System diagrams:** the app draws diagrams from your approved data. This one shows power distribution.

![Power distribution diagram from source to load](docs/images/readme/power-diagram.png)

**Final package:** approve the architecture, create the package and download it.

![Final package page with download buttons](docs/images/readme/final-package.png)

*The screenshots use example projects. The values are not real manufacturer data.*

## Connect an AI model

AI is optional. It can draft requirements and suggest architectures, blocks and power plans. Every suggestion is a draft that you must review.

1. Open **Settings → AI connection**.
2. Choose your provider and paste your API key.
3. Type the exact model name from your provider's model page.
4. Select **Save and test connection**.

![AI connection page](docs/images/readme/ai-connection.png)

| Provider | API key | Address |
| --- | --- | --- |
| OpenAI | Required | Filled in for you |
| Anthropic (Claude) | Required | Filled in for you |
| Google Gemini | Required | Filled in for you |
| OpenRouter | Required | Filled in for you |
| Ollama (on your computer) | Not needed | Filled in for you |
| Other OpenAI-compatible service | Depends on the service | You enter it, including `/v1` if the service needs it |

**Your key and your data**

- The key stays in the server's memory while the app is running. After a restart, enter it again.
- The key is never saved to the database, shown again or written to logs.
- AI requests send your project text to the provider you choose.
- Your provider can charge you for requests. The connection test is also a small request.

<details>
<summary>Technical details</summary>

- The endpoint must support non-streaming `POST <base_url>/chat/completions`. Anthropic and Gemini use their official OpenAI-compatible addresses. `CUSTOM` is listed but is not available yet.
- The connection test asks for one word and stops at 1,024 tokens. It sends `max_completion_tokens` to OpenAI and `max_tokens` to other providers. If the endpoint refuses that field, it retries once without a limit.
- Structured analysis waits up to 150 seconds.
- The default answer format is strict JSON schema. If your endpoint supports only JSON object mode, change it in **Advanced settings**. Anthropic accepts only strict JSON schema. The server checks every answer in both modes and does not save an invalid one.
- Saving replaces the whole AI configuration. The app keeps the stored key when only the model or answer format changes (`keep_api_key`). A new provider or address always needs the key again. Through the API, an empty key without `keep_api_key` clears it.
- `GET /api/ai/config` returns only `has_api_key`, never the key. Clearing the key from memory is best effort. It does not protect against memory inspection or copies made by HTTP libraries.

</details>

## Other ways to run it

### Desktop app

Install the [Tauri requirements](https://v2.tauri.app/start/prerequisites/) first. Then run:

```sh
cd frontend
npm ci
npm run desktop:dev
```

The desktop app starts its own server, so stop any other server on port 3030 first. It saves projects in your system's application data folder (`com.pcbarchitect.ai`), separate from the browser version. It does not use `PCB_PORT` or `PCB_DATABASE_URL`.

`npm run desktop:build` creates a program file. It does not create an installer yet.

### Demo without a server

```sh
cd frontend
npm ci
npm run dev:demo
```

The demo uses sample data and does not call the server. `npm run build:demo` creates static files for web hosting. The manual **Frontend demo preview** workflow can publish them to GitHub Pages. See [frontend details](docs/frontend.md).

## Settings

You do not need any of these settings for normal use.

| Variable | Default | Purpose |
| --- | --- | --- |
| `PCB_PORT` | `3030` | Server port. The server accepts connections only from your computer. |
| `PCB_DATABASE_URL` | `sqlite://data/pcb-architect.db` | Database file. The folder must already exist if you change it. |
| `PCB_CONFIG` | Not set | Path to a TOML file with AI settings, without the key. |
| `PCB_AI_API_KEY` | Not set | AI key. It is read only when `PCB_CONFIG` contains AI settings. |
| `PCB_SEARCH_API_KEY` | Not set | Brave Search key for automatic source and part search. |
| `PCB_SOURCE_REGISTRY` | Built-in list | Path to your own list of trusted sources. See [`config/trusted-sources.toml`](config/trusted-sources.toml). |
| `PCB_RESEARCH_LIMITS` | Built-in limits | Research limits as JSON. See [Milestone 3](docs/milestone-3.md). |
| `RUST_LOG` | `pcb_server=info,tower_http=info` | Server log level. |
| `VITE_API_BASE_URL` | `http://127.0.0.1:3030` in development | Server address for the frontend, without `/api`. |
| `VITE_DEMO_MODE` | Not set | `true` starts the demo without a server. A production build without `VITE_API_BASE_URL` also starts the demo. |
| `VITE_BASE_PATH` | `/` | Path prefix for static hosting. |

<details>
<summary>Load the AI settings at startup</summary>

Copy the example file, then edit the provider, address and model:

```sh
cp config/example.toml config/local.toml
export PCB_CONFIG="$PWD/config/local.toml"
```

Enter the key at a hidden prompt, so it does not stay in your shell history. This example is for zsh:

```sh
read -s 'PCB_AI_API_KEY?Provider API key: '
export PCB_AI_API_KEY
cargo run -p pcb-server
```

Git ignores `config/local.toml`. The server does not load `.env` files. If the configuration is not valid, the server stops without printing its contents.

</details>

> **Never put a key in** source code, a TOML file, a URL or a `VITE_*` variable. `VITE_*` values are public.

## For developers

| Folder | Contents |
| --- | --- |
| `crates/domain` | Engineering rules, calculations and data types |
| `crates/server` | HTTP API (Axum) and SQLite storage |
| `crates/ai-providers` | Connection to AI providers |
| `frontend` | React and TypeScript user interface |
| `desktop` | Tauri desktop app |
| `config` | Example AI settings and the trusted source list |
| `docs` | Design, API and milestone documents |
| `QA`, `QA2` | Test reports and evidence |

Run all checks before you commit:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked

cd frontend
npm ci
npm run lint
npm test
npm run build
```

The tests use separate databases and local mock providers. You do not need a real API key.

- **Linux:** the normal tests need no extra setup. Only the sample servers (`milestone…_smoke`, `serve_…_fixture`) write to `/private/tmp`, a macOS folder. Create it before you start them: `sudo mkdir -p -m 1777 /private/tmp`.
- **Desktop app:** it is not part of the main Rust workspace. Build the frontend, then run `cargo check --manifest-path desktop/Cargo.toml`.
- **Sample power projects:** run `cargo run -p pcb-server --example milestone6_smoke --locked`. Then, in `frontend`, run `VITE_API_BASE_URL=http://127.0.0.1:3137 npm run dev`.

## Current limits

- The app plans the design. It does not draw a schematic or PCB layout, and it does not replace electrical testing.
- Automatic part search needs a Brave Search key. Without it, add parts with **Manual Import**.
- The automated tests use mock AI providers, not paid ones.
- A complete wearable or data acquisition (DAQ) project with real parts has not been checked from start to finish. See the [Milestone 12 report](docs/milestone-12-report.md).
- The app is for one local user. It has no login, so an engineer name is a note, not proof of identity.
- The project list shows the 100 newest projects.
- There are no signed installers yet.

## Documentation

**Start here:** [Architecture](docs/architecture.md) · [API](docs/api.md) · [Frontend](docs/frontend.md) · [Test results](docs/validation.md) · [Milestone overview](docs/milestones.md)

| Topic | Guide | Report |
| --- | --- | --- |
| Requirements | [Milestone 2](docs/milestone-2.md) | [Report](docs/milestone-2-report.md) |
| Manufacturer references | [Milestone 3](docs/milestone-3.md) | [Report](docs/milestone-3-report.md) |
| Architecture comparison | [Milestone 4](docs/milestone-4.md) | [Report](docs/milestone-4-report.md) |
| Functional blocks | [Milestone 5](docs/milestone-5.md) | [Report](docs/milestone-5-report.md) |
| Power architecture | [Milestone 6](docs/milestone-6.md) | [Report](docs/milestone-6-report.md) |
| Candidate parts | [Milestone 7](docs/milestone-7.md) | [Report](docs/milestone-7-report.md) |
| Part selection | [Milestone 8](docs/milestone-8.md) | [Report](docs/milestone-8-report.md) |
| Requirement verification | [Milestone 9](docs/milestone-9.md) | [Report](docs/milestone-9-report.md) |
| Missing hardware check | [Milestone 10](docs/milestone-10.md) | [Report](docs/milestone-10-report.md) |
| Traceability | [Milestone 11](docs/milestone-11.md) | [Report](docs/milestone-11-report.md) |
| Diagrams and final package | [Milestone 12](docs/milestone-12.md) | [Report](docs/milestone-12-report.md) |
