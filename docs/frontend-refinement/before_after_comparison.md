# Before / after comparison

Actual committed-source desktop captures compared with final 1440px captures. These are isolated QA fixtures, so IDs may differ; comparisons concern UI behavior and layout, not engineering design equivalence.

| Page | Before | After | Change and result |
|---|---|---|---|
| `/` | [Before](screenshots/before-1440-dashboard.png) | [After](screenshots/after-1440-dashboard.png) | Health metrics, twelve milestones, prerequisite guidance and scoped activity. Route/overflow PASS. |
| `/requirements` | [Before](screenshots/before-1440-requirements.png) | [After](screenshots/after-1440-requirements.png) | Analysis readiness and connected review/identity navigation. Route/overflow PASS. |
| `/engineering-requirements` | [Before](screenshots/before-1440-engineering-requirements.png) | [After](screenshots/after-1440-engineering-requirements.png) | Readable table, sort and pagination; existing review preserved. Route/overflow PASS. |
| `/reference-architectures` | [Before](screenshots/before-1440-reference-architectures.png) | [After](screenshots/after-1440-reference-architectures.png) | Grouped navigation, typography, status and responsive boundaries; existing domain workbench reused. Route/overflow PASS. |
| `/architecture-comparison` | [Before](screenshots/before-1440-architecture-comparison.png) | [After](screenshots/after-1440-architecture-comparison.png) | Grouped navigation, typography, status and responsive boundaries; existing domain workbench reused. Route/overflow PASS. |
| `/functional-blocks` | [Before](screenshots/before-1440-functional-blocks.png) | [After](screenshots/after-1440-functional-blocks.png) | Grouped navigation, typography, status and responsive boundaries; existing domain workbench reused. Route/overflow PASS. |
| `/power-architecture` | [Before](screenshots/before-1440-power-architecture.png) | [After](screenshots/after-1440-power-architecture.png) | Bounded responsive input navigation; original overflow fixed. Route/overflow PASS. |
| `/components` | [Before](screenshots/before-1440-components.png) | [After](screenshots/after-1440-components.png) | Grouped navigation, typography, status and responsive boundaries; existing domain workbench reused. Route/overflow PASS. |
| `/component-selection` | [Before](screenshots/before-1440-component-selection.png) | [After](screenshots/after-1440-component-selection.png) | Grouped navigation, typography, status and responsive boundaries; existing domain workbench reused. Route/overflow PASS. |
| `/verification` | [Before](screenshots/before-1440-verification.png) | [After](screenshots/after-1440-verification.png) | Grouped navigation, typography, status and responsive boundaries; existing domain workbench reused. Route/overflow PASS. |
| `/traceability` | [Before](screenshots/before-1440-traceability.png) | [After](screenshots/after-1440-traceability.png) | Grouped navigation, typography, status and responsive boundaries; existing domain workbench reused. Route/overflow PASS. |
| `/system-diagram` | [Before](screenshots/before-1440-system-diagram.png) | [After](screenshots/after-1440-system-diagram.png) | Responsive artifact/canvas/inspector; native selection and existing review retained. Route/overflow PASS. |
| `/ai-settings` | [Before](screenshots/before-1440-ai-settings.png) | [After](screenshots/after-1440-ai-settings.png) | Sanitized quota errors and nullable usage snapshot. Route/overflow PASS. |
| `/project-settings` | [Before](screenshots/before-1440-project-settings.png) | [After](screenshots/after-1440-project-settings.png) | Editable revision-checked persisted identity. Route/overflow PASS. |

New direct views have no fabricated before image:

- [Hardware Completeness](screenshots/after-1440-verification_view_completeness.png): previously accessed inside Verification.
- [Final Engineering Package](screenshots/after-1440-final-engineering-package.png): previously embedded in System Diagram.

## Populated synthetic diagrams

These screenshots use existing synthetic software-test baselines, not verified real component designs.
- [synthetic-diagram-COMPONENT_ARCHITECTURE.png](screenshots/synthetic-diagram-COMPONENT_ARCHITECTURE.png)
- [synthetic-diagram-FUNCTIONAL_ARCHITECTURE.png](screenshots/synthetic-diagram-FUNCTIONAL_ARCHITECTURE.png)
- [synthetic-diagram-INTERFACE_ARCHITECTURE.png](screenshots/synthetic-diagram-INTERFACE_ARCHITECTURE.png)
- [synthetic-diagram-POWER_DISTRIBUTION.png](screenshots/synthetic-diagram-POWER_DISTRIBUTION.png)
- [synthetic-diagram-SYSTEM_OVERVIEW.png](screenshots/synthetic-diagram-SYSTEM_OVERVIEW.png)
- [synthetic-diagram-mobile.png](screenshots/synthetic-diagram-mobile.png)
- [synthetic-final-package.png](screenshots/synthetic-final-package.png)

## Tab screenshots

35 actual read-only tab captures are indexed in `screenshots/index.json`. Before-tab images were not separately recaptured in this phase; the prior QA screenshot set remains available. No unseen before-tab comparison is claimed.

## Responsive result

16 route/view entries × four requested viewport sizes = 64 checks, all without document overflow or uncaught page exceptions. Contact sheets for all four sizes were visually inspected. Internal table overflow remains intentional.
