# Original defect register

No application changes were made during assessment. External quota exhaustion is an environment blocker, separately recorded.

## BUG-001 — Existing project identity cannot be updated

- **milestone**: 1
- **page**: /project-settings and /requirements
- **api**: PATCH /api/projects/{id}
- **severity**: HIGH
- **priority**: P1
- **environment**: 96939d76898cf981240de410ef44ec74c065d97c; macOS-27.0.1-arm64-arm-64bit-Mach-O
- **steps**: Open an existing QA project; inspect name/description editing; issue PATCH with a changed name.
- **expected**: Persist an edit to the existing project identity.
- **actual**: HTTP 405; UI offers Save as new project and describes missing backend update support.
- **screenshot**: QA/screenshots/34_project-settings.png
- **log**: QA/api/api_test_results.json
- **impact**: Identity corrections require a new project rather than preserving the same engineering record.
- **resolution**: Add reviewed project-update semantics with validation and persistence; retest traceability identity.
- **status**: OPEN
- **test_date**: 2026-10-25 Asia/Colombo

## BUG-002 — Exhausted OpenAI credit is presented as a generic rate limit

- **milestone**: 1
- **page**: /ai-settings
- **api**: POST /api/ai/test and requirements/analyze
- **severity**: MEDIUM
- **priority**: P2
- **environment**: 96939d76898cf981240de410ef44ec74c065d97c; macOS-27.0.1-arm64-arm-64bit-Mach-O
- **steps**: Use a valid model/key whose credit balance is exhausted; compare app error with one bounded direct provider diagnostic.
- **expected**: Distinguish exhausted credit from a transient rate limit without exposing secrets.
- **actual**: Backend: PROVIDER_RATE_LIMITED / Provider rate limit reached. Direct provider: HTTP 429, insufficient_quota / credit_balance_exhausted.
- **screenshot**: 
- **log**: QA/api/live_openai_requests.json
- **impact**: Users cannot distinguish a billing prerequisite from a retryable request burst.
- **resolution**: Parse an allowlisted upstream error code and return a sanitized quota-specific error.
- **status**: OPEN
- **test_date**: 2026-10-25 Asia/Colombo

## BUG-003 — Power input tabs cause horizontal document overflow

- **milestone**: 6
- **page**: /power-architecture
- **api**: N/A
- **severity**: MEDIUM
- **priority**: P2
- **environment**: 96939d76898cf981240de410ef44ec74c065d97c; macOS-27.0.1-arm64-arm-64bit-Mach-O
- **steps**: Open power architecture at desktop/laptop width; inspect rightmost input tabs and document width.
- **expected**: Controls fit or scroll within their own accessible panel.
- **actual**: At 1280px the document width is 1867px; desktop audit also detected horizontal overflow.
- **screenshot**: QA/screenshots/08_power-architecture.png
- **log**: QA/test_cases/responsive_results.json
- **impact**: Rightmost controls require horizontal document scrolling; diagrams and forms lose available width.
- **resolution**: Constrain tab-strip width and add internal scrolling/wrapping; test all three viewports.
- **status**: OPEN
- **test_date**: 2026-10-25 Asia/Colombo

## BUG-004 — Application footer still identifies Milestone 5

- **milestone**: 1
- **page**: All routes
- **api**: GET /api/health reports milestone 12
- **severity**: COSMETIC
- **priority**: P3
- **environment**: 96939d76898cf981240de410ef44ec74c065d97c; macOS-27.0.1-arm64-arm-64bit-Mach-O
- **steps**: Open AI Settings or any page; compare footer with backend health.
- **expected**: Current milestone/version information or a neutral capability label.
- **actual**: Footer says Milestone 5 · functional architecture APIs although health reports Milestone 12.
- **screenshot**: QA/screenshots/33_ai-settings.png
- **log**: frontend/src/components/layout/AppShell.tsx
- **impact**: Misleading document/application control label.
- **resolution**: Update the footer from authoritative application metadata.
- **status**: OPEN
- **test_date**: 2026-10-25 Asia/Colombo

## BUG-005 — Provider response usage is discarded, preventing usage/cost telemetry

- **milestone**: 1
- **page**: /ai-settings and AI workflows
- **api**: AiResponse / Completion adapter models
- **severity**: LOW
- **priority**: P3
- **environment**: 96939d76898cf981240de410ef44ec74c065d97c; macOS-27.0.1-arm64-arm-64bit-Mach-O
- **steps**: Inspect Completion deserialization and AiResponse; inspect AI result response fields.
- **expected**: Expose sanitized token usage when the provider supplies it, or explicitly identify unsupported telemetry.
- **actual**: Completion retains choices only; AiResponse has text and verification_state only. No request token/cost telemetry is surfaced.
- **screenshot**: 
- **log**: crates/ai-providers/src/lib.rs:97 and :294
- **impact**: Operators cannot reconcile the QA spending target using application telemetry. No successful completion usage was available in this run.
- **resolution**: Retain sanitized usage/model/request metadata separately from credentials and content.
- **status**: OPEN
- **test_date**: 2026-10-25 Asia/Colombo
