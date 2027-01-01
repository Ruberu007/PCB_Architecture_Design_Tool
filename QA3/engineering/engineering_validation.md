# QA3 Engineering Correctness Audit

Scope: representative calculations, classifications and engineering-state rules, checked against independent hand calculation or against the rule stated in the QA3 brief. All values are **synthetic engineer-entered software-test inputs**, not manufacturer data. No physical PCB was verified.

## 1. Power arithmetic (M6) — `engineering/power_calculation_main.json`

Inputs (QA3 main project): USB-C source 5.0 V; 3V3 rail limit 0.3 A; LDO stage; BLE SoC load 3.3 V with typical/maximum/peak 10/20/30 mA; scenario duty 100 %; battery Li-ion 1S, capacity **UNKNOWN**.

| Quantity | Hand calculation | Application | Result |
|---|---|---|---|
| Rail power typ/max/peak | 3.3 V × 10/20/30 mA = 0.033 / 0.066 / 0.099 W | 0.033 / 0.066 / 0.0990 W | PASS |
| Rail current margin | (0.300 − 0.020) A = 0.280 A; 0.280/0.300 = 93.33 % | 0.28 A, 93.333 % `PASS_WITH_ASSUMPTIONS` | PASS |
| Rail power margin | 3.3 V × 0.3 A = 0.99 W; 0.99 − 0.066 = 0.924 W | 0.924 W, 93.33 % | PASS |
| LDO loss | Formula `(Vin−Vout)·Iout + Vin·Iq` is physically correct; would be (5−3.3)·0.01 + 5·1e-6 = 0.017005 W | `null` / NOT_VERIFIED — converter input range and dropout not declared | PASS (UNKNOWN is not PASS) |
| Source power | requires LDO input power | `null`, NOT_VERIFIED | PASS (no invented value) |
| Battery runtime | capacity unknown → cannot compute | runtime/energy `null`, NOT_VERIFIED | PASS |
| Feasibility | inputs incomplete | `INSUFFICIENT_EVIDENCE` | PASS |

Note: the engineer-entered 66 % constant efficiency is not used for an LDO (the engine applies the dropout model). This is conservative and correct for a linear regulator.

## 2. State-integrity rules required by the QA3 brief

| Rule | Evidence | Result |
|---|---|---|
| UNKNOWN is not PASS | M9 results: no PASS derived from UNKNOWN (QA3-M9-01); power `null` stays NOT_VERIFIED | PASS |
| MISSING_EVIDENCE is not VERIFIED | Requirements stay `UNVERIFIED` after approval (live QA3-M1/AI checks); coverage of unmapped mandatory requirement not VERIFIED (QA3-DEF005-05) | PASS |
| AI_RECOMMENDED is not ENGINEER_SELECTED | No candidate becomes ENGINEER_SELECTED in M7 (QA3-M7-02); AI drafts never approved (QA3-DEF012-11) | PASS |
| ENGINEER_APPROVED is not ELECTRICALLY_VERIFIED | Approved SWD interface still raises UNVERIFIED_INTERFACE_PARAMETER "NOT VERIFIED" (QA3-DEF011-01/06) | PASS |
| MANDATORY_CAPABILITY_GAP is not FULL_COVERAGE | Per-requirement gap + acknowledgement (QA3-DEF005-01..04); UI "Missing capability mappings: REQ-007" | PASS (eligibility label identical for full/gap candidates; distinction via flag) |
| CHARGING_CONTROL is not BATTERY_PROTECTION | Charger-only Li-ion case derives a separate protection investigation (QA3-DEF009-14) | PASS — but false positive for primary lithium (QA3-DEF-009) |
| HISTORICAL_COMPONENT is not CURRENT_SELECTED_COMPONENT | PDF/CSV filtered (QA3-DEF003-01..03); architecture.json identity nodes lack explicit status (QA3-DEF-007) | PARTIAL |
| UNALLOCATED_FUNCTION visible, not proof of absence | UI metric 3 + note; backend NOT_VERIFIED; confirmed missing only with engineer evidence (QA3-DEF004-01..03) | PARTIAL (backend/API/export lack the count; QA3-DEF-008) |

## 3. Component identity and interface compatibility

* A fabricated MPN absent from its fetched document is `IDENTITY_UNCONFIRMED` and cannot be selected ("Component must have a confirmed exact manufacturer identity").
* Interface parameters citing non-existent evidence are rejected; evidence-less numeric values are flagged.
* Supply-voltage parameter extracted only with an exact excerpt + locator (grounding validated by the backend).

## 4. Traceability (M11) and diagrams (M12)

* Traceability matrix rows = 8 = approved requirements; forward path from REQ-001 resolves; package `requirements_traceability.csv` has 8 rows.
* Selected components in package == COMPONENT_SELECTION nodes with `SELECTED` in the traceability graph (QA3-PKG-01).
* Diagrams: SYSTEM_OVERVIEW 15 nodes/18 edges, FUNCTIONAL 10/8, COMPONENT 13/7, POWER 4/3, INTERFACE 10/7 rendered in Chromium.

## 5. Unrelated research cascade (new defect QA3-DEF-001)

Controlled test on a copy of the completed main DB (real binary, port 3033):

| Stage | Before | After importing one unrelated real datasheet (MCP73831) |
|---|---|---|
| M4/M5 selection_current | true | true (DEF-002 fix holds) |
| M9 run | COMPLETED | **STALE** |
| M10 runs | STALE, COMPLETED | **STALE, STALE** |
| M11 baseline | APPROVED_WITH_EXCEPTIONS | **STALE** |
| M12 diagrams / final baseline | APPROVED / APPROVED_WITH_EXCEPTIONS | **STALE / STALE** |

The new source had no approved evidence and was linked to no capability. Over-invalidation is conservative (no false "current" state) but forces re-approval of four stages.

## 6. Manufacturer evidence

Real public documents retrieved by the live binary (no AI configured, so extraction stays PARTIAL/REVIEW_REQUIRED): TI "TPS6274x 360nA IQ Step Down Converter…" and Microchip "MCP73831/MCP73832 Data Sheet". No specification from these documents was used in any calculation; all M3/M7 evidence used in QA3 flows is labelled SYNTHETIC QA3.
