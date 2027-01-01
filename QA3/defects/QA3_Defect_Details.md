# QA3 Defect Details

Generated from `QA3/scripts/build_defects.py` (same data as the CSV registers). No defect was fixed by QA3.

## Part A — Original QA2 defects

### DEF-001 — VERIFIED_FIXED

* **Original severity:** HIGH
* **Original failure:** Re-confirming the same architecture orphaned blocks, dependencies, interfaces, allocations and the power plan.
* **Codex claim:** Same architecture+revision reconfirmation carries the editable graph with stable IDs; power plan rebound after functional reapproval; frozen baselines stale; other architectures/revisions do not inherit.
* **QA3 setup:** Harness DEF-001: 6 blocks, 8 allocations, 2 dependencies, 2 interfaces, 9 power records; staleness via capability-linked evidence edit; reconfirm; reapprove; different revision (PATCH rev 1->2) and different architecture; FK check; reopen DB; double reconfirmation.
* **Actual (QA3):** All four record classes carried with identical IDs; carried records PENDING_REVIEW (rev+1); GET by ID 200; history archived; FBASE-001 STALE_REVIEW_REQUIRED; power plan PWR-001 rebound to FBASE-002 with the same 9 records and re-approvable; different revision/architecture -> 0 blocks; 0 FK violations; persisted after reopen; double reconfirmation still rebinds power. Functional issue ACCEPTED_RISK decision is NOT carried (issue returns to OPEN; row stays under old selection).
* **Evidence:** QA3-DEF001-01..17
* **Residuals:** Residual: QA3-DEF-006 (LOW).

### DEF-002 — VERIFIED_FIXED

* **Original severity:** MEDIUM
* **Original failure:** Importing/approving any M3 source made the M4 selection stale.
* **Codex claim:** Comparison fingerprint scoped to evidence reachable from candidate capabilities/risks/ratings/linked references.
* **QA3 setup:** Harness DEF-002 (unrelated synthetic source through the real import pipeline; approve it; reject linked evidence; add risk) + live binary with two real datasheets (TI TPS6274x, Microchip MCP73831).
* **Actual (QA3):** Unrelated import and approval leave fingerprint and selection_current unchanged; deterministic; rejecting linked evidence and adding a risk invalidate as expected. Live: selection stays current. BUT the same unrelated import invalidates the approved M9 run, M10, M11, all M12 diagrams and the final architecture baseline.
* **Evidence:** QA3-DEF002-01..05, QA3-STALE-01
* **Residuals:** Original M4 scope fixed; downstream cascade recorded as new QA3-DEF-001 (MEDIUM).

### DEF-003 — VERIFIED_FIXED

* **Original severity:** HIGH
* **Original failure:** Rejected, identity-unconfirmed MPN listed under SELECTED COMPONENT SUMMARY in the final PDF.
* **Codex claim:** PDF selected summary and selected/allocation CSVs include only active selections; architecture.json keeps full history.
* **QA3 setup:** Main workflow: 2 SELECTED parts, fabricated MPN (IDENTITY_UNCONFIRMED, candidate REJECTED, selection refused), never-selected part with a REJECTED selection, stale lifecycle; generated PDF/ZIP; inspected extracted PDF text, CSVs and architecture.json.
* **Actual (QA3):** PDF summary lists only QA3-BLESOC-R1 and QA3-CHG-R1 (+ their allocations); selected_components.csv has only SEL-002/SEL-003; allocation CSV only active selections; selecting the unconfirmed MPN is refused (400). architecture.json still contains COMP-003 (fabricated) as COMPONENT_IDENTITY lifecycle STALE and COMP-004 as CURRENT/IDENTITY_CONFIRMED with no explicit not-selected/rejected marker.
* **Evidence:** QA3-DEF003-01..05, QA3-M8-01, QA3-PKG-01
* **Residuals:** Residual JSON ambiguity: QA3-DEF-007 (LOW).

### DEF-004 — PARTIALLY_FIXED

* **Original severity:** HIGH
* **Original failure:** Functions with no selected component reported as NOT_VERIFIED; missing=0 while M8 reported not_implemented.
* **Codex claim:** Dashboard separately counts unallocated required blocks; no automatic missing-hardware label.
* **QA3 setup:** Main workflow leaves sensor/debug/battery blocks unallocated; antenna integrated into SoC; completeness analysis; engineer-recorded evidence-cited NOT_IMPLEMENTED dependency; browser dashboard.
* **Actual (QA3):** UI shows "Unallocated Required Blocks 3" plus note that zero missing does not establish completeness. Backend unchanged: findings NOT_VERIFIED/UNVERIFIED_DEPENDENCY, metrics missing=0, no unallocated metric in API/exports; M8 still says NOT_IMPLEMENTED for the same blocks. Integrated antenna not marked missing. Confirmed-missing IS reachable when the engineer records an applicable NOT_IMPLEMENTED dependency with evidence (confirmed_missing=1, MISSING_DEBUG_ACCESS).
* **Evidence:** QA3-DEF004-01..03, UI3-final-DEF004
* **Residuals:** Original acceptance (missing hardware surfaced by the engine) not met; clarity only in UI -> QA3-DEF-008.

### DEF-005 — VERIFIED_FIXED

* **Original severity:** MEDIUM
* **Original failure:** Candidate without a mandatory capability selectable with a generic acknowledgement.
* **Codex claim:** Missing mandatory mappings listed explicitly; each needs its own acknowledgement.
* **QA3 setup:** 3 candidates (full, 1 gap, 3 gaps); select with generic ack, partial ack, full per-requirement ack; coverage endpoint; browser comparison page.
* **Actual (QA3):** Gaps reported per requirement ("MISSING MANDATORY CAPABILITY"); generic and partial acknowledgement -> 400 naming the requirement; full per-ID ack -> 200 with rationale persisted; gap not shown as VERIFIED; UI shows "Missing capability mappings: REQ-007". Eligibility label remains INSUFFICIENT_EVIDENCE for all (distinguishable via per-requirement flag).
* **Evidence:** QA3-DEF005-01..05, UI3-final-DEF005
* **Residuals:** None

### DEF-006 — VERIFIED_FIXED

* **Original severity:** MEDIUM
* **Original failure:** Import returned 400 but persisted component/candidate records.
* **Codex claim:** Capacity reservation + active-research preflight before writes; launch mutex.
* **QA3 setup:** Normal import; import while a held fetch keeps research active; 3 concurrent imports; failed fetch; retry.
* **Actual (QA3):** Busy import 400 with zero new component/candidate/plan rows; 3 concurrent imports all 400 with 0 records; failure recorded; retry imports cleanly with no duplicate MPNs.
* **Evidence:** QA3-DEF006-01..05
* **Residuals:** Backend-interruption case not reproduced (no safe kill point).

### DEF-007 — VERIFIED_FIXED

* **Original severity:** MEDIUM
* **Original failure:** "Open current revision" opened a STALE/INVALID earlier diagram.
* **Codex claim:** Selector filters matching fingerprint and non-stale lifecycle, sorted by creation time/revision independent of array order.
* **QA3 setup:** Real Chromium + real backend: stale approved overview + newer current; workspace response reversed/stale-first/stale-last via interception; multiple current; 4 back-to-back generations; type with only stale diagrams.
* **Actual (QA3):** Always opened the newest current diagram (network-captured diagram ID); no button when no current diagram. Note: validation INVALID state is not part of the selector (lifecycle only).
* **Evidence:** QA3-DEF007-01..06
* **Residuals:** None

### DEF-008 — VERIFIED_FIXED

* **Original severity:** MEDIUM
* **Original failure:** Reference Architectures overflowed to 660 px at 390 px with real sources.
* **Codex claim:** Shrink constraints, wrapping tabs/source buttons, bounded filters.
* **QA3 setup:** Two real manufacturer datasheets + synthetic reference; 390/768/1280/1440/1920 viewports; tab reachability at 390.
* **Actual (QA3):** No document overflow or clipped controls at any viewport; all 5 research tabs visible and within viewport; tabs clickable without overflow.
* **Evidence:** RESP3-*-reference-architectures, UI3-*-DEF008-CONTROLS
* **Residuals:** None

### DEF-009 — PARTIALLY_FIXED

* **Original severity:** MEDIUM
* **Original failure:** No battery-protection function derived for a single-cell Li-ion design.
* **Codex claim:** Conditional protection investigation from rechargeable/lithium requirement text or approved Li battery records; no external IC assumed.
* **QA3 setup:** 8 end-to-end M2–M10 cases: no battery, primary lithium coin cell, protected pack, unknown protection, charger-only, LiFePO4 record, NiMH, Li-Po wording.
* **Actual (QA3):** Li-ion/Li-Po/LiFePO4/protected-pack cases derive FUNC:BATTERY_PROTECTION as NOT_VERIFIED (never CONFIRMED_MISSING). FALSE POSITIVE: "non-rechargeable primary lithium coin cell" (PRIMARY_LITHIUM) also derives it (keyword match on "lithium"/"rechargeable"). The investigation text does not enumerate overcharge/overdischarge/overcurrent/short-circuit.
* **Evidence:** QA3-DEF009-01, -10..-17
* **Residuals:** QA3-DEF-009 (LOW).

### DEF-010 — PARTIALLY_FIXED

* **Original severity:** LOW
* **Original failure:** Power baseline approvable with an OPEN critical issue via generic acknowledgement.
* **Codex claim:** Each critical issue needs a specific decision; invalid topology unwaivable; recalculation required.
* **QA3 setup:** No-critical approval; scenario removed; generic ack; empty rationale; per-issue acceptance; approve before/after recalculation; stage rejection; INVALID_MISSING_TOPOLOGY waiver attempt; stale acceptance (same issue ID, new cause).
* **Actual (QA3):** Generic ack refused; empty rationale refused; approval needs recalculation; decisions frozen in baseline; invalid topology refused even when "accepted". FAIL: an ACCEPTED_RISK recorded for DUTY_CYCLE when no scenario existed silently re-attached when a 40%-duty scenario produced the same deterministic issue ID; PBASE-003 approved without a new decision.
* **Evidence:** QA3-DEF010-01..10
* **Residuals:** QA3-DEF-002 (MEDIUM).

### DEF-011 — VERIFIED_FIXED

* **Original severity:** LOW
* **Original failure:** Evidence-less interface value (SWD 4 MHz) accepted without any flag.
* **Codex claim:** UNVERIFIED_INTERFACE_PARAMETER issue for valued parameters without evidence, even after approval.
* **QA3 setup:** SWD 4 MHz no evidence; evidence-cited parameter; null parameter; non-existent evidence; empty name; AI decomposition path.
* **Actual (QA3):** SWD flagged HIGH "NOT VERIFIED" after approval; evidence-cited not flagged; null accepted; invalid evidence/empty name rejected. AI-generated value path not independently executed (mock does not implement that schema).
* **Evidence:** QA3-DEF011-01..07
* **Residuals:** AI path BLOCKED in QA3 (covered only by repository test).

### DEF-012 — PARTIALLY_FIXED

* **Original severity:** LOW
* **Original failure:** AI_INFERRED 500 mAh saved as a draft without unsupported flag.
* **Codex claim:** AI-inferred numeric targets/ranges/dimensions/bounds rejected atomically.
* **QA3 setup:** Mocked extractions: capacity, voltage, dimensions, range, bound; USER_STATED number with non-supporting excerpt; AI_INFERRED number encoded as TEXT; user-stated 500 mAh; engineer-entered 500 mAh.
* **Actual (QA3):** All five AI_INFERRED numeric forms rejected atomically (502, nothing saved). Legitimate user-stated and engineer-entered values accepted. BYPASS 1: origin USER_STATED + target 500 mAh + excerpt "rechargeable BLE sensor" saved as pending draft. BYPASS 2: AI_INFERRED TEXT target "500 mAh" with unit mAh saved.
* **Evidence:** QA3-DEF012-01..11
* **Residuals:** QA3-DEF-003 (MEDIUM), QA3-DEF-004 (LOW).

### DEF-013 — PARTIALLY_FIXED

* **Original severity:** LOW
* **Original failure:** Re-analysing the same text appended a duplicate set of drafts and questions.
* **Codex claim:** Untouched pending drafts/open issues reused for same input/provider/model; fingerprint table (0014).
* **QA3 setup:** Repeated, concurrent, changed input/model; approve one draft; answer one question; reject/delete/edit; live binary; legacy DB upgrade.
* **Actual (QA3):** Untouched repeats reused (4 drafts/3 issues constant), concurrent requests 429 ANALYSIS_IN_PROGRESS, fingerprints persisted, legacy analyses reused after upgrade. FAIL: approving one draft then re-running duplicates all drafts (4->8); answering one question duplicates all questions (3->6). Provider is still called on the reuse path.
* **Evidence:** QA3-DEF013-01..09, -20, QA3-MIG-02
* **Residuals:** QA3-DEF-005 (LOW), QA3-DEF-012 (LOW).

### DEF-014 — VERIFIED_FIXED

* **Original severity:** LOW
* **Original failure:** In-memory diagram fixture returned DATABASE_ERROR after idle.
* **Codex claim:** Single pool connection with no idle timeout/max lifetime, min 1.
* **QA3 setup:** Opt-in serve_diagram_fixture: immediate, 5 rapid repeats, after 11 min, after further 21 min (>32 min), diagram generation each probe; fresh fixture + 11.5 min idle + full React/Rust generate/review/finalize/package test.
* **Actual (QA3):** All probes 200, no DATABASE_ERROR, generation succeeded; integration test 1/1 PASS after idle.
* **Evidence:** QA3-DEF014-01..02
* **Residuals:** None

## Part B — New defects discovered by QA3

### QA3-DEF-001 — Unrelated manufacturer research invalidates approved M9–M12 baselines

| Field | Value |
|---|---|
| Severity | MEDIUM |
| Affected milestone | M3 -> M9/M10/M11/M12 |
| Affected route/API | POST /api/projects/{p}/sources/import; /verification, /traceability, /system-diagram, /final-engineering-package |
| Preconditions | Project with approved M9 verification, M10 completeness, M11 traceability, five approved diagrams and a final architecture baseline. |
| Reproduction steps | 1) Copy completed DB; 2) POST sources/import with one unrelated real datasheet (MCP73831) linked to REQ-005 only; 3) wait; 4) GET verification/completeness/traceability/diagrams workspaces. |
| Expected | Baselines that do not depend on the new, unreviewed, unlinked source remain current (consistent with the DEF-002 fix at M4). |
| Actual | M4/M5 selection_current stays true, but VRUN-001 -> STALE, HCRUN-* -> STALE, TRACEBASE-001 -> STALE, all 5 diagrams STALE and final baseline STALE. |
| Screenshot | screenshots/*_main_system-diagram_*, *_main_final-engineering-package_* |
| Logs / evidence | QA3/logs/sanitized_test_logs/browser_main_server.log; engineering_validation.md |
| Engineering impact | Routine research forces re-verification and re-approval of four stages and package regeneration; encourages review fatigue. |
| Suggested correction | Scope M9+ fingerprints to sources/evidence actually referenced by verification inputs, as done for the comparison fingerprint; surface the invalidating input. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-002 — Power critical-issue acceptance re-attaches to a recurring issue ID after its cause changes

| Field | Value |
|---|---|
| Severity | MEDIUM |
| Affected milestone | M6 |
| Affected route/API | POST power-architecture/issues/{id}/review; POST power-architecture/approve |
| Preconditions | Power plan with an ACCEPTED_RISK on DUTY_CYCLE (raised because no scenario existed). |
| Reproduction steps | 1) Reject scenario -> DUTY_CYCLE CRITICAL; 2) ACCEPTED_RISK with rationale; 3) recalc/approve; 4) add new scenario with 40% duty; 5) validate; 6) approve without a new decision. |
| Expected | Changed cause requires a fresh decision (acceptance tied to the input fingerprint/issue revision). |
| Actual | Issue appears already ACCEPTED_RISK with the old rationale; approval 200 (PBASE-003). |
| Screenshot |  |
| Logs / evidence | QA3/backend/api_test_results.json (scenario DEF-010) |
| Engineering impact | A risk accepted for one condition silently covers a different critical condition — defeats DEF-010 per-issue gating. |
| Suggested correction | Key reviews by issue ID + input fingerprint (or invalidate reviews when the calculation fingerprint changes) and show prior decisions as history. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-003 — AI extraction can introduce an unsupported number by labelling it USER_STATED

| Field | Value |
|---|---|
| Severity | MEDIUM |
| Affected milestone | M2 |
| Affected route/API | POST requirements/analyze |
| Preconditions | Configured provider (mocked). |
| Reproduction steps | Mock returns origin USER_STATED, NUMBER 500 mAh, source_text "rechargeable BLE sensor" (present in input, contains no number). |
| Expected | Rejected: numeric targets must be supported by the cited excerpt. |
| Actual | 200; REQ saved as USER_STATED 500 mAh PENDING_REVIEW. |
| Screenshot |  |
| Logs / evidence | QA3-DEF012-07 |
| Engineering impact | Invented values can appear as user-stated, the provenance most trusted by reviewers. |
| Suggested correction | For numeric targets/bounds require the number (and unit) to occur in source_text. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-004 — AI_INFERRED numeric value accepted when encoded as a TEXT target

| Field | Value |
|---|---|
| Severity | LOW |
| Affected milestone | M2 |
| Affected route/API | POST requirements/analyze |
| Preconditions | Configured provider (mocked). |
| Reproduction steps | Mock returns AI_INFERRED TEXT target "500 mAh" with unit "mAh". |
| Expected | Rejected or flagged unsupported numeric. |
| Actual | 200; draft saved. |
| Screenshot |  |
| Logs / evidence | QA3-DEF012-08 |
| Engineering impact | Numeric guard bypassed via type choice. |
| Suggested correction | Reject AI_INFERRED drafts with a unit or digits-with-unit in TEXT/LIST targets. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-005 — Re-analysis after any review re-creates every untouched draft and question

| Field | Value |
|---|---|
| Severity | LOW |
| Affected milestone | M2 |
| Affected route/API | POST requirements/analyze; requirement-issues/{id} |
| Preconditions | One analysis with 4 drafts / 3 questions. |
| Reproduction steps | Approve 1 draft (or answer 1 question); analyse the identical text again. |
| Expected | Reviewed records keep history; untouched drafts/questions are not duplicated. |
| Actual | Drafts 4->8 (approve case); questions 3->6 (answer case). |
| Screenshot |  |
| Logs / evidence | QA3-DEF013-06, QA3-DEF013-08 |
| Engineering impact | Original QA2 duplication persists in the normal review workflow. |
| Suggested correction | Reuse/supersede at record level rather than requiring the whole analysis to be untouched. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-006 — Functional issue decisions dropped on same-architecture reconfirmation

| Field | Value |
|---|---|
| Severity | LOW |
| Affected milestone | M5 |
| Affected route/API | POST system-architectures/{id}/select; functional-issues/{id}/review |
| Preconditions | ACCEPTED_RISK recorded on a functional issue. |
| Reproduction steps | Make selection stale; reconfirm same architecture/revision; open functional workspace. |
| Expected | Decision carried forward (pending re-review) or shown as history. |
| Actual | Issue OPEN with empty rationale; review row remains only under the old selection. |
| Screenshot |  |
| Logs / evidence | QA3-DEF001-07 |
| Engineering impact | Engineer rationale silently lost from the workflow. |
| Suggested correction | Include functional_issue_reviews in the carry-forward set. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-007 — architecture.json does not mark rejected / never-selected component identities

| Field | Value |
|---|---|
| Severity | LOW |
| Affected milestone | M12 |
| Affected route/API | GET engineering-package/{id}/download?format=zip (data/architecture.json) |
| Preconditions | Package with a rejected fabricated MPN and a never-selected part. |
| Reproduction steps | Inspect COMPONENT_IDENTITY nodes. |
| Expected | Explicit status (REJECTED / NOT_SELECTED) or a top-level authoritative selected-component list. |
| Actual | COMP-003 lifecycle STALE only; COMP-004 CURRENT/IDENTITY_CONFIRMED; rejected selection absent. |
| Screenshot |  |
| Logs / evidence | QA3-DEF003-04; engineering/exports/PCB_Architect_AI_Project__data__architecture.json |
| Engineering impact | JSON consumers can mistake candidate identities for current hardware. |
| Suggested correction | Add selection status to identity nodes or a selected_component_baseline section. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-008 — Unallocated-required-block metric exists only in the React dashboard

| Field | Value |
|---|---|
| Severity | LOW |
| Affected milestone | M8/M10 |
| Affected route/API | GET completeness/workspace; package exports |
| Preconditions | Required blocks without M8 allocation. |
| Reproduction steps | Compare M8 completeness, M10 metrics and exports. |
| Expected | Consistent backend metric/exported count; M8 and M10 agree. |
| Actual | M8: NOT_IMPLEMENTED; M10: NOT_VERIFIED, missing=0, no unallocated metric; only UI computes 3. |
| Screenshot | screenshots/*completeness_dashboard_metrics* |
| Logs / evidence | QA3-DEF004-01 |
| Engineering impact | Final package / API consumers do not see the gap count. |
| Suggested correction | Compute the count in the engine; include in metrics and exports. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-009 — Battery-protection investigation: false positive for primary lithium; protection modes not enumerated

| Field | Value |
|---|---|
| Severity | LOW |
| Affected milestone | M10 |
| Affected route/API | POST completeness/analyze |
| Preconditions | Requirement "non-rechargeable primary lithium coin cell", battery chemistry PRIMARY_LITHIUM. |
| Reproduction steps | Run M2–M10; inspect FUNC:BATTERY_PROTECTION. |
| Expected | No rechargeable-protection investigation; for Li-ion, OV/UV/OC/SC investigated individually. |
| Actual | Investigation derived (keyword match); description generic. |
| Screenshot |  |
| Logs / evidence | QA3-DEF009-11 |
| Engineering impact | Noise for primary cells; specific protections may be overlooked. |
| Suggested correction | Base derivation on chemistry/rechargeability, handle negation; enumerate the four protections. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-010 — Component Recommendations overflows at 1280 px

| Field | Value |
|---|---|
| Severity | COSMETIC |
| Affected milestone | M7 |
| Affected route/API | /components |
| Preconditions | Two candidates for one block. |
| Reproduction steps | Open at 1280x800. |
| Expected | No document overflow. |
| Actual | Document width 1320 px; "Evaluate COMP-003" button outside the candidate card. |
| Screenshot | screenshots/*responsive_components_1280x800.png |
| Logs / evidence | QA3-RESP-COMP-1280 |
| Engineering impact | Clipped action button. |
| Suggested correction | Wrap candidate action row. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-011 — Raw epoch timestamp strings shown in UI; mixed timestamp formats

| Field | Value |
|---|---|
| Severity | COSMETIC |
| Affected milestone | M7/M8 |
| Affected route/API | /components and others |
| Preconditions | Any component research session. |
| Reproduction steps | Open Component Recommendations. |
| Expected | Human-readable consistent timestamps. |
| Actual | e.g. "1794132842 s since Unix epoch UTC" next to ISO timestamps elsewhere. |
| Screenshot | screenshots/*components* |
| Logs / evidence |  |
| Engineering impact | Readability; sorting relies on string parsing. |
| Suggested correction | Serialize all timestamps as RFC 3339. |
| Status | OPEN — not fixed (testing-only) |

### QA3-DEF-012 — Repeated identical analysis still calls the provider; log says "saved" on reuse

| Field | Value |
|---|---|
| Severity | LOW |
| Affected milestone | M2 |
| Affected route/API | POST requirements/analyze |
| Preconditions | Untouched prior analysis. |
| Reproduction steps | Analyse identical text again. |
| Expected | No billable provider call when reusing, or the reuse is reported. |
| Actual | Provider called once per repeat; new response discarded silently; server log "saved as unapproved drafts". |
| Screenshot |  |
| Logs / evidence | QA3-DEF013-09; logs/live_server.log |
| Engineering impact | Unnecessary paid calls; misleading audit log. |
| Suggested correction | Check the fingerprint before calling the provider; log reuse. |
| Status | OPEN — not fixed (testing-only) |
