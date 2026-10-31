# Shared component map

Reuse is preferred over parallel component libraries. Existing components retain their public props and engineering behavior.

| Requested role | Implementation |
|---|---|
| PageHeader / SectionHeader | AppShell heading / Panel heading |
| EngineeringStatusBadge / BaselineStatus | StatusBadge (text, icon and semantic color) |
| WorkflowProgress | engineering/WorkflowProgress |
| RequirementCard | requirements/RequirementWorkbench rows and inspector |
| EngineeringMetricCard | Panel.tsx Metric |
| ApprovalPanel | Existing domain workbench review controls; no generic approval bypass |
| EvidenceReference / SourceDocumentCard | engineering/Evidence and research workbench |
| ComponentCard | components workbench and engineering/ComponentDetails |
| EngineeringDataTable | common/DataTable plus existing domain tables |
| Empty / Error / Loading / blocked state | engineering/EngineeringState and existing domain states |
| EngineeringInspector | common/DetailPanel and diagrams/DiagramInspector |
| DiagramToolbar | Existing React Flow controls and workbench actions |
| EngineeringIssuePanel | Existing domain issue panels |
| EngineeringActionBar | common/Button and workbench toolbar |

Status semantics: PASS/VERIFIED green; FAIL/CRITICAL red; WARNING amber; NOT_VERIFIED gray; PENDING_REVIEW blue; STALE orange; APPROVED/ENGINEER_APPROVED green with explicit label. Engineer approval remains distinct from verification.

Tables retain internal scroll containers; no clipping document-level overflow. Power inputs use desktop grid, tablet scroll and narrow-screen selector. Keep native keyboard controls, focus rings, skip link and Radix inspectors. No new dependencies or fabricated UI scores.
