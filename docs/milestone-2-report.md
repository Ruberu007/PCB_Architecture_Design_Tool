# Milestone 2 implementation report

1. **Repository architecture discovered:** Rust `pcb-domain`, `ai-providers`, and `pcb-server`; Axum/Tokio; SQLx/SQLite; Tauri; modular React/TypeScript/Vite/Tailwind/Radix/Lucide/React Flow frontend with npm and Vitest. Existing Milestone 1 behavior was preserved.
2. **Rust modules changed:** Domain `requirements.rs` and schema artifact; provider abstraction/compatible adapter; server extraction service, prompt, handlers, requirement store, routing, error mapping, and startup milestone label. No new runtime dependency or workspace crate.
3. **Migration added:** `0002_requirements.sql` with normalized analyses, requirements, project counters, issues, assumptions, dependencies, and AI conflict records/members. Existing project data is preserved; startup applies migration automatically.
4. **Domain model:** Typed content/values, all requested categories/types, priorities including UNRESOLVED, origin, confidence, separate review/verification, exact excerpts, provenance, stable project IDs, timestamps, and optimistic/content revisions.
5. **AI architecture:** Dedicated `RequirementExtractionService` calls the configured `AiProvider` snapshot through a structured-output method. Domain/service code has no OpenAI client dependency.
6. **Schema:** Closed provider-independent JSON schema, strict schema mode by default, explicitly configurable JSON-object mode, JSON/schema/semantic/source validation, no prose heuristics or silent downgrade. Invalid output is not persisted.
7. **APIs:** Analyze/list/create/edit/soft-delete; approve/reject/general review; approved baseline; issue answer/dismiss/not-applicable/reject/reopen; explicit assumption-to-requirement conversion. [Full API contract](milestone-2.md#http-api).
8. **Frontend:** Requirements and Engineering Requirements now use live persisted data. Added requirements API/types/shared session and modular workbench/table/form/details/issues components. Dashboard/sidebar use live requirement state. Future-stage demos remain isolated.
9. **Review workflow:** AI/manual drafts → engineer edit/review → explicit approval/rejection/clarification. Edits preserve original origin/source/analysis and invalidate approval. Baseline includes active APPROVED rows only. **ENGINEER APPROVED ≠ ENGINEERING VERIFIED.**
10. **Missing information:** AI returns product-relevant questions/reasons/importance; persisted answers/dismissals/not-applicable decisions. Explicit answer re-analysis appends new drafts.
11. **Ambiguity:** Separate source-linked questions and reasons. Vague adjectives are not resolved into invented numbers by server heuristics.
12. **Conflicts:** Persisted AI suggestions are separate from deterministic non-overlapping scalar constraint checks. Comparable project/category/title/unit only; no unit conversion or feasibility checking. Obvious scalar contradictions block approval until engineer resolution.
13. **Tests added:** 21 Rust tests and 5 frontend tests beyond Milestone 1, including schema/provenance validation, review boundaries, provider failures, project isolation, persistence, atomic rejection, concurrent IDs, escaped credential echoes, and live UI review behavior.
14. **cargo fmt:** Passed `cargo fmt --all -- --check`.
15. **cargo check:** Passed `cargo check --locked`; desktop crate check also passed.
16. **cargo clippy:** Passed `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`.
17. **cargo test:** Passed all 34 tests, plus doc tests. Local mocks required approved loopback socket access; no paid AI service.
18. **Frontend lint:** Passed, zero warnings. Prettier format check also passed.
19. **Frontend tests:** Passed all 39 tests with a disposable Rust API, including existing live integration tests. Normal backend-free test execution runs 37 and intentionally skips 2 real-server tests.
20. **Frontend production build:** Passed TypeScript/Vite build. Demo subpath and desktop frontend builds also passed. GitHub Pages remains frontend-demo-only and was not published.
21. **End-to-end result:** Browser-driven UI → real Rust API → local structured-output mock → SQLite passed: project capture, configured-provider extraction, gaps/ambiguity/inference, edit/approve/reject, manual addition, approved baseline, reload, stable IDs, invalid output handling, persisted answers, assumption conversion, deletion without reuse, and project isolation. No runtime errors or credentials in API response bodies. Live register layout checked at 1920/1440/1080/768 widths; automated accessibility checks found no violations on the live requirements/baseline views. Artifacts are in ignored `build/milestone2-*`.
22. **Known limits:** Real paid-model quality/support remains untested. Exact excerpt matching does not establish interpretation correctness. Re-analysis appends potentially duplicate drafts. Scalar conflicts only; no physical verification. No pagination, full immutable revision history, automatic retry, native Anthropic/Gemini adapters, multi-user authentication, or project-identity update API. Native GUI, other browsers, and remote hosting were not tested. Test servers were stopped.
23. **Run commands:** See below. Configure provider/base URL/model/structured mode and write-only key in AI Settings, then create/select a saved project before analyzing. Provider secrets remain backend-only; public frontend settings are unchanged.
24. **Recommended Milestone 3:** Trusted manufacturer reference architecture research from the approved baseline, with source trust, exact evidence citations, coverage/uncertainty, comparison, and explicit engineer selection. Component research, power calculations, and verification remain later milestones. Milestone 3 was not started.

From repository root:

```sh
cargo run -p pcb-server --locked
```

In another terminal:

```sh
cd frontend
npm ci
npm run dev
```

Open `http://127.0.0.1:5173`. Backend migrations apply automatically. To preview without backend/AI calls:

```sh
cd frontend
npm run dev:demo
```

[Architecture, lifecycle, schema, and detailed operation](milestone-2.md) · [validation evidence](validation.md).
