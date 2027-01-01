# QA3 remediation / QA4 handoff

Start with PCB_Architect_AI_QA3_Remediation_Report.md (or PDF), then the 17-row QA3_Defect_Resolution_Register.csv.

application.patch and modified-files.json describe 44 application/config/test files. Migration 0015 is additive; production data was not migrated in place. regression/ records final gate results; logs/attempts preserves superseded attempts. scripts/ and harness/ provide reproduction materials. engineering/ contains validation notes and generated exports; screenshots/ contains browser captures.

All 12 QA3 and five partial QA2 items are verified fixed for the reported acceptance criteria. One independent mock case remains blocked because its functional-decomposition adapter is absent; five Rust fixtures are ignored and twelve frontend fixtures skipped. No paid AI or physical hardware validation was performed. Independent QA4 remains required.

manifest.json hashes all packaged files except itself. QA4_Handoff_Archive_Check.json is an external post-packaging receipt and is excluded from the archive and manifest. Production databases, credentials, build outputs and dependencies are excluded. Changes remain uncommitted on fix/qa3-final-remediation.
