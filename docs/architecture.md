# Architecture

## Boundaries

```text
React engineering workspace
          │ typed HTTP boundary (frontend/src/api/client.ts)
          ▼
pcb-server — Axum handlers, application state, configuration, SQLx storage
          ├── pcb-domain — project invariants and verification states
          └── ai-providers — AiProvider trait, factory, protocol adapters
                                └── Reqwest → user-configured provider

Tauri embeds the same server library and serves the built React assets.
```

`pcb-domain` depends on neither HTTP nor SQLite nor any vendor SDK. `Project::new` validates user input and assigns a UUID and `UNVERIFIED` state. Clients cannot provide a verification state. Plain-text requirements are captured as user input, not interpreted into electrical values in Milestone 1.

`ai-providers` exposes an object-safe asynchronous `AiProvider` trait. The compatible adapter uses Reqwest with explicitly selected Responses or Chat Completions wire protocol, independent of vendor SDKs. See [protocol configuration and diagnostics](provider-protocols.md). OpenAI, OpenRouter, Ollama, and compatible endpoints share that adapter. Native Anthropic/Gemini and future custom adapters implement the same trait and are registered in `build_provider`; unavailable variants explicitly fail configuration. The transport-neutral trait has completion and connection-test operations. Completion is available to future application services but still has no general public completion endpoint. Milestone 2 exposes only the validated requirement extraction service through a dedicated structured-output trait method.

`pcb-server` composes domain objects, storage, and providers. SQLx migrations are embedded and run on startup. Queries bind user values; runtime queries avoid requiring a development database at compile time. A one-connection pool keeps SQLite operations predictable for this local milestone. The HTTP layer validates/serializes requests and maps internal errors into a stable envelope. Ordinary engineering errors do not expose upstream bodies or Reqwest diagnostics. Explicit connection probes return bounded, configured-key-redacted HTTP failure bodies and the exact URL/status to the protected settings UI.

The provider registry is immutable except for an atomically replaced active configuration. Invalid updates retain the previous provider. A connection test takes a snapshot, releases the configuration lock, and then awaits network I/O. A semaphore permits one test at a time. Changes during a test apply to subsequent tests. The UI disables editing while its own test is active.

Milestone 2 adds domain-owned typed requirements, closed extraction schema, a versioned prompt, validated provider-neutral extraction, transactional SQLx storage, and project-scoped human-review/baseline routes. [Milestone 2 details](milestone-2.md) document the model, lifecycle, API, and boundaries.

The frontend only consumes HTTP DTOs; it performs no engineering calculations or validation. React renders user content as text. The modular frontend contains all workflow pages, explicit demo/live boundaries, per-value evidence types, persisted requirement review and separate session-only demo decisions, and generic React Flow graph rendering. See [frontend architecture](frontend.md). Tauri calls the server library directly at startup, so business logic is not embedded in desktop commands or UI components.

## Safety and credentials

- Every newly captured project and every adapter completion is `UNVERIFIED`. Other available states are `VERIFIED`, `CONFLICTING`, and `NOT_AVAILABLE`; no verification/promotion API exists yet.
- The system instruction asks the AI not to invent engineering facts. This is guidance, not proof: output remains untrusted and never writes components, claims, or selections.
- API keys are write-only at the HTTP boundary. They are not serialized, logged, or stored in the project database. Exact credential echoes are redacted from completion text. The probe returns a fixed message, never the provider's text.
- The API key wrapper cannot implement `Debug` or `Serialize` accidentally through derives, and uses `Zeroizing<String>`. This reduces accidental exposure; it is not secure storage against a compromised process.
- Requests use five-second connect and configurable 5–600-second total timeouts (180 seconds by default), disable redirects, and bound response bodies to 1 MiB. HTTP requests to non-loopback provider hosts are rejected; HTTPS is required for remote endpoints. URLs containing userinfo, queries, or fragments are rejected.
- The HTTP API binds loopback and validates `Host` against loopback names. It permits only the local Vite and Tauri origins. Non-health requests require `X-PCB-Client: desktop-v1`, preventing simple cross-origin browser requests. The marker is a CSRF guard, **not authentication**; trusted local processes can call the API. This is a single-user local app, not a deployable multi-user service.
- JSON requests are limited to 256 KiB. Errors from deserialization are sanitized so an invalid provider value cannot echo a secret. Request/response bodies and authorization headers are not traced. Default tracing emits server lifecycle and failure events.

## Future engineering boundaries

Create `requirements`, `research`, `components`, `power`, `validation`, `traceability`, `diagrams`, and orchestration (`agent`) crates when their milestone introduces actual behavior. Empty placeholder crates would imply unsupported functionality.

The future claim/evidence model must attach provenance and verification state to each engineering value, not only to a component or project. Manufacturer/authorized-distributor/engineering/community classifications must be explicit. Community evidence cannot verify electrical absolute limits. Unknown values must remain absent or `NOT_AVAILABLE`; never fill missing facts with guessed numbers, part numbers, references, or URLs.

Later deterministic `power` and `validation` crates must consume typed values with units/evidence and explain `PASS`, `FAIL`, `WARNING`, or `NOT_VERIFIED`. AI suggestions must be distinct from executable rules and human selections. No LLM calculation or connection-test result can become engineering evidence.

Traceability will connect requirements → functional blocks → human-selected components → evidence → verification results. The diagram API will project that domain graph for React Flow rather than store React-specific state in the domain.

## Reference documentation

- [Axum serving API](https://docs.rs/axum/latest/axum/fn.serve.html)
- [SQLx](https://docs.rs/sqlx/latest/sqlx/)
- [Tauri configuration](https://v2.tauri.app/reference/config/)


## Milestone 4 architecture

Domain evaluation/scoring, normalized persistence, fingerprints, immutable audit snapshots, provider-neutral AI and human baseline boundaries are documented in [Milestone 4 architecture](milestone-4.md).


## Milestone 5 functional architecture

Typed functional models, normalized graph persistence, prerequisite direction/cycle semantics, unknown parameters, atomic structured AI generation, human review and versioned functional baselines are described in [Milestone 5](milestone-5.md).
