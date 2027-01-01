# About & Acknowledgements UI Addition

## Summary and placement

Added a small **About & Acknowledgements** button to the existing application footer, after its existing items. It opens an informational dialog with the exact creator note, engineering limitations, open-source statement, acknowledgements, attribution and URLs supplied in the request. No primary navigation entry or route was added.

## Files and reused components

- `frontend/src/components/layout/AboutAcknowledgements.tsx` — new isolated component with local open/close state and exact informational content.
- `frontend/src/components/layout/AppShell.tsx` — imports the component and places it in the footer; existing footer items retain their order.
- `frontend/src/styles.css` — scoped content spacing/wrapping and footer-button wrapping.
- `frontend/src/test/about.test.tsx` — two focused tests.

Reuses existing `Button`, `DetailPanel`, Radix modal behavior, typography, colors, overlay, close control and scrollable body. Escape closes the dialog, focus stays inside while open, and focus returns to the trigger on close. GitHub and Protonest links open in new tabs with `rel="noopener noreferrer"`.

## Validation

| Check | Result |
| --- | --- |
| TypeScript `tsc -b` | PASS |
| ESLint `. --max-warnings 0` | PASS |
| Full Vitest suite | 99 passed, 12 existing integration fixtures skipped; no failures |
| Focused tests after final footer ordering | 2 passed |
| Production Vite build | PASS |
| Responsive browser checks | 5/5 passed |
| Existing engineering route smoke checks | 12/12 passed in demo mode |
| Mobile navigation | PASS |
| Browser console/page errors | None |
| Whitespace diff check | PASS |

The focused tests cover trigger visibility, keyboard opening, content, both safe external links, Escape dismissal, focus restoration and close-button dismissal. Browser checks cover 390×844, 768×1024, 1280×800, 1440×900 and 1920×1080; dialog bounds, document overflow, content scrolling, close-button accessibility and keyboard focus all pass. The existing modal prevents background interaction. Desktop and mobile dialog screenshots were visually inspected.

Browser route smoke checks include both `/verification` and `/verification?view=completeness`, plus the other ten engineering workspaces. They check rendering/navigation in demo mode; they do not claim a new live-backend or physical engineering qualification. Previous QA reports remain unchanged.

## Evidence and environment

New evidence is stored separately in `UI_About_Evidence/`: browser script/results, desktop/mobile footer and dialog screenshots, and validation logs. The shell has no npm executable; the installed Node runtime invoked the exact repository script tools/arguments directly (TypeScript, ESLint, Vitest and Vite), without dependency changes. Browser automation served a temporary local frontend copy with matching modified source files. An initial isolated-copy typecheck lacked repository fixture paths; restoring those paths resolved the environmental failure. The original repository typecheck, lint, full tests and build also passed.

## Scope protection

Only the four frontend files listed above were added or edited for this UI addition. Existing QA3 remediation changes were preserved. No backend code, database/schema, APIs, AI integrations, engineering calculations, milestone routes, project data, approvals or engineering business logic were intentionally modified. No dependencies were upgraded. Changes remain uncommitted.
