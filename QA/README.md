# PCB Architect AI QA handoff

Assessment-only execution against commit 96939d76898cf981240de410ef44ec74c065d97c on main. No application source fixes were made.

Start with reports/PCB_Architect_AI_QA_Report.pdf or its Markdown counterpart. Summary metrics are in reports/summary_metrics.json; original defects are in defects/defect_register.csv. Detailed assertions/limitations and expected-negative responses are preserved in test_cases and api. Do not interpret a route-loading PASS, mock regression result or valid partial export as an approved real-device architecture.

The isolated SQLite test database was /private/tmp/pcb-e2e-qa-20261025.db; production data/pcb-architect.db was not used. Backend 3150 and frontend 5173 were used; a temporary secondary backend 3151 retrieved a real manufacturer PDF with AI extraction-call budget zero. QA server processes are stopped at handoff. The isolated database is not bundled in the ZIP; sanitized snapshots/counts and source results are included.

OpenAI model availability/authentication succeeded. Three generation attempts returned exhausted-credit errors (four total authenticated requests including model lookup). Estimated cost is unknown. No successful generation was claimed. Do not rerun live generation until account credit is restored and a new request budget is consciously set. This run used concurrency one and zero automatic retries.

Scripts are QA tooling only, with machine-specific bundled runtime/browser paths. start_backend.py reads a credential without echo and passes it only into child environment memory. No credential is saved. The frontend and report commands are recorded in logs/automated checks. The browser was real Chromium downloaded to a private temporary directory; every indexed PNG came from that running application. Some diagnostic/initial images remain alongside the indexed final audit and are not counted twice.

manifest.json hashes every QA payload except itself. The root ZIP is intentionally outside QA to avoid recursive packaging. ZIP integrity and every entry checksum are checked by package_handoff.py. Physical hardware testing, positive real-component final architecture approval and live success/timeout/invalid-model scenarios remain explicitly blocked or not run.
