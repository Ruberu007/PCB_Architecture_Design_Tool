# Release architecture audit

Baseline: commit recorded in initial_state.json; branch and initial status also recorded. Existing untracked QA2 archives are preserved. Earlier QA3 and About work is now committed by the user (HEAD 40815fe). No commits or publication are authorized by this task.

Rust workspace contains pcb-domain (deterministic engineering), ai-providers (provider adapter), pcb-server (Axum entry main.rs, reusable app(AppState), SQLite/sqlx embedded migrations 0001–0015). Desktop is an excluded Tauri 2 crate embedding the same server. React 19/TypeScript/Vite uses HashRouter; API base configured by public VITE_API_BASE_URL. Existing Radix About dialog is retained. Export routes produce binary and JSON formats; one download transport needs desktop session authorization alongside the general JSON transport.

Current safeguards: loopback-only listener, loopback Host, fixed allowlisted Origin, custom client header, body limits, project-ID scoping, provider URL and research SSRF restrictions. These are local single-user safeguards, not user authentication. UI-entered keys are write-only/session-memory, never returned or stored in SQLite/localStorage. No hosted tenancy or account model exists. No root LICENSE file exists although Cargo declares MIT. CI runs Rust/frontend tests; preview deployment is static demo only. Tauri bundle.active=false, fixed port3030, no managed graceful shutdown, no persistent OS credential integration. Existing circuit-chip SVG is suitable for multi-size branding.

## Decision

Use Tauri 2 + embedded Axum in the same process: reuse every existing route/service, avoid sidecar distribution/orphans, reserve a dynamic loopback port, inject per-launch authorization and API address before React loads, probe health before constructing the window, gracefully close server/pool. Exclusive app-data lock prevents duplicate desktop instances. Preserve com.pcbarchitect.ai so existing desktop projects stay discoverable. No Electron implementation.

Per-user app-data retains projects.db, migration backups and a small first-run marker. Desktop provider config and credential are stored together as one OS credential entry (no plaintext fallback); backend receives an optional persistence hook. Existing standalone mode stays session-only. No engineering schemas/prompts/calculations change.

Web uses a single-owner private instance behind HTTPS and reverse-proxy authentication, persistent SQLite on one host/one process. Public multi-user hosting is NOT_RELEASE_READY: project IDs do not constitute tenant authorization. Do not claim tenant isolation; provision separate instance+volume+credential per owner. Container retains loopback binding and colocates proxy with backend network namespace. No database migration is needed.

Native Windows/macOS/Linux CI builds are manual workflow_dispatch artifact uploads only, never public releases. Platform packaging/testing and signing status must be based on real results. This host is Apple Silicon with Command Line Tools, not full Xcode; no Windows/Linux runner, signing certificates or hosting access has been provided. Native build attempts will establish the actual blockers.

Version stays 0.1.0 (existing approved version), consistently displayed; advancing to 1.0.0 would imply an unsupported stable-release claim. Automatic updates remain disabled. Existing databases are never automatically imported or overwritten; explicit offline copy/import and verified backups are documented.

Desktop startup preserves explicit PCB_CONFIG/PCB_AI_API_KEY initialization only when no OS credential entry exists. A saved OS provider takes precedence. Loading does not rewrite the credential entry. Missing/locked OS storage leaves manual engineering available, while Save/Remove fails safely without plaintext fallback.
