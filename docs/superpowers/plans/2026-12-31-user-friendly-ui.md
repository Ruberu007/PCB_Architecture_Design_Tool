# User-friendly UI Implementation Plan

**Goal:** Make the app easy for a first-time engineer and make the AI connection dependable, without changing engineering rules.

**Architecture:** One `StageProgressProvider` loads the existing workspaces and derives a status per stage with a pure function. The menu, home page and lock banner all read it. Backend changes are limited to the provider adapter, key retention, and saving requirement text.

**Tech Stack:** Rust (axum, sqlx, reqwest), React 19, TypeScript, Vitest.

**Spec:** `docs/superpowers/specs/2026-12-31-user-friendly-ui-design.md`

## Global Constraints

- No new dependencies. No database migration.
- Existing engineering tests keep passing; UI tests change only where the approved wording or layout changes.
- Provider error text and credentials are never shown.

## Review Focus

- Two tabs save the same project: the older save is refused, nothing is overwritten.
- Editing the project text does not touch approved requirements.
- Provider change with a blank key: refused, the old key is never sent to a new address.
- A workspace fails to load: its stage is "unknown", never locked or done.
- One item in a group approval is refused: stop, say which, keep those already approved.

### Task 1: AI provider adapter
Files: `crates/ai-providers/src/lib.rs`, `crates/ai-providers/tests/adapter.rs`, `crates/server/src/error.rs`, all `Duration::from_secs(30)` around `structured(`.
- [ ] OpenAI probe sends `max_completion_tokens`, not `max_tokens`; other providers send `max_tokens`
- [ ] A probe refused for its token parameter retries once without a limit
- [ ] A probe that stops at the limit with no text counts as connected
- [ ] `STRUCTURED_TIMEOUT` = 150 s for analysis; 30 s for the probe
- [ ] Anthropic and Google Gemini accepted through their official OpenAI-compatible addresses; key required
- [ ] Clear errors: wrong address or model (404), output mode refused (400 or 422), Gemini invalid key (400)
- [ ] Pasted `/chat/completions` address accepted; fenced JSON accepted

### Task 2: Keep the key when only the model changes
Files: `crates/server/src/lib.rs`, `crates/server/tests/api.rs`. `ConfigUpdate.keep_api_key: bool` (default false), same provider and address only.

### Task 3: Save requirement text in the same project
Files: `crates/server/src/{lib,store}.rs`, `crates/server/tests/api.rs`. `UpdateProject.natural_language_requirements: Option<String>`.

### Task 4: Stage progress
Files: create `frontend/src/progress/{stages.ts,StageProgressProvider.tsx,progress-context.ts}`; test `frontend/src/test/stages.test.ts`.

### Task 5: Menu, lock banner, home page, first-time setup
### Task 6: Requirements page, group approval
### Task 7: AI settings page
### Task 8: Plain words, help terms, text size
### Task 9: Full check
Rust and frontend suites, every AI scenario against a local test provider, the complete flow from requirements to final package, browser check at 1440, 768 and 390 px.
