# QA2 Engineering Validation

All values below were checked independently of the application unless marked otherwise. No physical hardware exists; nothing here is a measured result.

## 1. Power arithmetic (synthetic test vector, disposable project)

Inputs (engineer-entered, synthetic): source 3.7 V; buck stage 85 % constant efficiency with 0.4 mA quiescent current at the input; one load at 1.8 V, 12 mA typical / 40 mA peak; battery 500 mAh, 80 % usable.

| Quantity | Independent oracle | Application | Result |
|---|---|---|---|
| Average power | 1.8×0.012/0.85 + 3.7×0.0004 = 0.026891765 W | 0.026891765 W | PASS |
| Peak power | 1.8×0.040/0.85 + 3.7×0.0004 = 0.086185882 W | 0.086185882 W | PASS |
| Battery runtime | 3.7×0.5×0.8 / avg = 55.035436 h | 55.035436 h | PASS |

Feasibility reported: CONDITIONALLY_FEASIBLE (24 h target vs 55.0 h estimate). The model charges quiescent current at the input voltage; this was confirmed rather than assumed.

## 2. Unknown values (real QA2 BLE project)

All source, rail, stage, load, profile and battery values were left unknown. The calculation returned `average_power_w = null`, `peak_power_w = null`, `runtime_h = null`, feasibility `INSUFFICIENT_EVIDENCE`, and 15 rule issues (1 CRITICAL). The approved baseline PBASE-001 froze those nulls and issues; no unknown became 0 or PASS. Approval with an open CRITICAL issue only needed a generic acknowledgement (QA2-DEF-010).

## 3. Voltage / current compatibility

* TPS62740 V_IN 2.2–5.5 V (SLVSB02B §8.3) covers a single-cell Li-ion operating range; this is an input-range observation only. Output voltage selection, load current and rail compatibility were **not** established — the QA2 project intentionally has no numeric rail or load values.
* MCP73831T-2ACI/OT regulates to 4.20 V (DS20001984H p.26), matching a standard 4.2 V Li-ion cell; charge current (set by PROG resistor) was intentionally not chosen.
* The application's deterministic compatibility checks returned `NOT_VERIFIED` / `INSUFFICIENT_EVIDENCE` for both parts — correct, given no numeric requirements.

## 4. Component MPN accuracy

Both imported real MPNs are exact orderable variants confirmed in the manufacturers' documents (see manufacturer_evidence_review.csv). The fabricated MPN was not confirmed and could not be selected, but it leaks into the final package component summary (QA2-DEF-003).

## 5. Interfaces

The I2C interface with null speed and logic level was flagged as an open HIGH issue (correct). An engineer-entered SWD clock of 4 MHz with no evidence was accepted without a provenance flag (QA2-DEF-011).

## 6. Requirement coverage, verification and completeness

* Traceability: 8/8 requirements in the matrix; 101 graph nodes / 0 dangling edges; forward and backward paths verified.
* Verification: 8/8 plans; 8 × NOT_VERIFIED; 0 PASS; frozen with exception reviews. No physical test was claimed.
* Completeness: battery protection not derived (QA2-DEF-009); blocks with no component classified as evidence gaps rather than missing hardware (QA2-DEF-004).
* Architecture comparison: a candidate missing a mandatory capability was not distinguished (QA2-DEF-005).

## 7. Diagrams

All five diagram types were generated from approved baselines with 0 dangling edges. Edges carry `FUNCTIONAL_ASSOCIATION_NOT_ELECTRICAL_VERIFICATION`; the UI and PDF state that diagrams are not schematics or verified nets. No diagram is presented as a verified PCB design.
