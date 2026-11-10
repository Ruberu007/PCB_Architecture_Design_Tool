from pathlib import Path
from datetime import date
root=Path(__file__).resolve().parents[2];docs=root/'PCB_Architect_AI_Release/Documentation'
steps=[
('Natural Language Requirements','requirements','Describe the product in plain English.','A saved project and product description, including operating conditions and known limits.','Create project, edit the product description, then request analysis only when AI is configured.','A saved description and proposed extracted requirement records.','Check each numeric value against your original statement. Missing values need clarification; do not let an assumption become an approved requirement.','No provider configured, network errors, or ambiguous quantities. Save manual requirements or clarify the source; do not repeatedly generate blindly.'),
('Structured Engineering Requirements','engineering-requirements','Turn the description into a reviewable requirement register.','Extracted or manually entered requirements, source excerpts and units.','Inspect the register, edit drafts, answer clarification issues, approve or reject individual records.','An engineer-reviewed requirement baseline; approval remains separate from verification.','Review source, value, unit, priority, applicability and acceptance criteria. Only approve what you can justify.','Unresolved issues can block approval. Editing approved inputs can make downstream results stale.'),
('Manufacturer Reference Architecture Search','reference-architectures','Collect relevant manufacturer material with inspectable evidence.','Approved requirements, search terms, trusted public manufacturer URLs or imported references.','Search or import references, inspect retrieval status and evidence, review candidates.','Retrieved source records and proposed reference architectures with provenance.','Open original documents and confirm relevance, revision, identity and quoted context.','Unavailable/blocked URLs or missing manufacturer coverage are not evidence that a device does not exist. Use a trusted source and record unknowns.'),
('Architecture Comparison','architecture-comparison','Compare feasible system approaches against requirements.','Reviewed reference architectures, required capabilities, comparison criteria and weights.','Inspect candidate coverage, configure weights, evaluate, review risks, then record a human selection.','A versioned selected architecture, with rationale and unresolved issues.','Mandatory eligibility matters before ranking. AI recommendations and weighted scores are not engineering approval.','Unknown capabilities and missing evidence can make a candidate incomplete. Revise the inputs rather than accepting a score without evidence.'),
('Functional Blocks','functional-blocks','Describe the required functions, interfaces and dependencies.','The current human-selected architecture and approved requirements.','Generate or manually define blocks, inspect the diagram/table, allocate requirements, review issues and approve a baseline.','A functional architecture with parent/child blocks, interfaces and traceable allocations.','Confirm that essential support functions are present. Check issue history; a historical acceptance may not apply to a changed condition.','Changed architecture revisions require reconfirmation. Missing dependencies and incomplete interface details require review.'),
('Power Architecture','power-architecture','Plan sources, rails, conversion, loads and operating scenarios.','Functional loads, source/battery data, voltages, current modes, converter estimates and provenance.','Define sources/rails/converters/loads/scenarios, calculate budgets, review issues, then approve the current plan.','Deterministic budgets and battery estimates with explicit assumptions and review status.','Check peak current, duty cycle, efficiency and battery conditions against manufacturer data. Recalculate after technical changes.','Unknown current is not zero. Accepted risks are scoped to the reviewed condition; changes need a fresh decision. An accepted risk does not erase a technical problem.'),
('Component Recommendations','components','Find candidate parts and inspect evidence-backed compatibility.','Required functional blocks, electrical constraints and exact manufacturer part identifiers.','Search or manually import a candidate, inspect identity/evidence, compare candidates and record reviews.','Candidate records and compatibility checks; unknown parameters remain not verified.','Use exact MPNs and current datasheets. Check package variants, voltage, interfaces, power and mechanical limits.','A search hit is not a confirmed identity. Incomplete global coverage, unavailable datasheets and ambiguous part variants require investigation.'),
('Human Component Selection','component-selection','Choose physical implementations and allocate them to functions.','Reviewed candidates, quantities, intended roles, functional allocations and integration constraints.','Compare, select components, allocate functions, validate the architecture and explicitly approve a baseline.','A versioned selected-component baseline, quantities and allocation records.','Confirm integrated versus discrete functions, dependency coverage, unresolved compatibility and power impact.','Changing a component may require power review and downstream regeneration. Selection does not prove a datasheet value or satisfy a missing interface automatically.'),
('Requirement Verification','verification','Check whether the architecture meets each approved requirement.','Approved requirements, current component/power/functional baselines and supporting evidence.','Generate plans, inspect mappings, run verification, review checks/calculations and approve a report when appropriate.','PASS, FAIL, WARNING or NOT VERIFIED results with inspectable evidence.','Confirm that the chosen method and input data support the conclusion. An exception is a recorded decision, not a conversion from FAIL to PASS.','A missing parameter must remain unknown. A changed source baseline can make a prior run stale; rerun against the current inputs.'),
('Hardware Completeness','completeness','Investigate missing or unverified implementation dependencies.','The current architecture, component baseline and supporting manufacturer evidence.','Open Verification → Hardware Completeness, run analysis, inspect findings, confirm/reject/request evidence and create resolution plans.','Separate required-block coverage, unallocated functions, missing evidence and confirmed/likely missing hardware findings.','Distinguish a model allocation gap from physical absence. A rechargeable battery charger is not automatically a protection circuit.','A function can be integrated, provided by a protected pack or external hardware. Incomplete evidence must not become a false claim of confirmed missing hardware.'),
('Engineering Traceability','traceability','Follow relationships from requirements to implementation and verification.','Approved upstream records, evidence links, findings and current verification outputs.','Inspect the matrix/graph, forward/backward relationships, issues and dry-run change impact; export a reviewed view.','Traceability coverage and explicit broken/stale/orphan relationship findings.','A traceable requirement may still FAIL verification. Inspect the actual connected evidence and current baseline revisions.','Unlinked records and stale relationships require repair and review. A proposed link is not an approved engineering relationship.'),
('System Block Diagrams and Final Package','system-diagram','Present a reviewed system architecture and export its engineering handoff.','Current approved baselines and reviewed verification/completeness/traceability context.','Choose a diagram type, generate/open the current revision, adjust presentation layout, review/approve it and generate the final package.','Versioned diagrams and PDF/CSV/JSON/SVG/PNG/ZIP exports.','Check current versus historical selections, unresolved issues, source revisions and exported counts before sharing.','Stale sources can prevent approval or package generation. Choose a writable destination; retry after inspecting the error. Do not treat a diagram as a schematic or a routed PCB.')]
header='''# PCB Architect AI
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

## Twelve engineering workspaces

The following screenshots are new captures of the current frontend with synthetic demonstration data. All numerical examples, component records, mock documents and approvals in the demonstration are software-test inputs, not verified manufacturer specifications. The screenshot project is explicitly labelled as a demonstration. Never reuse its fake parts or accepted risks for hardware.

'''
text=header
for i,(title,slug,purpose,inputs,controls,output,review,errors) in enumerate(steps,1):
 text+=f'### {i:02d}. {title}\n\nPurpose: {purpose}\n\nInput: {inputs}\n\nControls: {controls}\n\nOutput: {output}\n\nHuman review: {review}\n\nCommon errors: {errors}\n\n![{title}](../Screenshots/{slug}.png)\nFigure {i+2}. Current {title.lower()} workspace with clearly synthetic demonstration data.\n\n'
text+='''## BLE environmental monitor demonstration

The safe example is a battery-powered BLE environmental monitoring device. Begin with a description stating the environmental quantities to measure, reporting interval, battery chemistry, desired runtime and operating limits. Enter only values supplied by your actual product requirements; missing values remain unknown. The release regression creates a disposable file-backed demonstration and exercises M1–M12 with deterministic mock provider documents. Its software-test parts are deliberately synthetic, even where a test document uses a manufacturer domain. This is a walkthrough of software state transitions, not a parts recommendation.

Follow the twelve workspaces in order: approve requirements; review research; compare/select an architecture; review functional and power plans; investigate candidates; explicitly choose/allocate parts; run verification and completeness; review traceability; generate and inspect diagrams and the final package. A human decision is needed at each relevant approval step. Rejected identities may remain in JSON history with explicit context. FAIL and NOT VERIFIED results must remain visible. Do not copy test harness risk acceptances into real designs.

![Dashboard](../Screenshots/dashboard.png)
Figure 15. Disposable BLE demonstration dashboard; no personal or production project data is used.

## Projects, exports, backup and restore

Create a project in Requirements, select existing projects in the top project selector, and inspect Project Settings for available actions. Live project changes are persisted through the backend; demo mode is synthetic and cannot persist real engineering work. Workspaces may require explicit Save, Review or Approve actions: do not assume a displayed draft is approved.

Desktop data location uses the stable bundle identifier com.pcbarchitect.ai: macOS ~/Library/Application Support/com.pcbarchitect.ai, Windows the per-user AppData/Roaming application directory, Linux the per-user XDG data directory (normally ~/.local/share/com.pcbarchitect.ai). The actual OS-resolved directory is authoritative. projects.db is separate from the installation and survives application replacement. On existing-data launch the desktop creates a consistent backup under backups/ before migrations. Retain backups securely and manage disk space; no automatic retention deletion is enabled.

Close the app before manual backup/restore. Copy the entire data folder, not a live DB alone; use SQLite's supported backup tools for an online copy. To restore, retain the damaged/current folder elsewhere, restore a verified backup to the correct app-data directory with the app stopped, and relaunch. API credentials are in the OS store and are not part of a DB backup. Test restore to a disposable copy first. Development DB import is explicit/offline: back up both locations, stop all writers, validate database integrity and schema compatibility, and copy a known-good development DB into an empty desktop data location; never automatically overwrite an existing projects.db. Do not copy a live WAL database without its committed state.

Hosted instances use the operator's persistent volume, not browser localStorage. Ask the operator about encrypted backups and retention. Never share the same instance/login between independent tenants.

Export from the final engineering package/diagram workspace. Desktop uses a native Save dialog for final-package binary downloads; browser builds download through the browser. Choose a writable destination and inspect the PDF, CSV, JSON, SVG, PNG and ZIP contents. Historical packages are immutable and may predate current inputs. The saved package contains engineering records, not your provider secret.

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
Figure 16. Current application's unchanged acknowledgement text and creator attribution.

## Official references

- Tauri prerequisites: https://v2.tauri.app/start/prerequisites/
- Tauri distribution: https://v2.tauri.app/distribute/
- OpenAI quickstart: https://developers.openai.com/api/docs/quickstart
- OpenAI API key/security guidance: https://developers.openai.com/api/docs/guides/api-keys
- OpenAI pricing: https://developers.openai.com/api/docs/pricing

Platform packaging and license/notice status must be checked in the accompanying release report before public distribution.
'''
(docs/'PCB_Architect_AI_User_Guide.md').write_text(text)
(docs/'OpenAI_API_Key_Setup_Guide.md').write_text('''# PCB Architect AI
## How to Create and Configure an OpenAI API Key

Version 0.1.0 | Prepared 8 November 2026 | Creator: M. L. Ruberu

Official public documentation checked on 8 November 2026. Authenticated OpenAI Platform pages were not available for screenshot capture. The account steps below are written instructions, not fabricated screenshots; labels/permissions can vary by account. Application screenshots are new current-frontend captures with no real key.

## Contents

1. What an API key does
2. Sign in and choose the correct project
3. Billing and cost awareness
4. Create a secret key
5. Configure PCB Architect AI
6. Usage monitoring and budgets
7. Troubleshooting
8. Security checklist and sources

## What an API key does

An API key authorizes software to make requests to your OpenAI project. Treat it like a password. PCB Architect AI sends requests to the configured provider on your behalf. API usage may incur charges. A ChatGPT subscription and OpenAI API billing are separate products; do not assume Plus or Pro supplies API credits. Check your actual API account and current terms.

## Sign in and choose the correct project

1. Open https://platform.openai.com/ in your browser and sign in or create an account.
2. Complete the required account/organization setup.
3. Select the organization and project intended for PCB Architect AI. Use a dedicated project to separate usage and access from unrelated work.
4. If you do not see billing or key controls, check your role or ask the organization's administrator. Do not use someone else's key.

The official quickstart links to the dashboard's API-key controls. Direct key management: https://platform.openai.com/api-keys . Access may redirect to a project-specific settings page. No authenticated OpenAI dashboard screenshot is included because no authorized account session was available.

## Billing and cost awareness

Open the Platform settings and locate your organization's billing overview: https://platform.openai.com/settings/organization/billing/overview . Add/configure payment or prepaid credit only after reviewing current terms and costs. Available billing options depend on the account. Verify available credit/usage limits before testing the provider. Do not assume an API key alone provides quota, or that requests are free.

Read official pricing instead of relying on fixed prices in a PDF: https://developers.openai.com/api/docs/pricing . Billing depends on the selected model and token categories, including input/output and any supported caching or additional services. This guide deliberately does not invent model prices.

## Create a secret key

1. In the correct project, open API keys and choose the current create-secret-key action.
2. Give the key a clear name, such as PCB Architect AI on my laptop.
3. Select appropriate restricted permissions where available. The application's existing adapter needs access to the configured Chat Completions endpoint; do not grant unrelated organization administration privileges.
4. Create the key and securely copy the displayed secret. Store it in a trusted password manager or paste directly into the application's masked field. Follow the dashboard's instructions; do not expect to retrieve a secret later.
5. Never paste it into source code, GitHub, chat, a document, an email or a screenshot.

Keys, service accounts and project roles are described in official documentation: https://developers.openai.com/api/docs/guides/api-keys . Project-specific key availability and permission options depend on your role.

## Configure PCB Architect AI

![AI Provider Settings](../Screenshots/ai-settings.png)
Figure 1. Current settings workspace; no real API key is displayed.

1. Open PCB Architect AI and choose Settings → AI Provider Settings (or Configure AI provider in the desktop welcome).
2. Select OpenAI. The application does not silently switch providers.
3. Set the OpenAI API base URL to https://api.openai.com/v1 unless current official documentation requires another supported endpoint.
4. Enter the exact model ID available to your account. This application currently uses non-streaming Chat Completions with structured-output modes and a small max_tokens connection probe. Choose a compatible model/endpoint; do not assume every model supports the existing adapter. A model needing different request fields is not fixed by renaming it.
5. Paste your secret in the password-masked API-key field. Do not take a screenshot of the key.
6. Save settings. The field is cleared after submission and the API never returns the secret. Re-enter the key when replacing settings.
7. Explicitly choose Test connection. It sends a small completion to the saved model and **may incur charges**; product requirements are not sent by the connectivity probe. Installation and onboarding do not automatically run this request.
8. After success, create or open a project and start the requirements workflow. A connection success proves connectivity for that session, not engineering accuracy.

Desktop settings/credentials are stored in the OS credential store. Unlock your login keychain/Secret Service if saving fails; there is no plaintext fallback. The web/standalone UI stores credentials in backend memory for the running session, unless an operator uses managed startup secrets. Keys are never stored in browser localStorage. Use Remove saved provider to clear stored credentials; changing provider/host requires explicit replacement. Never enter a key into an untrusted hosted instance.

## Usage monitoring and budgets

Review https://platform.openai.com/usage and the organization's/project's current limits and billing controls. Enable available alerts and set a budget appropriate to your own use. Do not assume a notification threshold is a guaranteed hard spending cutoff; read the current dashboard description. Watch actual usage and revoke a key if unexpected requests appear.

Choose a compatible model that fits the task and your budget. Avoid repeatedly regenerating identical inputs without reviewing the prior result. The application reports provider token telemetry when available but does not calculate or guarantee billing amounts. Official rate limits and usage tiers can differ by organization/project/model: https://developers.openai.com/api/docs/guides/rate-limits .

## Troubleshooting

| Problem | Action |
| --- | --- |
| Invalid API key / 401 | Check the current project, key, endpoint and permissions. Replace a revoked/incorrect key; do not expose it in a support ticket. |
| Insufficient quota / billing-related 429 | Check credits, billing setup and organization usage limits. Waiting/retrying does not add credit. |
| Rate limit / 429 | Reduce request frequency and use appropriate backoff; check model/project limits. Distinguish rate limiting from quota errors. |
| Unsupported model or request field | Verify the exact model ID and Chat Completions/structured-output/probe compatibility. The adapter does not support every API/model. |
| Network error | Check connectivity, DNS, proxy/firewall policy and the API base URL. Never disable TLS verification. |
| Timeout / provider unavailable | Retry only after reviewing the status and possible billing impact; avoid repeated concurrent generation. |
| Credential store locked | Unlock the OS credential store and retry Save. Use manual engineering while AI is unavailable. |
| Settings lost after server restart | Standalone/hosted UI credentials are session-only; re-enter them or ask the operator about a managed startup secret. Desktop uses OS storage. |

Official error reference: https://developers.openai.com/api/docs/guides/error-codes . Application messages intentionally omit provider response bodies that could expose secrets; use error category, time and model when asking for help.

## Security checklist

Never publish keys on GitHub, include them in screenshots, bundle them into a web app or share them between users. Use separate appropriately restricted project keys, remove unused keys and monitor usage. If a key is compromised, revoke/rotate it immediately in the OpenAI dashboard, replace it in the app, and review usage/billing. Removing it from the latest Git commit is insufficient if it remains in history. Keep keys out of logs, exported reports, screenshots and public QA evidence. Do not supply a shared organization key to a public multi-user instance without a reviewed account/authorization architecture.

## Official sources

- Platform sign-in: https://platform.openai.com/
- API key management: https://platform.openai.com/api-keys
- Quickstart: https://developers.openai.com/api/docs/quickstart
- Keys/service accounts: https://developers.openai.com/api/docs/guides/api-keys
- Pricing: https://developers.openai.com/api/docs/pricing
- Rate limits: https://developers.openai.com/api/docs/guides/rate-limits
- Error codes: https://developers.openai.com/api/docs/guides/error-codes

No real key or authenticated account screenshot appears in this guide. No paid provider test was performed during release preparation.
''')
print('Wrote both guide sources')
