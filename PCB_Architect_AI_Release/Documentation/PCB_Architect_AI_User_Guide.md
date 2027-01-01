# PCB Architect AI
## Installation, User Guide, and Engineering Workflow Explanation

Version 0.1.0 | Prepared 8 November 2026 | Creator: M. L. Ruberu

Release candidate documentation. Platform status is stated explicitly; a configured installer pipeline is not a tested installer. No paid AI request is needed to read this guide or create a manual project.

## Contents

1. Introduction and release availability
2. Installation by platform
3. First-run setup
4. Twelve engineering workspaces
5. BLE environmental monitor demonstration
6. Projects, exports, backup and restore
7. Engineering limitations
8. Troubleshooting
9. Credits and official references

## Introduction and release availability

PCB Architect AI helps electronics engineers, students, researchers and hobbyists organize requirements, research evidence, compare architectures, plan functions and power, select components and review engineering traceability. It keeps human approval separate from verification. It does not fabricate a validated circuit, a routed PCB or a compliance certificate.

Use the accompanying Release_Validation_Report and Release_Manifest as the authority for available artifacts and platform test results. Only install an artifact actually listed there. Windows/Linux/Intel instructions below are maintainer-prepared procedures until those native builds and installation tests pass. No public hosted website is claimed.

![Application icon](../Screenshots/application-icon.png)
Figure 1. Application icon derived from this project's existing PCB/chip artwork.

## Installation by platform

### Windows 10/11 x64 - native runner required

When a tested setup EXE or MSI is published, verify its SHA-256 and publisher signature against the manifest, run the installer and follow its prompts. The configured NSIS installer is per-user and provides Start Menu/uninstall integration; confirm shortcut options during native acceptance. Microsoft WebView2 is required and the configured installer downloads its bootstrapper if necessary, so initial installation may need internet access. Rust, Node and Python are maintainer tools, not end-user requirements. No Windows installer or installation screenshot is fabricated in this guide. ARM64 Windows remains unvalidated.

### macOS - native candidate status in the release report

Use only an app/DMG listed in the manifest. Open the DMG, copy PCB Architect AI to Applications, eject it and launch the app. Keep the application-data folder when upgrading. Apple Silicon and Intel are separate targets. Unsigned/unnotarized development candidates may be blocked by Gatekeeper and are not qualified for public distribution. Do not disable Gatekeeper globally. A successful compile is not evidence of DMG installation, Dock launch or notarization; check the report's actual results. No unperformed installer action is illustrated as completed.

### Linux - native runner required

Use a tested package for your distribution. For an AppImage, mark the file executable using the file manager's Permissions panel, then double-click it. For Debian, open the DEB with the distribution's software installer. Proposed builds target Ubuntu24.04 x64 with WebKitGTK4.1, GTK3 and D-Bus Secret Service; some AppImage environments additionally need FUSE support. Packages are not guaranteed on every distribution. Do not install an RPM on Debian or assume ARM support. No Linux installation screenshot is fabricated.

### Web - private owner deployment

The operator deploys Web/deployment behind HTTPS with authentication and persistent storage. Open the operator-provided HTTPS address and sign in. Do not send your key to an untrusted host. This version has no public multi-user account/tenant model: one authenticated owner per isolated deployment. Browser users need no developer runtime. See Web/README.md for operator setup, backups and security limitations.

## First-run setup

Desktop starts its own local backend and stores projects under your operating-system application-data folder, outside the installed app. A first-run welcome provides Configure AI provider, Create first project, and Skip setup for now. Closing or skipping does not send AI requests or approve engineering records. You can open AI Provider Settings later.

Choose a supported provider and exact compatible model; enter the key, save settings, then explicitly test. Tests send a small completion and may incur charges. Desktop uses the operating-system credential store with no plaintext fallback. Unlock it if saving fails. The web/local-server UI holds keys only in backend memory unless an operator configures a managed startup secret. Saving with another provider replaces the previous configuration; the tool never silently switches providers. Use Remove saved provider to delete settings/key. Manual work does not require an API key.

![AI Provider Settings](../Screenshots/ai-settings.png)
Figure 2. Current application provider settings. No real credential is shown. See the separate API key guide for account/billing setup.

![Native first-run welcome](../Screenshots/macos-first-launch.png)
Figure 3. Actual Apple Silicon development app welcome. Installer/signing status is separate and recorded in the release report.

![Native project saved](../Screenshots/macos-project-created.png)
Figure 4. A synthetic project saved through the native app without an API key.

## Twelve engineering workspaces

The following screenshots are new captures of the current frontend with synthetic demonstration data. All numerical examples, component records, mock documents and approvals in the demonstration are software-test inputs, not verified manufacturer specifications. The screenshot project is explicitly labelled as a demonstration. Never reuse its fake parts or accepted risks for hardware.

### 01. Natural Language Requirements

Purpose: Describe the product in plain English.

Input: A saved project and product description, including operating conditions and known limits.

Controls: Create project, edit the product description, then request analysis only when AI is configured.

Output: A saved description and proposed extracted requirement records.

Human review: Check each numeric value against your original statement. Missing values need clarification; do not let an assumption become an approved requirement.

Common errors: No provider configured, network errors, or ambiguous quantities. Save manual requirements or clarify the source; do not repeatedly generate blindly.

![Natural Language Requirements](../Screenshots/requirements.png)
Figure 5. Current natural language requirements workspace with clearly synthetic demonstration data.

### 02. Structured Engineering Requirements

Purpose: Turn the description into a reviewable requirement register.

Input: Extracted or manually entered requirements, source excerpts and units.

Controls: Inspect the register, edit drafts, answer clarification issues, approve or reject individual records.

Output: An engineer-reviewed requirement baseline; approval remains separate from verification.

Human review: Review source, value, unit, priority, applicability and acceptance criteria. Only approve what you can justify.

Common errors: Unresolved issues can block approval. Editing approved inputs can make downstream results stale.

![Structured Engineering Requirements](../Screenshots/engineering-requirements.png)
Figure 6. Current structured engineering requirements workspace with clearly synthetic demonstration data.

### 03. Manufacturer Reference Architecture Search

Purpose: Collect relevant manufacturer material with inspectable evidence.

Input: Approved requirements, search terms, trusted public manufacturer URLs or imported references.

Controls: Search or import references, inspect retrieval status and evidence, review candidates.

Output: Retrieved source records and proposed reference architectures with provenance.

Human review: Open original documents and confirm relevance, revision, identity and quoted context.

Common errors: Unavailable/blocked URLs or missing manufacturer coverage are not evidence that a device does not exist. Use a trusted source and record unknowns.

![Manufacturer Reference Architecture Search](../Screenshots/reference-architectures.png)
Figure 7. Current manufacturer reference architecture search workspace with clearly synthetic demonstration data.

### 04. Architecture Comparison

Purpose: Compare feasible system approaches against requirements.

Input: Reviewed reference architectures, required capabilities, comparison criteria and weights.

Controls: Inspect candidate coverage, configure weights, evaluate, review risks, then record a human selection.

Output: A versioned selected architecture, with rationale and unresolved issues.

Human review: Mandatory eligibility matters before ranking. AI recommendations and weighted scores are not engineering approval.

Common errors: Unknown capabilities and missing evidence can make a candidate incomplete. Revise the inputs rather than accepting a score without evidence.

![Architecture Comparison](../Screenshots/architecture-comparison.png)
Figure 8. Current architecture comparison workspace with clearly synthetic demonstration data.

### 05. Functional Blocks

Purpose: Describe the required functions, interfaces and dependencies.

Input: The current human-selected architecture and approved requirements.

Controls: Generate or manually define blocks, inspect the diagram/table, allocate requirements, review issues and approve a baseline.

Output: A functional architecture with parent/child blocks, interfaces and traceable allocations.

Human review: Confirm that essential support functions are present. Check issue history; a historical acceptance may not apply to a changed condition.

Common errors: Changed architecture revisions require reconfirmation. Missing dependencies and incomplete interface details require review.

![Functional Blocks](../Screenshots/functional-blocks.png)
Figure 9. Current functional blocks workspace with clearly synthetic demonstration data.

### 06. Power Architecture

Purpose: Plan sources, rails, conversion, loads and operating scenarios.

Input: Functional loads, source/battery data, voltages, current modes, converter estimates and provenance.

Controls: Define sources/rails/converters/loads/scenarios, calculate budgets, review issues, then approve the current plan.

Output: Deterministic budgets and battery estimates with explicit assumptions and review status.

Human review: Check peak current, duty cycle, efficiency and battery conditions against manufacturer data. Recalculate after technical changes.

Common errors: Unknown current is not zero. Accepted risks are scoped to the reviewed condition; changes need a fresh decision. An accepted risk does not erase a technical problem.

![Power Architecture](../Screenshots/power-architecture.png)
Figure 10. Current power architecture workspace with clearly synthetic demonstration data.

### 07. Component Recommendations

Purpose: Find candidate parts and inspect evidence-backed compatibility.

Input: Required functional blocks, electrical constraints and exact manufacturer part identifiers.

Controls: Search or manually import a candidate, inspect identity/evidence, compare candidates and record reviews.

Output: Candidate records and compatibility checks; unknown parameters remain not verified.

Human review: Use exact MPNs and current datasheets. Check package variants, voltage, interfaces, power and mechanical limits.

Common errors: A search hit is not a confirmed identity. Incomplete global coverage, unavailable datasheets and ambiguous part variants require investigation.

![Component Recommendations](../Screenshots/components.png)
Figure 11. Current component recommendations workspace with clearly synthetic demonstration data.

### 08. Human Component Selection

Purpose: Choose physical implementations and allocate them to functions.

Input: Reviewed candidates, quantities, intended roles, functional allocations and integration constraints.

Controls: Compare, select components, allocate functions, validate the architecture and explicitly approve a baseline.

Output: A versioned selected-component baseline, quantities and allocation records.

Human review: Confirm integrated versus discrete functions, dependency coverage, unresolved compatibility and power impact.

Common errors: Changing a component may require power review and downstream regeneration. Selection does not prove a datasheet value or satisfy a missing interface automatically.

![Human Component Selection](../Screenshots/component-selection.png)
Figure 12. Current human component selection workspace with clearly synthetic demonstration data.

### 09. Requirement Verification

Purpose: Check whether the architecture meets each approved requirement.

Input: Approved requirements, current component/power/functional baselines and supporting evidence.

Controls: Generate plans, inspect mappings, run verification, review checks/calculations and approve a report when appropriate.

Output: PASS, FAIL, WARNING or NOT VERIFIED results with inspectable evidence.

Human review: Confirm that the chosen method and input data support the conclusion. An exception is a recorded decision, not a conversion from FAIL to PASS.

Common errors: A missing parameter must remain unknown. A changed source baseline can make a prior run stale; rerun against the current inputs.

![Requirement Verification](../Screenshots/verification.png)
Figure 13. Current requirement verification workspace with clearly synthetic demonstration data.

### 10. Hardware Completeness

Purpose: Investigate missing or unverified implementation dependencies.

Input: The current architecture, component baseline and supporting manufacturer evidence.

Controls: Open Verification → Hardware Completeness, run analysis, inspect findings, confirm/reject/request evidence and create resolution plans.

Output: Separate required-block coverage, unallocated functions, missing evidence and confirmed/likely missing hardware findings.

Human review: Distinguish a model allocation gap from physical absence. A rechargeable battery charger is not automatically a protection circuit.

Common errors: A function can be integrated, provided by a protected pack or external hardware. Incomplete evidence must not become a false claim of confirmed missing hardware.

![Hardware Completeness](../Screenshots/completeness.png)
Figure 14. Current hardware completeness workspace with clearly synthetic demonstration data.

### 11. Engineering Traceability

Purpose: Follow relationships from requirements to implementation and verification.

Input: Approved upstream records, evidence links, findings and current verification outputs.

Controls: Inspect the matrix/graph, forward/backward relationships, issues and dry-run change impact; export a reviewed view.

Output: Traceability coverage and explicit broken/stale/orphan relationship findings.

Human review: A traceable requirement may still FAIL verification. Inspect the actual connected evidence and current baseline revisions.

Common errors: Unlinked records and stale relationships require repair and review. A proposed link is not an approved engineering relationship.

![Engineering Traceability](../Screenshots/traceability.png)
Figure 15. Current engineering traceability workspace with clearly synthetic demonstration data.

### 12. System Block Diagrams and Final Package

Purpose: Present a reviewed system architecture and export its engineering handoff.

Input: Current approved baselines and reviewed verification/completeness/traceability context.

Controls: Choose a diagram type, generate/open the current revision, adjust presentation layout, review/approve it and generate the final package.

Output: Versioned diagrams and PDF/CSV/JSON/SVG/PNG/ZIP exports.

Human review: Check current versus historical selections, unresolved issues, source revisions and exported counts before sharing.

Common errors: Stale sources can prevent approval or package generation. Choose a writable destination; retry after inspecting the error. Do not treat a diagram as a schematic or a routed PCB.

![System Block Diagrams and Final Package](../Screenshots/system-diagram.png)
Figure 16. Current system block diagrams and final package workspace with clearly synthetic demonstration data.

![Final engineering package](../Screenshots/final-package.png)
Figure 17. Current final-package workspace with the synthetic demonstration baseline.

## BLE environmental monitor demonstration

The safe example is a battery-powered BLE environmental monitoring device. Begin with a description stating the environmental quantities to measure, reporting interval, battery chemistry, desired runtime and operating limits. Enter only values supplied by your actual product requirements; missing values remain unknown. The release regression creates a disposable file-backed demonstration and exercises M1–M12 with deterministic mock provider documents. Its software-test parts are deliberately synthetic, even where a test document uses a manufacturer domain. This is a walkthrough of software state transitions, not a parts recommendation.

Follow the twelve workspaces in order: approve requirements; review research; compare/select an architecture; review functional and power plans; investigate candidates; explicitly choose/allocate parts; run verification and completeness; review traceability; generate and inspect diagrams and the final package. A human decision is needed at each relevant approval step. Rejected identities may remain in JSON history with explicit context. FAIL and NOT VERIFIED results must remain visible. Do not copy test harness risk acceptances into real designs.

![Dashboard](../Screenshots/dashboard.png)
Figure 18. Disposable BLE demonstration dashboard; no personal or production project data is used.

## Projects, exports, backup and restore

Create a project in Requirements, select existing projects in the top project selector, and inspect Project Settings for available actions. Live project changes are persisted through the backend; demo mode is synthetic and cannot persist real engineering work. Workspaces may require explicit Save, Review or Approve actions: do not assume a displayed draft is approved.

Desktop data location uses the stable bundle identifier com.pcbarchitect.ai: macOS ~/Library/Application Support/com.pcbarchitect.ai, Windows the per-user AppData/Roaming application directory, Linux the per-user XDG data directory (normally ~/.local/share/com.pcbarchitect.ai). The actual OS-resolved directory is authoritative. projects.db is separate from the installation and survives application replacement. On existing-data launch the desktop creates a consistent backup under backups/ before migrations. Retain backups securely and manage disk space; no automatic retention deletion is enabled.

Close the app before manual backup/restore. Copy the entire data folder, not a live DB alone; use SQLite's supported backup tools for an online copy. To restore, retain the damaged/current folder elsewhere, restore a verified backup to the correct app-data directory with the app stopped, and relaunch. API credentials are in the OS store and are not part of a DB backup. Test restore to a disposable copy first. This candidate retains a bundled SQLite dependency advisory (RUSTSEC-2026-0459); do not open or import database/WAL files from untrusted parties. A reviewed database-driver upgrade is required before public release. Development DB import is explicit/offline: back up both locations, stop all writers, validate database integrity and schema compatibility, and copy a known-good development DB into an empty desktop data location; never automatically overwrite an existing projects.db. Do not copy a live WAL database without its committed state.

Hosted instances use the operator's persistent volume, not browser localStorage. Ask the operator about encrypted backups and retention. Never share the same instance/login between independent tenants.

Export from the final engineering package/diagram workspace. Desktop uses a native Save dialog for final-package binary downloads; browser builds download through the browser. Choose a writable destination and inspect the PDF, CSV, JSON, SVG, PNG and ZIP contents. Historical packages are immutable and may predate current inputs. The saved package contains engineering records, not your provider secret.

![Native export Save dialog](../Screenshots/macos-export-dialog.png)
Figure 19. Actual native Save dialog used to export the synthetic engineering package.

## Engineering limitations

AI results may be incomplete or inaccurate. Global manufacturer/component coverage is not exhaustive. UNKNOWN is not PASS, traceable is not verified, and engineer approval is not physical proof. The tool does not replace datasheet review, circuit-design verification, PCB-layout verification, electrical safety analysis, prototype testing or compliance testing. Recheck battery safety, voltage/current limits, RF integration, signal integrity, mechanical constraints and manufacturer revisions independently.

## Troubleshooting

| Symptom | What to do |
| --- | --- |
| App does not start | Check the platform/architecture and artifact hash. Consult the startup message; do not disable OS security globally. Unsigned builds are limited candidates. |
| Already running | Close the existing instance and relaunch. Never delete a live lock/data file to force a second writer. |
| Backend startup failure | Check app-data permissions, free disk space and OS credential-store availability. No terminal is required for ordinary installed use. |
| Database/migration error | Keep the failed data intact. Restore a verified backup with the app stopped; never delete the only database. |
| Invalid key | Verify the correct project key, permissions and endpoint; replace/remove it in settings. |
| Insufficient API credit | Check OpenAI Platform billing and usage. A ChatGPT subscription is not API credit. |
| AI generation failure | Check model/protocol compatibility, network, timeout and rate limits. Do not silently switch providers or repeatedly incur charges. |
| Export failure | Inspect source staleness/review requirements, free space and destination permissions; choose a new location. |
| Missing manufacturer data | Import a trusted source or record the missing evidence. Never invent a specification. |
| Unsupported platform | Wait for a tested native artifact or use an operator-managed web instance. |

## Credits and acknowledgements

### About PCB Architect AI

**A Note from the Creator**

PCB Architect AI was developed entirely with the assistance of artificial intelligence. My contribution was the original concept, ideas, and engineering direction, while AI tools were used to implement the software.

Please note that this tool may not always produce complete or accurate results. Its component database, manufacturer references, and engineering recommendations may not cover every electronic component or technology developed worldwide, including those from Japan, China, Russia, Europe, Taiwan, and other regions.

All AI-generated engineering results should be independently reviewed and verified before being used in real hardware designs.

The codebase is intended to be open-source. You are welcome to clone, modify, improve, and use the project in accordance with its published license.

### Acknowledgements

I would like to express my sincere gratitude to my colleagues at Protonest, especially Mr. U. Kumarasena, Mr. Chathushka, Mr. Binura, Mr. Pasindu, Mr. Bhanuka, Mr. Abinayan, and everyone else who contributed valuable feedback, suggestions, and encouragement throughout this project.

Thank you for your support and contributions.

**M. L. Ruberu**

Creator — PCB Architect AI

GitHub: https://github.com/Ruberu007

Protonest: https://protonest.co

![About and Acknowledgements](../Screenshots/about.png)
Figure 20. Current application's unchanged acknowledgement text and creator attribution.

## Official references

- Tauri prerequisites: https://v2.tauri.app/start/prerequisites/
- Tauri distribution: https://v2.tauri.app/distribute/
- OpenAI quickstart: https://developers.openai.com/api/docs/quickstart
- OpenAI API key/security guidance: https://developers.openai.com/api/docs/guides/api-keys
- OpenAI pricing: https://developers.openai.com/api/docs/pricing

Platform packaging and license/notice status must be checked in the accompanying release report before public distribution.
