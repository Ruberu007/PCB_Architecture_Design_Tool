# PCB Architect AI — Frontend refinement report

Date: 2026-11-01 (Asia/Colombo).

## 1. Executive summary

Implemented an incremental workflow refinement across the existing application. The eight numbered engineering groups follow the requested information architecture. Existing engineering services, IDs, evidence, approval controls and old route paths remain in use. All five confirmed QA defects have remediation implementations and focused regression coverage.

This is a software UI and regression assessment. It does not qualify a physical electronic design or establish manufacturing readiness. Original QA artifacts are preserved.

## 2. Repository inspection

Reviewed React 19/TypeScript routes, Tailwind 4 styles, Radix/shadcn-style primitives, domain workbenches, React Flow, project/AI contexts, typed API clients, tests and QA findings. [Initial route audit](initial_ui_audit.md) documents actual baseline screenshots. The committed frontend ran on comparison port 5174 with a test-only CORS proxy; the working frontend ran on 5173. Comparison-server shared dependency cache was isolated before final browser testing.

## 3. Design system

Reused existing primitives rather than introducing a second UI library. Added shared EngineeringState and WorkflowProgress. Improved title/body/table hierarchy, status colors, focus rings, narrow-screen boundaries, toolbar wrapping and internal table scrolling. [Component map](design-system.md) records equivalents for the requested reusable roles.

## 4. Navigation

Expandable groups: Project, 01 Requirements, 02 Architecture Research, 03 System Design, 04 Component Engineering, 05 Engineering Validation, 06 Traceability, 07 System Diagrams, 08 Final Engineering Package, Settings. Desktop collapse retains native title tooltips. Mobile navigation has a backdrop, close control, Escape handling, focus containment/restoration and an inert closed sidebar. Active links distinguish query views. Breadcrumbs show project, group and page. Project selector and AI status remain available.

Hardware completeness deep link: `#/verification?view=completeness`. Dedicated final package: `#/final-engineering-package`. Existing `#/verification` and `#/system-diagram` continue to work, including their original controls.

## 5. Dashboard

Nine actual-data engineering metrics, twelve milestone links with recorded/unknown states, prerequisite-derived next action, pending requirement decisions, scoped persisted recent activity, stage summaries, critical issues and final package link. Verification counts use backend coverage, rather than interpreting approval as a pass. Recent activity explicitly covers identity and functional-block updates only. Unsupported/unavailable state remains labeled; stage progress is guidance, not inferred approval.

## 6. Requirements

Natural-language editor retains existing draft/session history, validation, explicit analysis and extracted-result review. Added provider/model/connection guidance and direct links to structured review and identity settings. Structured register retains filters, inspectors, history and explicit human review; added stable ID/title/review sorting and 50-row pagination. Approval does not become engineering verification.

## 7. Manufacturer research

Existing source/evidence/coverage/architecture/history workbench retained, with shared shell, responsive boundaries and readable headings/tables. Actual browser tab captures cover every existing research view. No unsupported manufacturer claim was added or promoted.

## 8. Architecture comparison

Existing candidates, coverage, decision matrix, criteria, risks, AI recommendation and selection history retained. Actual tab interactions passed. Existing scores, mandatory failures and explicit human selection remain authoritative.

## 9. Functional architecture

Existing ten views, React Flow graph, block/dependency/interface records, requirement allocation and review/baseline history remain functional. Shared typography, status semantics and responsive layout apply. No interface speed, voltage or necessity was invented.

## 10. Power architecture

Fixed original toolbar overflow. Desktop grid, tablet internal strip and mobile select map to the same existing input categories. Existing sources, rails, converters, loads, modes, scenarios, batteries, calculations, warnings and reviews remain in place. Unknown values remain UNKNOWN; estimates remain distinct from measurements. Prerequisite links explain blocked editing.

## 11. Component engineering

Recommendations and human selection remain separate navigation entries and workbenches. Existing exact identity, datasheet, provenance, compatibility, quantity, alternatives, integration and power-review semantics remain intact. Shared table/status/layout improvements apply; no availability information or component MPN was fabricated.

## 12. Requirement verification

Existing plans, checks, evidence, calculation details, outcomes and review controls preserved. Direct navigation and dashboard coverage metrics improve access. UNKNOWN, missing evidence and human approval retain their existing semantics.

## 13. Hardware completeness

Direct query navigation opens the existing completeness workbench. Shared wrapping/grid boundaries fix phone overflow; native tables scroll internally. Existing findings, determinations, evidence, resolution plans and human review remain unchanged. Missing evidence is not relabeled as missing hardware.

## 14. Traceability

Existing thirteen views, graph, matrix, paths, change impact, reviews/history and exports retained. Browser interactions covered all views. Contextual workspace links retain selected-project context. No relationship or baseline is modified by navigation.

## 15. System diagrams

Added responsive artifact/canvas/inspector layout, keyboard-accessible artifact selection, type-specific node accents, styled controls and collapsible raw-source details. Existing five diagram types, fit/zoom, layout revisions, source links, review and exports remain. Source selection still has a native select alternative. Connections continue to come from backend projection; no nets or pin information was invented.

## 16. Final engineering package

Dedicated entry reuses the existing backend package and final-baseline services. Explicit actor, rationale and acknowledgement remain required. Existing diagram page retains its package controls for old deep links. Only supported PDF/ZIP/JSON package exports and SVG/PNG/JSON/CSV diagram exports are shown. Architecture approval is explicitly separate from manufacturing readiness.

## 17. AI settings

Allowlisted quota/model errors and sanitized technical codes; authentication, network and timeout distinctions preserved. Latest-request input/output/total tokens shown only when supplied. Missing usage is NOT_AVAILABLE, not zero. Credentials stay write-only; no key was used in this refinement. No cost/billing figure is invented.

## 18. Project settings

Identity editing now persists with the same project ID using expected identity revision. Additive SQLite migration tracks revision and updated time. Name/description validation and conflicting-write handling are explicit. Metadata that the backend does not persist remains clearly session-only.

## 19. QA defect remediation

[Separate remediation register](qa_defect_remediation.md) gives root causes, principal files, solutions, validation and limitations for BUG-001 through BUG-005. Historical `QA/` records were not rewritten.

## 20. Automated tests

See [machine-readable validation](validation.json) and `logs/` for final counts and exact command output. Rust domain/server/provider tests, TypeScript, ESLint, production build, frontend tests, rustfmt, cargo check and clippy were run. Existing positive React-to-Rust synthetic acceptance generated/reviewed five diagrams, froze final architecture and downloaded/inspected package exports. This synthetic test is separate from real device validation.

No electrical calculation engine, verification engine, completeness determination engine, traceability projection or approval service was changed. Rust regression includes the existing engineering numerical and workflow cases. Project DTO additions and provider transport diagnostics are the limited backend changes.

## 21. Browser tests

Real headless Chromium 151. Route loading, actual identity save/reload, desktop collapse, mobile drawer/Escape/deep link, 35 read-only tab interactions and sanitized quota error fixture. The quota response is explicitly intercepted; it is not a live provider success. Populated synthetic diagram selection, fit view, mobile layout and dedicated package view were also tested. No paid OpenAI request was made.

## 22. Responsive tests

All main routes plus direct completeness/package views at 1440×900, 1280×800, 768×1024 and 390×844. `after-browser.json` contains measured viewport/document widths. Wide tables remain inside scroll containers. Main route checks use an intentionally incomplete fixture; populated diagram checks use the existing synthetic engineering fixture.

## 23. Screenshots

[Before/after comparisons](before_after_comparison.md), [complete screenshot index](screenshots/index.json), [tab interaction results](interactions.json), [populated diagram results](diagram-browser.json). Original desktop captures are actual committed-source captures. No before capture is claimed for a newly introduced route. Synthetic fixture screenshots are labeled in filenames and index.

## 24. Remaining limitations

- Paid-provider generation and live billing telemetry were not repeated; original QA established exhausted credit. Error/usage behavior is tested through local mock providers and intercepted UI error fixtures.
- Session telemetry is a latest-request snapshot, not a persisted usage ledger or confirmed billing system.
- Existing individual domain workbenches were reused and restyled. New backend capabilities, consolidated cross-domain activity history and an automatic global baseline approval oracle were not invented. Header baseline guidance points to the recorded stage review.
- Native title tooltips are used for collapsed navigation; no additional tooltip dependency was introduced.
- Regular frontend runs leave opt-in integration fixtures skipped; the M12 diagram/package integration was explicitly run separately. Other opt-in external fixture suites were not all rerun.
- Browser checks are Chromium only. No native Tauri, Safari/Firefox, physical hardware or assistive-technology certification is claimed. Keyboard and responsive checks do not constitute a complete WCAG audit.
- No large-dataset stress benchmark was run. Requirement pagination and additional lazy routes are implemented; no unsupported performance claim is made.
- Local single-user security model remains unchanged; project metadata outside identity is still session-only.

## 25. Recommended next steps

Review the updated UI with representative real project data and screen-reader users. Restore provider credit before a separately authorized live AI acceptance run. If needed, add a persisted usage ledger and consolidated activity endpoint as separate scoped work. Keep final engineering approval evidence-driven and human-controlled.

## Final validation summary

186 Rust tests passed (5 opt-in fixtures ignored); 92 frontend tests passed (12 opt-in tests skipped); the separately enabled diagram/package integration passed. TypeScript, ESLint, production build, rustfmt, cargo check and clippy passed. Chromium: 64 responsive route checks, 41 interactions and 7 populated diagram checks passed; 123 screenshots retained. No paid AI calls.
