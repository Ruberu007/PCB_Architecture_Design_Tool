# QA3 Test Environment

| Item | Value |
|---|---|
| Date | 2026-11-08 |
| Operating system | macOS 27.2 (Darwin 27.2.0, build 26B123), Apple M3, arm64 |
| Rust / Cargo | rustc 1.96.0 (2026-05-25) / cargo 1.96.0 |
| Node.js | v24.22.1 (bundled runtime at `~/.cache/codex-runtimes/.../node`; `node`/`npm` are **not** on PATH) |
| Frontend package manager | npm lockfile (`frontend/package-lock.json`); npm itself unavailable → existing `node_modules` executed directly (no install/upgrade) |
| Browser | Chromium 151.0.7922.34 (Playwright build `chromium-1234`, headless) driven by `playwright-core` 1.62.1 |
| Backend framework | Axum 0.8.9 on Tokio 1.53.2 (`crates/server`, binary `pcb-server`) |
| Frontend framework | React 19.3.0, React Router 7, @xyflow/react 12.12.0, Vite 6.4.4, TypeScript 5.8.3, Vitest 3.2.7 |
| Database engine | SQLite via sqlx 0.8.6 (libsqlite3-sys 0.30.1, bundled); CLI sqlite3 3.54.0 for read-only inspection of disposable DBs |
| Git commit | `d6f0cfe21555c6862f7de6ba98d153ce2de328f2` (main) |
| AI provider adapters | `OPENAI`, `OPENROUTER`, `OLLAMA`, `OPENAI_COMPATIBLE` share one OpenAI-compatible adapter; `ANTHROPIC`, `GOOGLE_GEMINI`, `CUSTOM` recognised but unavailable |
| Python | 3.14.0 (QA3 scripts run with `-I`) |

## Test commands used (actual repository commands, outputs redirected)

| Gate | Command | Redirection |
|---|---|---|
| Rust format | `cargo fmt --all -- --check` | check-only |
| Rust check | `cargo check --workspace --locked` | `CARGO_TARGET_DIR=<scratch>/cargo-target` |
| Clippy | `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings` | same |
| Rust tests | `cargo test --workspace --locked --no-fail-fast` | same |
| TypeScript | `node node_modules/typescript/bin/tsc -p tsconfig.json --noEmit` | `-b` not used so `tsconfig.tsbuildinfo` is not rewritten |
| ESLint | `node node_modules/eslint/bin/eslint.js . --max-warnings 0` | no cache |
| Vitest | `vitest run --config QA3/scripts/config/qa3.vitest.config.mjs` | QA3 mirror of `vitest.config.ts`; only difference: cache dir in scratch |
| Production build | `vite build --config QA3/scripts/config/qa3.vite.config.mjs` | QA3 mirror; output and cache in scratch |

## Isolation

* All builds, caches, databases, exports and browser profiles live in the session scratch directory
  `/private/tmp/claude-501/…/scratchpad` (outside the repository).
* Every state-changing test used a **new disposable SQLite file**; the production DB `data/pcb-architect.db` was only copied (once) for the migration test and its hash is unchanged (see `repository_integrity_report.md`).
* Ports used: 3031 (QA3 live/browser backend), 3032 (migration test), 3142 (opt-in M12 fixture), 18093 (loopback mock provider), 5173 (static frontend; the only browser origin the backend's CORS allow-list accepts besides Tauri).

## QA3 harnesses (all under `QA3/`)

| Harness | Kind | What it exercises |
|---|---|---|
| `QA3/harness` (Rust, separate Cargo workspace, path-dependency on app crates, QA3-local copy of `Cargo.lock`) | In-process API | Real Axum router + real services + file-backed SQLite; deterministic in-process AI mock, synthetic trusted-domain document fetcher. Used for DEF-001…013 and the full M1–M12 workflow. |
| `QA3/scripts/live_api.py` | Live binary over TCP | Real `pcb-server` process + real OpenAI-compatible adapter against `QA3/scripts/mock_provider.py` (loopback). |
| `QA3/scripts/migration_0014.sh` | Live binaries | Pre-remediation binary (built from `git archive 529d70c` in scratch) → current binary upgrade. |
| `QA3/scripts/browser_audit.mjs`, `def007_browser.mjs` | Real Chromium | Production frontend build (built with the QA3 API URL) served statically on 5173 against the QA3 backend on 3031. |
| `QA3/scripts/def014_idle_probe.py` | Live fixture | Opt-in `serve_diagram_fixture` (in-memory SQLite) across >32 min idle. |

## Limitations

* `npm` unavailable: `npm ci`/`npm run` not executed; equivalent binaries invoked directly from the existing `node_modules`.
* The Vite **dev** server could not be run from a QA3-located config (React plugin resolves `react-refresh` relative to the config file); the browser audit therefore used a production build. HMR/dev-mode behaviour was not assessed.
* No paid/live AI provider was contacted (not authorised).
* Tauri desktop shell not built or tested.
