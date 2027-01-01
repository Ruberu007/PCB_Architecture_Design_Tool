# PCB Architect AI

Plan a PCB with AI, from a product description to a final engineering package.

You write what the product must do. **The AI does the work in every stage. You check the result and approve it.**

![The AI prepared the requirements and waits for approval](docs/images/readme/approve-requirements.png)

> **Approved does not mean verified.** Your approval is a decision, not an engineering test. An AI answer never verifies anything. Unknown values stay "Unknown" until you enter them.

## Contents

- [What the app does](#what-the-app-does)
- [Install the app](#install-the-app)
- [Run from the source code](#run-from-the-source-code)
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

| Stage | What the AI and the app do | What you approve |
| --- | --- | --- |
| **1. Requirements** | The AI turns your text into a requirement list. | The requirements |
| **2. Architecture** | The AI designs two architectures and compares them. | One architecture |
| **3. System design** | The AI writes the functional blocks and estimates the power values. The app calculates the power budget and battery run time. | The blocks, the power values and the power result |
| **4. Components** | The AI proposes real parts. The app looks for each exact part number in an official document. | The parts, and your final choice |
| **5. Verification** | Rules in the app check each requirement and look for missing hardware. The AI writes the reason, risk and next action for each open point. | The report and each accepted risk |
| **6. Traceability** | The app follows each requirement to its block, part and check. | The result and each accepted risk |
| **7. Diagrams** | The app draws five system diagrams. | The diagrams |
| **8. Final package** | The app writes the report and all files. | The PDF, ZIP and JSON package |

A stage opens when the stages before it are finished. If you change an earlier stage, the app asks you to review the later stages again. It does not delete your work.

## Install the app

The app works on **macOS, Windows and Linux**. You do not need Rust, Node.js or a terminal. The app has its own window and starts its own server.

| Your computer | File to install |
| --- | --- |
| Windows 10 or 11 (64-bit) | `PCB Architect AI_…_x64-setup.exe` (or the `.msi` file) |
| Mac with Apple chip (M1 or newer), macOS 12 or newer | `PCB Architect AI_…_aarch64.dmg` |
| Mac with Intel chip, macOS 12 or newer | `PCB Architect AI_…_x64.dmg` |
| Ubuntu 22.04, Debian 12 or newer | `PCB Architect AI_…_amd64.deb` |
| Fedora or other RPM systems | `PCB Architect AI-….x86_64.rpm` |
| Other Linux systems | `PCB Architect AI_…_amd64.AppImage` |

**Where to get the files:** open [Installers for macOS, Windows and Linux](https://github.com/Ruberu007/PCB_Architecture_Design_Tool/actions/workflows/native-installers.yml), select the newest run with a green check, then download the file for your system under **Artifacts**. You must be signed in to GitHub. GitHub keeps the files for 90 days. To make new files, select **Run workflow**.

**The first start**

The files are not signed with a paid developer certificate, so your computer warns you once:

- **Windows:** if "Windows protected your PC" appears, select **More info → Run anyway**.
- **macOS:** open the `.dmg` file, accept the license and drag the app to **Applications**. Open it once and close the warning. Then open **System Settings → Privacy & Security** and select **Open Anyway**.
- **Linux AppImage:** make the file executable first: `chmod +x *.AppImage`.

Install only files that you downloaded from this repository. Each download contains `SHA256SUMS.txt`, so you can check the files.

**Your projects** are saved in the application data folder of your system (`com.pcbarchitect.ai`). They are separate from projects that you made in the browser version. The app makes a backup each time it opens existing projects. **Your API key** is saved in the password store of your computer, so you enter it only once.

## Run from the source code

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

You need an AI model for the automatic work. See [Connect an AI model](#connect-an-ai-model). Your projects are saved on your computer in `data/pcb-architect.db`.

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

1. On the home page, select **Connect AI** and add your key.
2. Select **Describe your product**. Write in your own words, then select **Create project and start the AI**.
3. Wait for the AI. One answer can take up to two minutes.
4. Check what the AI prepared. Untick what you do not want, then approve. The AI goes to the next stage by itself.
5. Repeat step 4 until the final package is ready.

You can stop at any time. Later, select **Let the AI do it** on the home page to continue.

![Home page with the next step and all stages](docs/images/readme/home.png)

**Power values** from the AI are estimates. They keep the label "AI estimate" until you approve them. Please check them.

![Power inputs with the label AI estimate](docs/images/readme/approve-power.png)

**Parts:** an AI can invent a part number. You can approve a part only when the app finds its exact number in an official document.

![Part list with one invented part that cannot be approved](docs/images/readme/approve-parts.png)

**Warnings:** failed checks and critical points are never ticked for you. Tick one only if you accept its risk. Otherwise, open the stage and correct the design.

**Power architecture:** the app calculates average and peak power from the approved values.

![Power architecture page with calculated power](docs/images/readme/power.png)

**System diagrams:** the app draws diagrams from your approved data. This one shows power distribution.

![Power distribution diagram from the battery to two loads](docs/images/readme/power-diagram.png)

**Final package:** download the report, diagrams and project data.

![Final package page](docs/images/readme/final-package.png)

You can also do every stage by hand. Select **Do it by hand**, or open a stage in the menu. Each stage page has a **Help** button.

*The screenshots use a practice AI and an example project. The part numbers and values are not real.*

## Connect an AI model

The AI does the work, so connect a model first. Every AI result is a draft until you approve it. Use a strong model that supports structured output: weak models make more mistakes in the power and block stages.

1. Open **Settings → AI connection**.
2. Choose your provider and paste your API key.
3. Type the exact model name from your provider's model page. **List models** shows the names that your key can use.
4. Select **Save and test connection**. The app checks that the model answers, and that it can give the structured format that the app needs.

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

- **Installed app:** the key is saved in Windows Credential Manager, macOS Keychain or the Linux secret service. Select **Remove the key** to delete it.
- **Browser version:** the key stays in the server's memory. After a restart, enter it again.
- The key is never saved to the database, shown again or written to logs.
- AI requests send your project text and engineering data to the provider you choose.
- Your provider can charge you for requests. A complete project needs many requests: about 20 in our small example with three parts, and more for a larger product.

<details>
<summary>Technical details</summary>

- The app supports two protocols: **Responses** (`POST <base_url>/responses`) and **Chat Completions** (`POST <base_url>/chat/completions`). OpenAI starts with Responses. You can change it in **Advanced settings**. Anthropic and Gemini always use Chat Completions at their official OpenAI-compatible addresses. `CUSTOM` is listed but is not available yet. See [provider protocols](docs/provider-protocols.md).
- The app never changes the address, model, protocol or provider by itself.
- If a test fails, **Technical details** shows the address, HTTP status and answer of the provider. The key is removed from it.
- One AI answer can take up to 180 seconds. You can set 5 to 600 seconds in **Advanced settings**. If an architecture, block or power answer breaks a rule, the app asks once more and tells the AI what was wrong.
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

This starts the desktop app from the source code. It uses a free port and its own data folder, so it can run next to the browser version. To build an installer for the system you are using:

```sh
npm run desktop:build
```

An installer for macOS can only be built on a Mac, and one for Windows only on Windows. The [installer workflow](.github/workflows/native-installers.yml) builds all of them on GitHub, then installs and starts each one as a test.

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
- **Test the AI flow without a real key:** run `cargo test -p pcb-server --test traceability serve_assistant_fixture -- --ignored --nocapture`. It starts a server with practice datasheets on port 3143. Then connect any local mock AI.
- **Sample power projects:** run `cargo run -p pcb-server --example milestone6_smoke --locked`. Then, in `frontend`, run `VITE_API_BASE_URL=http://127.0.0.1:3137 npm run dev`.

## Current limits

- The app plans the design. It does not draw a schematic or PCB layout, and it does not replace electrical testing.
- Without a Brave Search key, the AI proposes part numbers and web addresses from its own knowledge. A new part, or a changed address, may not be found. Then add the part with **Manual Import**.
- Manufacturer references in stage 2 are optional and are not automatic without a Brave Search key.
- The AI cannot verify hardware. Rules in the app check the evidence, and most requirements stay "Not verified" until you test a prototype.
- The automated tests use mock AI providers, not paid ones.
- A complete wearable or data acquisition (DAQ) project with real parts has not been checked from start to finish. See the [Milestone 12 report](docs/milestone-12-report.md).
- The app is for one local user. It has no login, so an engineer name is a note, not proof of identity.
- The project list shows the 100 newest projects.
- There are no signed installers yet.

## Documentation

**Start here:** [AI assistant](docs/ai-assistant.md) · [Architecture](docs/architecture.md) · [API](docs/api.md) · [Frontend](docs/frontend.md) · [Test results](docs/validation.md) · [Milestone overview](docs/milestones.md)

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
