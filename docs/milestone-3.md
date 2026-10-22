# Milestone 3: source research and evidence review

The existing Rust domain / AI adapter / Axum server / SQLite / React / Tauri architecture is retained. Research is an additional backend capability, with independent discovery and extraction contracts. Requirement approval, evidence review, source trust, and engineering verification remain separate. No source, evidence or architecture action changes the engineering verification state. No architecture winner or component selection API was added.

## Workflow

1. Create a saved project, add/extract typed requirements, and approve the desired baseline rows.
2. Open Reference Architectures and select current approved requirements. Plans use deterministic category/topic concepts, including GNSS/GPS/TTFF/cold/warm/hot start and relevant hardware documentation terms. These concepts are query records, never new baseline requirements.
3. Start automatic discovery, or import public HTTPS document URLs. Automatic discovery requires the backend Brave Search key. AI is configured independently using the existing Settings page or startup config.
4. A background session returns HTTP 202 immediately. The page polls active sessions. Query history, counts, partial results, failures and extraction diagnostics remain persisted. Interrupted sessions become PARTIAL on server restart.
5. Review source metadata and retained excerpts. Approve a source as acceptable provenance; this does not approve its claims or change its trust tier.
6. Review evidence quotations, exact locator, source hash, requirement content revision, support relationship, confidence and extracted value. Edit claim wording, approve, reject or request clarification. Editing wording resets review. Quotes, values and locators cannot be replaced through the wording endpoint.
7. Review manufacturer architecture candidates and their source/evidence relationships, functional blocks, baseline coverage and gaps. Approve for comparison or reject. Approval requires current approved source/evidence provenance; it does not select or verify a design. A changed baseline or rejected/stale source invalidates effective comparison readiness.

Manual import works without search. Without AI it still fetches and parses sources, ending PARTIAL with source review available and no fabricated evidence. To retry unavailable sources, import their URLs again. To refresh an existing document or obtain excerpts relevant to a different baseline, mark the source stale and reimport. Successful extraction is reused for the same source hash, selected requirement revisions and prompt version. Different content hashes create fresh evidence IDs under the stable source ID, leaving historical evidence auditable.

## Contracts and persistence

- `crates/domain/src/research.rs`: typed trust, source, locator, evidence, query, session, coverage and reference architecture DTOs; candidate validation and claim authority rules.
- `crates/server/src/research/`: `mod.rs` orchestration/API/planning, `search.rs` discovery adapters, `policy.rs` URL/trust policy, `documents.rs` retrieval/parsing, `evidence.rs` extraction service, `store.rs` project-scoped persistence/reviews.
- `crates/domain/schema/evidence-extraction-v1.json` and `crates/server/src/prompts/evidence-v1.txt`: separate closed schema and prompt for evidence, with no vendor types in domain DTOs.
- Migration `0003_research.sql`: normalized sessions and baseline snapshots; query-to-requirement, source-to-requirement, session-to-source, evidence-to-requirement and architecture-to-source/evidence/requirement links; retained chunks; extraction diagnostics and stable per-project counters.
- Backend-generated `RS-001`, `QUERY-001`, `SRC-001`, `EVID-001`, `ARCH-001` IDs. Composite project keys prevent cross-project relationships. Duplicate canonical URLs reuse IDs. Matching document hashes deduplicate within the same host; cross-host copies retain their own provenance and trust.
- Full source files and search snippets are not retained as evidence. At most the configured relevant chunks are persisted, alongside a SHA-256 hash, final URL and retrieval time. Dates, document numbers and revisions remain unknown when not reliably extracted.

Evidence must reference supplied requirement IDs and chunk indices. The quote must be an exact whitespace-normalized substring of that chunk (maximum 600 characters); the locator must equal the supplied chunk locator. Numeric/text values and units must occur in that excerpt; a number embedded in another number is rejected. No unit conversion is accepted. Blocks must occur in cited excerpts; architecture candidates require an explicit architecture claim in a recognized Tier 1 manufacturer reference-design, application-note, hardware-guide, schematic or evaluation-board source. JSON and grounding failures save no candidate batch; sanitized diagnostics remain available for retry. AI-written claim prose and architecture descriptions still require human semantic review.

Coverage is calculated for current approved requirement content revisions and matching source hashes. NO_EVIDENCE, PARTIAL_EVIDENCE, EVIDENCE_FOUND and REVIEWED_EVIDENCE describe evidence availability/review, not requirement compliance or verified feasibility. CONTRADICTS evidence remains visible and counted separately. Lower tiers and partial support do not become Tier 1 full-support counts. RELATED/INSUFFICIENT excerpts do not create support coverage even when reviewed. Unstructured extraction conflicts and unsupported notes are displayed alongside the original evidence; no claim is silently overwritten.

## Search, trust and security

`SearchProvider` is independent of `AiProvider`. `BraveSearchProvider` uses Brave's fixed public Web Search endpoint and manufacturer domain filters, with no redirect of the credential. The replaceable traits and injected runtime support offline deterministic tests. Manual URLs are the fallback when automatic discovery is unconfigured. Search results supply discovery URLs/titles only; snippets never enter extraction.

Registry: `config/trusted-sources.toml`, optionally replaced by `PCB_SOURCE_REGISTRY`. Matching uses exact hosts or dot-boundary subdomains and the longest matching rule, so manufacturer community subdomains override parent manufacturer rules. Tiers distinguish manufacturers, authorized distributors, engineering authorities, community, and unknown. A copied manufacturer name or identical bytes do not promote a different host. Critical electrical/RF/component specifications require Tier 1 provenance for approval; safety/regulatory claims require Tier 1 or Tier 3. Community/unknown content cannot be approved as authoritative proof. Trust is classified when a document is ingested/refreshed; after registry changes, mark cached sources stale and reimport to apply the new policy.

Fetcher protections: HTTPS only, no credentials/nonstandard ports, local/private/link-local/metadata/reserved addresses rejected, all resolved addresses checked, DNS addresses pinned into the request client while retaining TLS hostname validation, proxies disabled, every redirect revalidated, at most four redirects, supported MIME types only, streamed size cap, 5-second connect/20-second request/35-second overall retrieval limits. No executable content or embedded PDF links are followed. The existing loopback host/origin/client-marker guards and secret redaction remain active. Invalid custom research configuration fails closed when launching a job.

PDF parsing uses `pdf-extract`/`lopdf` and preserves page numbers. Empty/scanned PDFs fail explicitly; no OCR or invented values. The parser considers at most 250 pages and 120 intermediate chunks of 2,200 characters. HTML uses `scraper`, keeps technical paragraphs/tables/headings and skips navigation, forms, footers, advertisements and cookies. PDF tables flatten into text and some font glyphs may not decode; ambiguous alignment or missing symbols need human inspection of the original page.

Default limits: 6 search queries, 8 documents, 8 MiB per download, 4 extraction calls, 6 retained chunks/document, 64 KiB extraction prompt, 180 seconds/session. Sources are processed sequentially; globally at most two jobs and two blocking parsers run at once. Parser workers hold their semaphore permit even after their 20-second await timeout. The job has a wall-clock deadline and no autonomous retries. Limits cannot exceed validated hard bounds (12 queries, 16 sources, 16 MiB, 8 AI calls, 10 chunks, 300 seconds).

## Configuration and exact commands

From the repository root:

```sh
cargo run -p pcb-server
```

In a second terminal:

```sh
cd frontend
npm ci
npm run dev
```

Open http://127.0.0.1:5173. Configure a structured-output-capable AI model in Settings. JSON_SCHEMA is preferred; JSON_OBJECT is supported with the same backend validation. Native Anthropic/Gemini adapters remain unavailable; existing OpenAI, OpenRouter, Ollama and OpenAI-compatible protocol configurations are supported.

For automatic search, set the backend-only credential before starting Rust (zsh hidden prompt):

```sh
read -s 'PCB_SEARCH_API_KEY?Brave Search API key: '
export PCB_SEARCH_API_KEY
cargo run -p pcb-server
```

Do not put search or AI credentials into VITE variables, TOML or source files. No search key is required for URL import. The AI credential remains in the existing process/session configuration; search credential lives only in the backend environment/memory. No credentials enter SQLite or API payloads returned to the frontend.

Optional non-secret configuration:

```sh
export PCB_SOURCE_REGISTRY="$PWD/config/trusted-sources.toml"
export PCB_RESEARCH_LIMITS='{"max_queries":6,"max_sources":8,"max_document_bytes":8388608,"max_extraction_calls":4,"max_chunks":6,"overall_seconds":180}'
cargo run -p pcb-server
```

Existing startup AI TOML/`PCB_CONFIG`, `PCB_AI_API_KEY`, database/port settings and Tauri commands continue to work. Desktop:

```sh
cd frontend
npm run desktop:dev
```

Stop a standalone API on port 3030 before using the desktop shell.

## APIs

All paths below start with `/api`; all requests require the existing `X-PCB-Client: desktop-v1` header. Mutation JSON is closed; caller-generated IDs, trust or verification fields are rejected. `expected_revision` prevents lost review updates.

| Method | Path | Behavior |
|---|---|---|
| GET | `/research/config` | Public capability and limit summary, no keys |
| GET/POST | `/projects/{id}/research` | Workspace / start with `{requirement_ids}` |
| GET | `/projects/{id}/research/{sid}` | Scoped session and queries |
| GET | `/projects/{id}/sources` | Source library |
| POST | `/projects/{id}/sources/import` | Start import with `{requirement_ids,urls}` |
| GET | `/projects/{id}/sources/{rid}` | Source metadata and retained chunks |
| POST | `/projects/{id}/sources/{rid}/review` | `{expected_revision,status}`; APPROVED/REJECTED/STALE |
| GET | `/projects/{id}/evidence` | Evidence and requirement revision links |
| GET/PATCH | `/projects/{id}/evidence/{rid}` | Detail / claim wording or review; `{expected_revision,status,claim?}` |
| POST | `/projects/{id}/evidence/{rid}/approve` or `/reject` | `{expected_revision}` |
| GET | `/projects/{id}/architectures` | Candidates and normalized relationships |
| GET | `/projects/{id}/architectures/{rid}` | Candidate detail |
| POST | `/projects/{id}/architectures/{rid}/approve` or `/reject` | `{expected_revision}`; approval is for comparison only |

Research/import returns 202 and `{session_id}`. Poll GET research while QUEUED/PLANNING/SEARCHING/PROCESSING; inspect REVIEW_REQUIRED/PARTIAL/FAILED and per-source/extraction diagnostics afterward. There is no automatic winner selection, score, BOM creation, component selection, or verification mutation endpoint.

## Verification and practical limits

See `milestone-3-report.md` for results. Automated tests use injected SearchProvider/AiProvider/DocumentFetcher implementations, with an opt-in real HTML/PDF test. Reproduce:

```sh
cargo fmt --all -- --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo test --workspace --locked
cargo test -p pcb-server --test research live_public_html_and_pdf_fetch_parse -- --ignored
cd frontend
npm run lint
npm test
npm run build
```

The live smoke test contacts public TI documentation without paid search or AI. Frontend integration tests can be enabled against a separate running test API using `PCB_TEST_API_BASE_URL=http://127.0.0.1:3137 npm test -- src/test/server.integration.test.tsx`; they create synthetic projects and configure a local mock endpoint, so use a disposable test database.

Known limits: no OCR or JavaScript browser rendering; no authenticated/paywalled documents; UTF-8 HTML only; no semantic claim correctness guarantee; flattened PDF tables and incomplete metadata; bounded context can miss later sections and new-baseline topics; cached documents refresh on explicit stale/reimport; no durable job resumption/cancel UI; no live paid Brave/LLM validation performed. Parser timeouts bound awaiting work but cannot terminate an already-running in-process blocking PDF parser; global parser concurrency is capped, but malicious compressed PDFs still motivate an OS-isolated parser worker with memory/CPU limits in future hardening. This is not a complete hostile-document sandbox.

Primary implementation references: [Brave Web Search API](https://api-dashboard.search.brave.com/app/documentation/web-search/get-started), [pdf-extract API](https://docs.rs/pdf-extract/latest/pdf_extract/), [scraper API](https://docs.rs/scraper/latest/scraper/).

Recommended Milestone 4: explicitly authorized architecture comparison of engineer-approved candidates, transparent criteria and gaps/conflicts, engineer-controlled decisions and an audit trail. Retain source/evidence lineage and independent verification status. No Milestone 4 work was started here.
