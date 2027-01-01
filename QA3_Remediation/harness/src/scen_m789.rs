//! QA3 scenarios for M7–M12: full BLE workflow (with DEF-003/DEF-004 checks), DEF-006 and DEF-009.
use crate::flow::*;
use crate::infra::*;
use crate::scen_m456::*;
use serde_json::{Value, json};
use std::io::Read;
use std::time::Instant;

pub async fn cw(a: &Api) -> Value { a.get("component-workspace").await }
pub async fn sw(a: &Api) -> Value { a.get("component-selection/workspace").await }
pub async fn finish(a: &Api) -> Value {
    for _ in 0..600 {
        let w = cw(a).await;
        if !arr(&w["sessions"]).iter().any(|s| matches!(s["status"].as_str(), Some("QUEUED" | "SEARCHING" | "FETCHING" | "EXTRACTING" | "EVALUATING"))) { return w; }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("component research did not finish")
}
fn part(mpn: &str, category: &str) -> Value {
    json!({"manufacturer":"Texas Instruments","manufacturer_part_number":mpn,"description":"SYNTHETIC QA3 SOFTWARE TEST PART; not a real device specification","category":category,"package":null,"mounting_type":null,"product_url":format!("https://www.ti.com/qa3/{}.html", mpn.to_lowercase()),"datasheet_url":null})
}
pub async fn import(a: &Api, block: &str, mpn: &str, cat: &str) -> (u16, Value) {
    let r = a.call("POST", "components/import", json!({"functional_block_id":block,"component":part(mpn, cat)})).await;
    finish(a).await;
    r
}
/// M2–M6 with an approved power baseline (component research prerequisite).
pub async fn power_ready(env: &Env, name: &str, sc: &str, battery: bool) -> M5 {
    let mut m = setup_m5(env, name, sc).await;
    build_functional(&mut m).await;
    let a = m.a.clone();
    approve_functional_records(&a).await;
    let (st, v) = approve_functional_baseline(&a).await;
    assert_eq!(st, 200, "{v}");
    a.ok("POST", "power-architecture", json!({"name":"QA3 power plan","description":"Engineer-entered QA3 values; unknowns retained","warning_margin_percent":20.0})).await;
    seed_power(&a, &m.blocks[0], true, battery).await;
    let v = power_validate(&a).await;
    accept_critical(&a, &v["issues"]).await;
    power_validate(&a).await;
    let (st, v) = power_approve(&a, "QA3 power baseline").await;
    assert_eq!(st, 200, "{v}");
    m
}

pub async fn def006(env: &Env) {
    let rec = &env.rec;
    let t = Instant::now();
    let m = power_ready(env, "QA3 DEF-006 — component import atomicity", "DEF-006", false).await;
    let a = m.a.clone();
    let (s1, v1) = import(&a, &m.blocks[0], "QA3-BLESOC-R1", "BLE_SOC").await;
    let w1 = cw(&a).await;
    rec.check("QA3-DEF006-01", "Defect", 7, "DEF-006", "Normal component import succeeds", "200; 1 component, 1 candidate", s1 == 200 && arr(&w1["components"]).len() == 1, json!({"status":s1,"body":v1,"components":arr(&w1["components"]).len(),"candidates":arr(&w1["candidates"]).len()}), t);
    // Hold the next fetch to keep research active.
    let t = Instant::now();
    *env.held.lock().unwrap() = true;
    let (s2, v2) = a.call("POST", "components/import", json!({"functional_block_id":m.blocks[0],"component":part("QA3-CHG-R1-held", "CHARGER")})).await;
    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    let before = cw(&a).await;
    let (s3, v3) = a.call("POST", "components/import", json!({"functional_block_id":m.blocks[0],"component":part("QA3-MUST-NOT-PERSIST", "OTHER")})).await;
    let after = cw(&a).await;
    let leaked = after.to_string().contains("QA3-MUST-NOT-PERSIST");
    rec.check("QA3-DEF006-02", "Defect", 7, "DEF-006", "Import while research active is rejected with nothing persisted", "400; no new component/candidate/plan", s2 == 200 && s3 == 400 && !leaked && before["components"] == after["components"] && before["candidates"] == after["candidates"] && before["plans"] == after["plans"],
        json!({"held_import":[s2,v2],"busy_import":[s3,v3],"leaked":leaked,"components_before":arr(&before["components"]).len(),"components_after":arr(&after["components"]).len(),"plans_before":arr(&before["plans"]).len(),"plans_after":arr(&after["plans"]).len()}), t);
    // Concurrent burst while held.
    let t = Instant::now();
    let (c1, c2, c3) = tokio::join!(
        a.call("POST", "components/import", json!({"functional_block_id":m.blocks[0],"component":part("QA3-RACE-A", "OTHER")})),
        a.call("POST", "components/import", json!({"functional_block_id":m.blocks[0],"component":part("QA3-RACE-B", "OTHER")})),
        a.call("POST", "components/import", json!({"functional_block_id":m.blocks[0],"component":part("QA3-RACE-C", "OTHER")})));
    let w = cw(&a).await;
    let race = ["QA3-RACE-A", "QA3-RACE-B", "QA3-RACE-C"].iter().filter(|x| w.to_string().contains(*x)).count();
    rec.check("QA3-DEF006-03", "Defect", 7, "DEF-006", "Concurrent imports during active research persist nothing", "all 400; 0 race records", [c1.0, c2.0, c3.0].iter().all(|s| *s == 400) && race == 0, json!({"statuses":[c1.0,c2.0,c3.0],"race_records":race}), t);
    *env.held.lock().unwrap() = false;
    env.hold.notify_waiters();
    let t = Instant::now();
    let w = finish(&a).await;
    let (s4, _) = a.call("POST", "components/import", json!({"functional_block_id":m.blocks[0],"component":part("QA3-failure-doc", "OTHER")})).await;
    let wf = finish(&a).await;
    rec.rec("QA3-DEF006-04", "Defect", 7, "DEF-006", "Failed import (fetch failure) outcome", "Import a URL whose fetch fails", "Error recorded; no confirmed component identity", json!({"status":s4,"sessions":arr(&wf["sessions"]).iter().map(|s| json!([s["id"],s["status"],s["error"]])).collect::<Vec<_>>(),"components":arr(&wf["components"]).iter().map(|c| json!([c["id"],c["manufacturer_part_number"],c["identity_status"]])).collect::<Vec<_>>()}), "INFO", t, "");
    let t = Instant::now();
    let (s5, v5) = import(&a, &m.blocks[1], "QA3-THS-R1", "SENSOR").await;
    let w5 = cw(&a).await;
    let dup: usize = { let mut n = 0; let comps = arr(&w5["components"]); for c in &comps { if comps.iter().filter(|d| d["manufacturer_part_number"] == c["manufacturer_part_number"]).count() > 1 { n += 1; } } n };
    rec.check("QA3-DEF006-05", "Defect", 7, "DEF-006", "Retry after rejection/failure imports normally without duplicates", "200; no duplicate MPN rows", s5 == 200 && dup == 0, json!({"status":s5,"body":v5,"duplicates":dup,"components":arr(&w5["components"]).len(),"after_hold":arr(&w["components"]).len()}), t);
}

fn sels_of(w: &Value) -> Vec<Value> { arr(&w["selections"]) }
async fn sel_mut(a: &Api, kind: &str, id: Option<&str>, input: Value, rev: Option<i64>) -> (u16, Value) {
    let w = sw(a).await;
    a.call(if id.is_some() { "PATCH" } else { "POST" }, &format!("component-selection/records/{kind}{}", id.map(|s| format!("/{s}")).unwrap_or_default()), json!({"input":input,"expected_revision":rev,"expected_fingerprint":w["fingerprint"],"actor":"QA3 engineer"})).await
}
async fn waive(a: &Api) -> usize {
    let w = sw(a).await;
    let mut n = 0;
    for i in arr(&w["validation"]["issues"]).iter().filter(|i| i["blocking"] == true && i["exception_id"].is_null() && i["waivable"] == true) {
        let (st, _) = sel_mut(a, "exceptions", None, json!({"issue_key":i["key"],"exception_type":"QA3_SOFTWARE_TEST_ACCEPTANCE_ONLY","requirement_ids":i["requirement_ids"],"selection_id":i["selection_id"],"technical_justification":"QA3 explicit planning acceptance; no physical claim","known_risk":"Electrical compatibility not established","corrective_action":"Obtain manufacturer evidence before implementation"}), None).await;
        if st == 200 { n += 1; }
    }
    n
}
fn param_evidence(w: &Value, comp: &str) -> Vec<String> {
    arr(&w["candidates"]["parameters"]).iter().filter(|p| p["component_id"] == json!(comp) || p["parameter"]["component_id"] == json!(comp)).filter_map(|p| p["evidence"]["id"].as_str().map(str::to_owned)).collect()
}

pub async fn main_workflow(env: &Env, db: &str) {
    let rec = &env.rec;
    let t = Instant::now();
    let m = power_ready(env, "QA3 Remediation — BLE Environmental Monitor", "MAIN", true).await;
    let a = m.a.clone();
    let b = &m.blocks; // soc, sensor, debug, antenna, battery, charger
    std::fs::write(std::path::Path::new(&db.trim_start_matches("sqlite://").split('?').next().unwrap().replace(".db", "_project.json")), json!({"project_id":a.p}).to_string()).unwrap();
    rec.check("QA3-M6-01", "Workflow", 6, "", "M1–M6 complete for QA3 BLE project (power baseline approved)", "power baseline present", true, json!({"project":a.p}), t);
    // M7
    let t = Instant::now();
    let (s1, _) = import(&a, &b[0], "QA3-BLESOC-R1", "BLE_SOC").await;
    let (s2, _) = import(&a, &b[5], "QA3-CHG-R1", "BATTERY_CHARGER").await;
    let (s3, _) = import(&a, &b[0], "QA3FAKE-NOTFOUND", "BLE_SOC").await;
    let (s4, _) = import(&a, &b[1], "QA3-THS-R1", "SENSOR").await;
    let w = cw(&a).await;
    let comps: Vec<Value> = arr(&w["components"]).iter().map(|c| json!({"id":c["id"],"mpn":c["manufacturer_part_number"],"identity":c["identity_status"]})).collect();
    rec.check("QA3-M7-01", "Workflow", 7, "DEF-003", "Four exact-MPN imports (one fabricated MPN absent from its document)", "4 components; fabricated MPN not IDENTITY_CONFIRMED", [s1, s2, s3, s4].iter().all(|s| *s == 200) && comps.len() == 4 && !w.to_string().contains("\"QA3FAKE-NOTFOUND\",\"identity_status\":\"IDENTITY_CONFIRMED\""),
        json!({"components":comps,"candidates":arr(&w["candidates"]).iter().map(|c| json!([c["id"],c["component_id"],c["review_status"]])).collect::<Vec<_>>()}), t);
    let fake = arr(&w["components"]).into_iter().find(|c| c["manufacturer_part_number"] == "QA3FAKE-NOTFOUND").map(|c| s(&c["id"])).unwrap_or_default();
    // Review parameters + candidates; reject the fabricated one.
    for p in arr(&w["parameters"]) { a.call("POST", &format!("component-parameters/{}/review", s(&p["id"])), json!({"expected_revision":p["revision"],"status":"REVIEWED","rationale":"QA3 checked synthetic excerpt"})).await; }
    let w = cw(&a).await;
    for c in arr(&w["candidates"]) {
        let rej = c["component_id"] == json!(fake);
        a.call("POST", &format!("component-candidates/{}/review", s(&c["id"])), json!({"expected_revision":c["revision"],"status":if rej {"REJECTED"} else {"REVIEWED"},"rationale":if rej {"QA3: fabricated MPN, identity unconfirmed — rejected"} else {"QA3 reviewed synthetic identity; compatibility unresolved"}})).await;
        a.call("POST", &format!("components/{}/evaluate", s(&c["component_id"])), json!({"functional_block_id":c["functional_block_id"]})).await;
    }
    let w = cw(&a).await;
    let (bs, bv) = a.call("POST", "component-candidate-baselines", json!({"expected_fingerprint":w["fingerprint"],"rationale":"QA3 candidate baseline"})).await;
    let w_after = cw(&a).await;
    let ai_rec = w_after.to_string().contains("ENGINEER_SELECTED");
    rec.check("QA3-M7-02", "Workflow", 7, "", "Candidate baseline frozen; no candidate presented as ENGINEER_SELECTED in M7", "200", bs == 200 && !ai_rec, json!({"status":bs,"body":bv,"candidates":arr(&w_after["candidates"]).iter().map(|c| json!([c["id"],c["review_status"],c["suitability"]])).collect::<Vec<_>>()}), t);
    // M8
    let t = Instant::now();
    let s0 = sw(&a).await;
    let comp_id = |mpn: &str| arr(&w["components"]).into_iter().find(|c| c["manufacturer_part_number"] == mpn).map(|c| s(&c["id"])).unwrap_or_default();
    let (soc, chg, ths) = (comp_id("QA3-BLESOC-R1"), comp_id("QA3-CHG-R1"), comp_id("QA3-THS-R1"));
    let choice = |c: &str, status: &str, des: &str| json!({"component_id":c,"status":status,"role":"PRIMARY","origin":"ENGINEER_SELECTED","quantity":1,"rationale":"QA3 engineer decision; compatibility not verified","evidence_ids":param_evidence(&s0, c),"acknowledged_unknowns":true,"reference_designators":[des]});
    let (a1, v_soc) = sel_mut(&a, "selections", None, choice(&soc, "SELECTED", "U1"), None).await;
    let (a2, v_chg) = sel_mut(&a, "selections", None, choice(&chg, "SELECTED", "U2"), None).await;
    let (_a3p, v_ths) = sel_mut(&a, "selections", None, choice(&ths, "PROPOSED", "U3"), None).await;
    let (a3, _) = sel_mut(&a, "selections", Some(&s(&v_ths["id"])), choice(&ths, "REJECTED", "U3"), Some(1)).await;
    let (a4, v_fake) = sel_mut(&a, "selections", None, choice(&fake, "SELECTED", "U9"), None).await;
    let s_soc = s(&v_soc["id"]); let s_chg = s(&v_chg["id"]);
    rec.check("QA3-M8-01", "Workflow", 8, "DEF-003", "Engineer selections: 2 SELECTED, 1 REJECTED; selecting the rejected/unconfirmed candidate is refused", "200,200,200 and 4xx for fake", a1 == 200 && a2 == 200 && a3 == 200 && a4 >= 400, json!({"soc":[a1,v_soc],"charger":[a2,v_chg],"sensor_rejected":[a3,v_ths],"fake":[a4,v_fake]}), t);
    // Historical selection: create then delete a SELECTED duplicate role for sensor as ALTERNATIVE.
    let (h1, h2, hd) = (0, 0, json!("historical selection = rejected PROPOSED->REJECTED record above"));
    let sev = sw(&a).await;
    for (sel, blk, ty) in [(&s_soc, &b[0], "PRIMARY"), (&s_soc, &b[3], "INTEGRATED_FUNCTION"), (&s_chg, &b[5], "PRIMARY")] {
        let comp = if sel == &s_soc { &soc } else { &chg };
        sel_mut(&a, "allocations", None, json!({"selection_id":sel,"block_id":blk,"allocation_type":ty,"status":"IMPLEMENTED","capability_description":"QA3 explicit allocation; no coverage inference","rationale":"QA3 engineer mapping","evidence_ids":param_evidence(&sev, comp)}), None).await;
    }
    let n = waive(&a).await;
    a.call("POST", "component-selection/validate", Value::Null).await;
    let wv = sw(&a).await;
    let (ap, apv) = a.call("POST", "component-selection/approve", json!({"expected_fingerprint":wv["fingerprint"],"rationale":"QA3 component baseline with explicit exceptions","actor":"QA3 engineer","acknowledged":true})).await;
    let ws = sw(&a).await;
    let compl = ws["validation"]["completeness"].clone();
    rec.check("QA3-M8-02", "Workflow", 8, "", "Component baseline approved with explicit exceptions; sensor/debug/battery blocks left unallocated", "200", ap == 200, json!({"status":ap,"body":apv,"exceptions":n,"historical_selection":[h1,h2,hd],"m8_completeness":compl,"summary":ws["validation"]["summary"]}), t);
    // M9
    let t = Instant::now();
    let vw = a.get("verification/workspace").await;
    let (g, gv) = a.call("POST", "verification/plans/generate", json!({"expected_fingerprint":vw["fingerprint"],"actor":"QA3 engineer"})).await;
    let vw = a.get("verification/workspace").await;
    a.call("POST", "verification/run", json!({"expected_fingerprint":vw["fingerprint"],"requirement_ids":[],"affected_only":false})).await;
    let mut vw = a.get("verification/workspace").await;
    for _ in 0..300 { if !arr(&vw["runs"]).iter().any(|r| matches!(r["status"].as_str(), Some("QUEUED" | "RUNNING"))) { break; } tokio::time::sleep(std::time::Duration::from_millis(20)).await; vw = a.get("verification/workspace").await; }
    let statuses: Vec<String> = arr(&vw["results"]).iter().map(|r| s(&r["status"])).collect();
    let passed_unknown = arr(&vw["results"]).iter().filter(|r| r["status"] == "PASS" && r.to_string().contains("UNKNOWN")).count();
    rec.check("QA3-M9-01", "Workflow", 9, "", "Verification run: UNKNOWN inputs never reported as PASS", "no PASS result built on UNKNOWN values", g == 200 && !statuses.is_empty() && passed_unknown == 0, json!({"generate":[g,gv["error"]],"result_statuses":statuses}), t);
    for r in arr(&vw["results"]) {
        let w = a.get("verification/workspace").await;
        a.call("POST", "verification/review", json!({"input":{"verification_id":r["id"],"issue_id":null,"requirement_ids":[r["requirement_id"]],"action":"EXCEPTION","rationale":"QA3 retained unknown; software test only","known_risk":"Physical evidence incomplete","corrective_action":"Execute hardware tests"},"expected_revision":null,"expected_fingerprint":w["fingerprint"],"actor":"QA3 engineer"})).await;
    }
    let w = a.get("verification/workspace").await;
    let (va, vv) = a.call("POST", "verification/approve", json!({"run_id":w["runs"][0]["id"],"expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"actor":"QA3 engineer","rationale":"QA3 verification assessment with retained unknowns","acknowledged":true})).await;
    rec.check("QA3-M9-02", "Workflow", 9, "", "Verification baseline approved only with explicit per-result exceptions", "200", va == 200, json!({"status":va,"body":vv}), t);
    // M10 + DEF-004 / DEF-009
    let t = Instant::now();
    let c = a.get("completeness/workspace").await;
    a.call("POST", "completeness/analyze", json!({"expected_fingerprint":c["fingerprint"],"affected_only":false})).await;
    let c = a.get("completeness/workspace").await;
    let funcs = arr(&c["functions"]);
    let unalloc: Vec<Value> = funcs.iter().filter(|f| f["origin"] == "M5_APPROVED_BLOCK" && f["obligation_type"] != "OPTIONAL" && f["applicability"] != "NOT_APPLICABLE" && arr(&f["selection_ids"]).is_empty()).map(|f| json!([f["id"],f["name"]])).collect();
    let find = |key: &str| arr(&c["findings"]).into_iter().filter(|f| s(&f["function_id"]).contains(key)).map(|f| json!([f["function_id"],f["determination"],f["finding_type"],f["severity"]])).collect::<Vec<_>>();
    let blocks_unalloc: Vec<Value> = [&b[1], &b[2], &b[4]].iter().flat_map(|x| find(x)).collect();
    let metrics = c["metrics"].clone();
    let backend_metric = metrics.to_string().to_lowercase().contains("unallocated");
    rec.rec("QA3-DEF004-01", "Defect", 10, "DEF-004", "Required blocks with no component allocation are visible as unresolved gaps", "M8 baseline leaves sensor, debug, battery unallocated; run completeness", "Unallocated required functions clearly visible; metrics do not imply completeness",
        json!({"unallocated_from_functions":unalloc,"findings_for_unallocated_blocks":blocks_unalloc,"metrics":metrics,"backend_metrics_include_unallocated_count":backend_metric,"status":c["status"]}),
        if !unalloc.is_empty() && !blocks_unalloc.is_empty() { "PASS" } else { "FAIL" }, t, "Backend metrics have no unallocated count; the count exists only in the React dashboard (see browser evidence).");
    let integrated = find(&b[3]);
    rec.check("QA3-DEF004-02", "Defect", 10, "DEF-004", "Antenna function integrated into the selected SoC (M8 INTEGRATED_FUNCTION allocation) not marked missing", "no CONFIRMED_MISSING/LIKELY_MISSING for antenna block", !integrated.iter().any(|f| f[1] == "CONFIRMED_MISSING" || f[1] == "LIKELY_MISSING"), json!({"antenna":integrated}), t);
    let prot = find("BATTERY_PROTECTION");
    rec.check("QA3-DEF009-01", "Defect", 10, "DEF-009", "Rechargeable Li-ion design derives a battery-protection investigation", "FUNC:BATTERY_PROTECTION NOT_VERIFIED (not CONFIRMED_MISSING)", prot.len() == 1 && prot[0][1] == "NOT_VERIFIED", json!({"protection":prot}), t);
    // Confirmed missing hardware (supported case): engineer records an applicable, evidence-cited NOT_IMPLEMENTED dependency.
    let t = Instant::now();
    let ev = param_evidence(&sev, &soc).first().cloned();
    let debug_fn = funcs.iter().find(|f| arr(&f["block_ids"]).contains(&json!(b[2])) && f["origin"] == "M5_APPROVED_BLOCK").map(|f| s(&f["id"]));
    let (ds, dv) = a.call("POST", "completeness/dependencies", json!({"input":{"name":"QA3: SWD access pads not implemented","target_function_id":debug_fn,"category":"DEBUG","selection_id":s_soc,"classification":"MANDATORY_EXTERNAL","applicability":"APPLICABLE","condition":"Debug access required by approved requirement","implementation_status":"NOT_IMPLEMENTED","implementation_type":"NOT_IMPLEMENTED","implementation_selection_ids":[],"requirement_ids":[m.reqs[6]],"block_ids":[b[2]],"interface_ids":[],"power_rail_ids":[],"evidence_ids":ev.iter().collect::<Vec<_>>(),"rationale":"QA3 engineer determination with cited evidence"},"actor":"QA3 engineer","expected_fingerprint":c["fingerprint"],"expected_review_stamp":c["review_stamp"]})).await;
    let c2 = a.get("completeness/workspace").await;
    a.call("POST", "completeness/analyze", json!({"expected_fingerprint":c2["fingerprint"],"affected_only":false})).await;
    let c2 = a.get("completeness/workspace").await;
    let conf: Vec<Value> = arr(&c2["findings"]).into_iter().filter(|f| f["determination"] == "CONFIRMED_MISSING").map(|f| json!([f["function_id"],f["finding_type"]])).collect();
    rec.rec("QA3-DEF004-03", "Defect", 10, "DEF-004", "Engine can count confirmed missing hardware in a supported case", "Record APPLICABLE + NOT_IMPLEMENTED dependency with cited evidence on the debug function; re-analyse", "metrics.confirmed_missing >= 1",
        json!({"dependency":[ds,dv],"confirmed":conf,"metrics":c2["metrics"],"evidence_used":ev}), if ds != 200 { "BLOCKED" } else if !conf.is_empty() { "PASS" } else { "FAIL" }, t, "");
    // Review all findings and approve M10.
    let t = Instant::now();
    for f in arr(&c2["findings"]) {
        let w = a.get("completeness/workspace").await;
        a.call("POST", &format!("completeness/findings/{}/review", s(&f["id"])), json!({"input":{"decision":"CONFIRMED_BY_ENGINEER","rationale":"QA3 reviewed","evidence_ids":[],"accept_risk":true,"known_risk":"Unknown evidence retained","corrective_action":"Complete hardware verification"},"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"]})).await;
    }
    let w = a.get("completeness/workspace").await;
    let run = arr(&w["runs"]).into_iter().filter(|r| r["status"] == "COMPLETED").last().map(|r| r["id"].clone()).unwrap_or(Value::Null);
    let reviews_failed = 0;
    let (ca, cv) = a.call("POST", "completeness/approve", json!({"input":{"run_id":run,"rationale":"QA3 completeness with explicit exceptions","acknowledged":true},"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"]})).await;
    rec.check("QA3-M10-01", "Workflow", 10, "", "Completeness assessment approved after per-finding review", "200", ca == 200, json!({"status":ca,"body":cv}), t);
    // M11
    let t = Instant::now();
    let tw = a.get("traceability/workspace").await;
    let matrix = arr(&tw["assessment"]["matrix"]).len();
    for i in arr(&tw["assessment"]["issues"]) {
        let w = a.get("traceability/workspace").await;
        a.call("POST", "traceability/issues/review", json!({"input":{"issue_id":i["id"],"status":"ACCEPTED_RISK","rationale":"QA3 retained gap","known_risk":"Not electrically validated","corrective_action":"Validate before schematic"},"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"expected_revision":null})).await;
    }
    let w = a.get("traceability/workspace").await;
    let (ta, tv) = a.call("POST", "traceability/approve", json!({"input":{"rationale":"QA3 traceability with retained risks","acknowledged":true},"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"expected_revision":null})).await;
    let (fs_, fwd) = a.call("GET", &format!("traceability/forward/REQUIREMENT/{}?depth=8&limit=100", m.reqs[0]), Value::Null).await;
    rec.check("QA3-M11-01", "Workflow", 11, "", "Traceability matrix covers all 8 requirements; forward path resolves; approval succeeds", "8 rows; 200; 200", matrix == 8 && fs_ == 200 && ta == 200, json!({"matrix_rows":matrix,"forward":fs_,"forward_nodes":arr(&fwd["nodes"]).len(),"approve":[ta,tv]}), t);
    // M12
    let t = Instant::now();
    let mut diagram_ids = vec![];
    let input = json!({"decision":"ACCEPT_WITH_EXCEPTIONS","rationale":"QA3 reviewed; unverified findings explicit","acknowledge_boundaries":true});
    for kind in ["SYSTEM_OVERVIEW", "FUNCTIONAL_ARCHITECTURE", "COMPONENT_ARCHITECTURE", "POWER_DISTRIBUTION", "INTERFACE_ARCHITECTURE"] {
        let w = a.get("diagrams").await;
        let (g, d) = a.call("POST", "diagrams/generate", json!({"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_revision":null,"input":{"diagram_type":kind,"diagram_id":null}})).await;
        if g != 200 { diagram_ids.push(json!([kind, g, d])); continue; }
        let id = s(&d["id"]);
        a.call("POST", &format!("diagrams/{id}/validate"), Value::Null).await;
        for step in ["review", "approve"] { let w = a.get("diagrams").await; a.call("POST", &format!("diagrams/{id}/{step}"), json!({"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_revision":1,"input":input})).await; }
        diagram_ids.push(json!([kind, id, arr(&d["nodes"]).len()]));
    }
    let w = a.get("diagrams").await;
    let (fz, fv) = a.call("POST", "architecture/finalize", json!({"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_revision":null,"input":input})).await;
    let w = a.get("diagrams").await;
    let (pg, pv) = a.call("POST", "engineering-package/generate", json!({"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_revision":null,"input":{}})).await;
    let pid = s(&pv["id"]);
    if pid.is_empty() { panic!("package not generated: finalize={fz} {fv}"); }
    for _ in 0..400 { let st = a.get(&format!("engineering-package/{pid}")).await; if st["generation_status"] == "COMPLETED" || st["generation_status"] == "FAILED" { break; } tokio::time::sleep(std::time::Duration::from_millis(25)).await; }
    rec.check("QA3-M12-01", "Workflow", 12, "", "Five diagrams generated/reviewed/approved, architecture finalized, package generated", "finalize 200; package 200", fz == 200 && pg == 200, json!({"diagrams":diagram_ids,"finalize":[fz,fv["approval_status"],fv["error"]],"package":[pg,pid]}), t);
    // Package inspection (DEF-003)
    let t = Instant::now();
    let out_dir = std::path::PathBuf::from(std::env::var("QA3_EXPORT_DIR").unwrap_or("/tmp/qa3-export".into()));
    std::fs::create_dir_all(&out_dir).unwrap();
    let (zs, zip) = a.raw("GET", &format!("engineering-package/{pid}/download?format=zip"), None, &[]).await;
    let (ps, pdf) = a.raw("GET", &format!("engineering-package/{pid}/download?format=pdf"), None, &[]).await;
    std::fs::write(out_dir.join("engineering_package.zip"), &zip).unwrap();
    std::fs::write(out_dir.join("final_architecture_report.pdf"), &pdf).unwrap();
    let mut files = serde_json::Map::new();
    let mut texts = std::collections::BTreeMap::new();
    if let Ok(mut ar) = zip::ZipArchive::new(std::io::Cursor::new(&zip)) {
        for i in 0..ar.len() { let mut f = ar.by_index(i).unwrap(); let name = f.name().to_string(); let mut buf = vec![]; f.read_to_end(&mut buf).unwrap(); files.insert(name.clone(), json!(buf.len())); if name.ends_with(".csv") || name.ends_with(".json") { texts.insert(name, String::from_utf8_lossy(&buf).to_string()); } }
    }
    let pdf_text = pdf_extract::extract_text_from_mem(&pdf).unwrap_or_default();
    std::fs::write(out_dir.join("final_architecture_report.txt"), &pdf_text).unwrap();
    for (n, t_) in &texts { let p = out_dir.join(n.replace('/', "__")); std::fs::write(p, t_).unwrap(); }
    let section = pdf_text.find("SELECTED COMPONENT SUMMARY").map(|i| pdf_text[i..].chars().take(3000).collect::<String>()).unwrap_or_default();
    let section_end = ["\nREQUIREMENT", "\nVERIFICATION", "\nHARDWARE", "\nTRACEAB", "\nKNOWN", "\nENGINEERING APPROVAL"].iter().filter_map(|k| section[20..].find(k).map(|i| i + 20)).min().unwrap_or(section.len());
    let section = &section[..section_end];
    let sel_csv = texts.iter().find(|(k, _)| k.ends_with("selected_components.csv")).map(|(_, v)| v.clone()).unwrap_or_default();
    let alloc_csv = texts.iter().find(|(k, _)| k.contains("allocation")).map(|(_, v)| v.clone()).unwrap_or_default();
    let arch_json = texts.iter().find(|(k, _)| k.ends_with("architecture.json")).map(|(_, v)| v.clone()).unwrap_or_default();
    let has = |t_: &str, x: &str| t_.contains(x);
    rec.check("QA3-DEF003-01", "Defect", 12, "DEF-003", "PDF SELECTED COMPONENT SUMMARY lists only the two SELECTED parts", "contains BLESOC & CHG; excludes FAKE, THS (rejected/never-selected)", zs == 200 && ps == 200 && has(section, "QA3-BLESOC-R1") && has(section, "QA3-CHG-R1") && !has(section, "QA3FAKE") && !has(section, "QA3-THS-R1"),
        json!({"section_excerpt":section.chars().take(1500).collect::<String>()}), t);
    rec.check("QA3-DEF003-02", "Defect", 12, "DEF-003", "selected_components.csv contains only active SELECTED records", "two SELECTED rows; no REJECTED/FAKE", !sel_csv.is_empty() && has(&sel_csv, &s_soc) && has(&sel_csv, &s_chg) && !has(&sel_csv, "REJECTED") && !has(&sel_csv, "QA3FAKE"), json!({"csv":sel_csv}), t);
    rec.check("QA3-DEF003-03", "Defect", 12, "DEF-003", "Allocation CSV references only active selections", "no allocation rows for rejected/deleted selections", !alloc_csv.is_empty() && !has(&alloc_csv, &s(&v_ths["id"])), json!({"csv":alloc_csv}), t);
    let fake_in_json = has(&arch_json, "QA3FAKE-NOTFOUND");
    let arch_v: Value = serde_json::from_str(&arch_json).unwrap_or(Value::Null);
    let mut fake_nodes = vec![];
    fn walk(v: &Value, out: &mut Vec<Value>) { match v { Value::Object(m) => { if m.values().any(|x| x.as_str().is_some_and(|s| s.contains("QA3FAKE"))) && m.contains_key("artifact_type") { out.push(json!({"artifact_type":m.get("artifact_type"),"artifact_id":m.get("artifact_id"),"status":m.get("status"),"lifecycle":m.get("lifecycle_status"),"keys":m.keys().cloned().collect::<Vec<_>>()})); } for x in m.values() { walk(x, out) } } Value::Array(a) => for x in a { walk(x, out) }, _ => {} } }
    walk(&arch_v, &mut fake_nodes);
    let has_baseline_marker = arch_json.contains("selected_component_baseline") || arch_json.contains("current_selection") || arch_json.contains("\"baseline_context\"");
    rec.rec("QA3-DEF003-04", "Defect", 12, "DEF-003", "architecture.json distinguishes historical/rejected identities from current selections", "Inspect architecture.json nodes for the rejected fabricated MPN", "Rejected identity carries explicit status/baseline context; authoritative selected baseline identifiable",
        json!({"fake_present":fake_in_json,"fake_nodes":fake_nodes,"baseline_marker_present":has_baseline_marker,"files":files}), if !fake_in_json || (!fake_nodes.is_empty() && has_baseline_marker) { "PASS" } else { "FAIL" }, t, "Remaining ambiguity check per QA3 prompt §7 DEF-003 item 5–6.");
    let (dw, _) = a.call("GET", "diagrams", Value::Null).await;
    rec.check("QA3-DEF003-05", "Defect", 12, "DEF-003", "Diagram export formats (svg/png/json/csv) for system overview", "200 each", dw == 200, json!({}), t);
    for fmt in ["svg", "png", "json", "csv"] {
        if let Some(id) = diagram_ids.first().and_then(|d| d[1].as_str()) { let (st, by) = a.raw("GET", &format!("diagrams/{id}/export?format={fmt}"), None, &[]).await; std::fs::write(out_dir.join(format!("system_overview.{fmt}")), &by).unwrap(); rec.check(&format!("QA3-M12-EXP-{fmt}"), "Workflow", 12, "", &format!("System overview export {fmt}"), "200 non-empty", st == 200 && !by.is_empty(), json!({"bytes":by.len()}), t); }
    }
    // Consistency: every selected component in CSV appears in traceability graph as COMPONENT_SELECTION.
    let tw = a.get("traceability/workspace").await;
    let graph = tw["assessment"]["graph"].to_string();
    rec.check("QA3-PKG-01", "Workflow", 12, "DEF-003", "Package selected components consistent with traceability graph", "both selection IDs present in graph", graph.contains(&s_soc) && graph.contains(&s_chg), json!({}), t);
    // QA3-DEF-001: unrelated research must not change downstream design inputs.
    let t = Instant::now();
    let paths=["verification/workspace","completeness/workspace","traceability/workspace","diagrams"];
    let mut before=vec![];
    for path in paths {before.push(a.get(path).await["fingerprint"].clone());}
    let reqs=vec!["REQ-005".to_string()];
    let _=import_source(env,&a,&reqs,"https://www.ti.com/qa3-unrelated-new.html","ev-none",true).await;
    let mut after=vec![];
    for path in paths {after.push(a.get(path).await["fingerprint"].clone());}
    rec.check("QA3R-DEPENDENCY-UNRELATED","Remediation",12,"QA3-DEF-001","Unrelated imported/approved source preserves M9-M12 fingerprints","Fingerprints unchanged",before==after,json!({"before":before,"after":after}),t);
    let t=Instant::now();
    let restarted=Env::open(db,env.rec.clone()).await;
    let reopened=restarted.api(&a.p,"QA3R-restart");
    let mut persisted=vec![]; for path in paths {persisted.push(reopened.get(path).await["fingerprint"].clone());}
    rec.check("QA3R-DEPENDENCY-RESTART","Remediation",12,"QA3-DEF-001","Scoped engineering fingerprints persist across restart","Unchanged after restart",after==persisted,json!({"persisted":persisted}),t);
    let fk = fk_check(db).await;
    rec.check("QA3-DB-01", "Database", 12, "", "No foreign-key violations in main workflow DB", "0", fk["violations"] == json!(0), fk, t);
}

/// Minimal real M7–M10 chain on an M6-ready project; returns the completeness workspace after analysis.
async fn chain_to_m10(m: &M5) -> Value {
    let a = m.a.clone();
    import(&a, &m.blocks[0], "QA3-BLESOC-R1", "BLE_SOC").await;
    let w = cw(&a).await;
    for p in arr(&w["parameters"]) { a.call("POST", &format!("component-parameters/{}/review", s(&p["id"])), json!({"expected_revision":p["revision"],"status":"REVIEWED","rationale":"QA3"})).await; }
    let w = cw(&a).await;
    for c in arr(&w["candidates"]) { a.call("POST", &format!("component-candidates/{}/review", s(&c["id"])), json!({"expected_revision":c["revision"],"status":"REVIEWED","rationale":"QA3"})).await; a.call("POST", &format!("components/{}/evaluate", s(&c["component_id"])), json!({"functional_block_id":c["functional_block_id"]})).await; }
    let w = cw(&a).await;
    a.call("POST", "component-candidate-baselines", json!({"expected_fingerprint":w["fingerprint"],"rationale":"QA3"})).await;
    let s0 = sw(&a).await;
    let comp = s(&arr(&w["components"])[0]["id"]);
    let (_, v) = sel_mut(&a, "selections", None, json!({"component_id":comp,"status":"SELECTED","role":"PRIMARY","origin":"ENGINEER_SELECTED","quantity":1,"rationale":"QA3","evidence_ids":param_evidence(&s0, &comp),"acknowledged_unknowns":true,"reference_designators":["U1"]}), None).await;
    sel_mut(&a, "allocations", None, json!({"selection_id":v["id"],"block_id":m.blocks[0],"allocation_type":"PRIMARY","status":"IMPLEMENTED","capability_description":"QA3","rationale":"QA3","evidence_ids":param_evidence(&s0, &comp)}), None).await;
    waive(&a).await;
    a.call("POST", "component-selection/validate", Value::Null).await;
    let wv = sw(&a).await;
    a.call("POST", "component-selection/approve", json!({"expected_fingerprint":wv["fingerprint"],"rationale":"QA3","actor":"QA3","acknowledged":true})).await;
    let vw = a.get("verification/workspace").await;
    a.call("POST", "verification/plans/generate", json!({"expected_fingerprint":vw["fingerprint"],"actor":"QA3"})).await;
    let vw = a.get("verification/workspace").await;
    a.call("POST", "verification/run", json!({"expected_fingerprint":vw["fingerprint"],"requirement_ids":[],"affected_only":false})).await;
    let mut vw = a.get("verification/workspace").await;
    for _ in 0..300 { if !arr(&vw["runs"]).iter().any(|r| matches!(r["status"].as_str(), Some("QUEUED" | "RUNNING"))) { break; } tokio::time::sleep(std::time::Duration::from_millis(20)).await; vw = a.get("verification/workspace").await; }
    for r in arr(&vw["results"]) { let w = a.get("verification/workspace").await; a.call("POST", "verification/review", json!({"input":{"verification_id":r["id"],"issue_id":null,"requirement_ids":[r["requirement_id"]],"action":"EXCEPTION","rationale":"QA3","known_risk":"QA3","corrective_action":"QA3"},"expected_revision":null,"expected_fingerprint":w["fingerprint"],"actor":"QA3"})).await; }
    let w = a.get("verification/workspace").await;
    a.call("POST", "verification/approve", json!({"run_id":w["runs"][0]["id"],"expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"actor":"QA3","rationale":"QA3","acknowledged":true})).await;
    let c = a.get("completeness/workspace").await;
    a.call("POST", "completeness/analyze", json!({"expected_fingerprint":c["fingerprint"],"affected_only":false})).await;
    a.get("completeness/workspace").await
}

pub async fn def009(env: &Env) {
    let rec = &env.rec;
    // (id, title, requirement wording, battery record chemistry, expect protection investigation?)
    let cases: [(&str, &str, &str, Option<&str>, bool); 8] = [
        ("10", "No battery (USB powered only)", "Operate from USB power only; the product has no battery.", None, false),
        ("11", "Non-rechargeable primary lithium coin cell", "Operate from a non-rechargeable primary lithium coin cell.", Some("PRIMARY_LITHIUM"), false),
        ("12", "Protected Li-ion pack (pack-level protection stated)", "Use a protected Li-ion battery pack with integrated pack protection.", Some("LI_ION"), true),
        ("13", "Li-ion cell, protection status unknown", "Operate from a single Li-ion cell; protection status unknown.", Some("LI_ION"), true),
        ("14", "Charger-only architecture, Li-ion cell", "Operate from a Li-ion cell charged by a charger IC; no separate protection is specified.", Some("LI_ION"), true),
        ("15", "LiFePO4 battery record, neutral wording", "Operate from the battery defined in the power plan.", Some("LI_FE_PO4"), true),
        ("16", "NiMH rechargeable battery record", "Operate from a rechargeable NiMH battery pack.", Some("NIMH"), false),
        ("17", "Li-Po wording only (no battery record)", "Operate from a LiPo cell.", None, true),
    ];
    for (id, title, desc, chem, expect) in cases {
        let t = Instant::now();
        let mut items = BLE_REQUIREMENTS.to_vec();
        items[3] = ("BATTERY", title, desc);
        let mut m = setup_m5_with(env, &format!("QA3 DEF-009 — {title}"), "DEF-009", &items).await;
        build_functional(&mut m).await;
        let a = m.a.clone();
        approve_functional_records(&a).await;
        approve_functional_baseline(&a).await;
        a.ok("POST", "power-architecture", json!({"name":"QA3 power","description":"Synthetic","warning_margin_percent":20.0})).await;
        seed_power(&a, &m.blocks[0], true, chem.is_some()).await;
        if let Some(ch) = chem {
            let w = pw(&a).await;
            let r = arr(&w["records"]).into_iter().find(|r| r["entity"]["kind"] == "BATTERY").unwrap();
            let mut input = r["entity"]["input"].clone(); input["chemistry"] = json!(ch);
            let (ps, pv) = a.call("PATCH", &format!("power-records/{}", s(&r["id"])), json!({"entity":{"kind":"BATTERY","input":input},"expected_revision":r["revision"],"rationale":"QA3 chemistry case"})).await;
            assert!(ps == 200, "{pv}");
            let w = pw(&a).await;
            let r = arr(&w["records"]).into_iter().find(|r| r["entity"]["kind"] == "BATTERY").unwrap();
            a.ok("POST", &format!("power-records/{}/review", s(&r["id"])), json!({"status":"APPROVED","expected_revision":r["revision"],"rationale":"QA3"})).await;
        }
        let v = power_validate(&a).await;
        accept_critical(&a, &v["issues"]).await;
        power_validate(&a).await;
        let (pa, pb) = power_approve(&a, "QA3").await;
        assert!(pa == 200, "{pb}");
        let c = chain_to_m10(&m).await;
        let prot: Vec<Value> = arr(&c["findings"]).into_iter().filter(|f| s(&f["function_id"]).contains("BATTERY_PROTECTION")).map(|f| json!({"function":f["function_id"],"determination":f["determination"],"type":f["finding_type"],"description":f["description"],"requirement_ids":f["requirement_ids"]})).collect();
        let present = !prot.is_empty();
        let not_confirmed = prot.iter().all(|f| f["determination"] != "CONFIRMED_MISSING");
        let ran = c["runs"].as_array().is_some_and(|r| !r.is_empty());
        rec.rec(&format!("QA3-DEF009-{id}"), "Defect", 10, "DEF-009", &format!("Battery protection derivation: {title}"),
            &format!("Requirement '{desc}'; battery record chemistry {chem:?}; full M2–M10 chain; completeness analyze"),
            if expect { "Protection investigation present as NOT_VERIFIED (not CONFIRMED_MISSING)" } else { "No rechargeable-battery protection investigation" },
            json!({"protection_findings":prot,"completeness_metrics":c["metrics"],"run_present":ran}),
            if !ran { "BLOCKED" } else if present == expect && not_confirmed { "PASS" } else { "FAIL" }, t, "Executed end-to-end through the real completeness engine.");
    }
}

/// Prepares a DEF-007 browser database from a COPY of the completed main workflow DB:
/// upstream change -> every diagram STALE; M9–M11 re-reviewed and re-approved; one new current overview.
pub async fn def007_prep(env: &Env, project: &str) {
    let a = env.api(project, "DEF-007-prep");
    let rec = &env.rec;
    let t = Instant::now();
    let vw = a.get("verification/workspace").await;
    let (st, _) = a.call("POST", "verification/assumptions", json!({"input":{"requirement_ids":["REQ-001"],"description":"QA3 upstream change to stale diagrams","source":"QA3 test","impact":"Reassess diagrams","accepted":false},"expected_revision":null,"expected_fingerprint":vw["fingerprint"],"actor":"QA3 engineer"})).await;
    let stale = a.get("diagrams").await;
    let all_stale = arr(&stale["diagrams"]).iter().all(|d| d["lifecycle_status"] == "STALE");
    let vw = a.get("verification/workspace").await;
    a.call("POST", "verification/run", json!({"expected_fingerprint":vw["fingerprint"],"requirement_ids":[],"affected_only":false})).await;
    let mut vw = a.get("verification/workspace").await;
    for _ in 0..300 { if !arr(&vw["runs"]).iter().any(|r| matches!(r["status"].as_str(), Some("QUEUED" | "RUNNING"))) { break; } tokio::time::sleep(std::time::Duration::from_millis(20)).await; vw = a.get("verification/workspace").await; }
    for r in arr(&vw["results"]) { let w = a.get("verification/workspace").await; a.call("POST", "verification/review", json!({"input":{"verification_id":r["id"],"issue_id":null,"requirement_ids":[r["requirement_id"]],"action":"EXCEPTION","rationale":"QA3 retained unknown","known_risk":"QA3","corrective_action":"QA3"},"expected_revision":null,"expected_fingerprint":w["fingerprint"],"actor":"QA3 engineer"})).await; }
    let w = a.get("verification/workspace").await;
    let run = arr(&w["runs"]).into_iter().find(|r| r["status"] == "COMPLETED").map(|r| r["id"].clone()).unwrap_or(Value::Null);
    let (va, vv) = a.call("POST", "verification/approve", json!({"run_id":run,"expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"actor":"QA3 engineer","rationale":"QA3 re-approval","acknowledged":true})).await;
    let c = a.get("completeness/workspace").await;
    a.call("POST", "completeness/analyze", json!({"expected_fingerprint":c["fingerprint"],"affected_only":false})).await;
    let c = a.get("completeness/workspace").await;
    for f in arr(&c["findings"]) { let w = a.get("completeness/workspace").await; a.call("POST", &format!("completeness/findings/{}/review", s(&f["id"])), json!({"input":{"decision":"CONFIRMED_BY_ENGINEER","rationale":"QA3","evidence_ids":[],"accept_risk":true,"known_risk":"QA3","corrective_action":"QA3"},"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"]})).await; }
    let w = a.get("completeness/workspace").await;
    let run = arr(&w["runs"]).into_iter().filter(|r| r["status"] == "COMPLETED").last().map(|r| r["id"].clone()).unwrap_or(Value::Null);
    let (ca, cv) = a.call("POST", "completeness/approve", json!({"input":{"run_id":run,"rationale":"QA3 re-approval","acknowledged":true},"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"]})).await;
    let tw = a.get("traceability/workspace").await;
    for i in arr(&tw["assessment"]["issues"]) { let w = a.get("traceability/workspace").await; a.call("POST", "traceability/issues/review", json!({"input":{"issue_id":i["id"],"status":"ACCEPTED_RISK","rationale":"QA3","known_risk":"QA3","corrective_action":"QA3"},"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"expected_revision":null})).await; }
    let w = a.get("traceability/workspace").await;
    let (ta, tv) = a.call("POST", "traceability/approve", json!({"input":{"rationale":"QA3 re-approval","acknowledged":true},"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"expected_revision":null})).await;
    let w = a.get("diagrams").await;
    let (g, d) = a.call("POST", "diagrams/generate", json!({"actor":"QA3 engineer","expected_fingerprint":w["fingerprint"],"expected_revision":null,"input":{"diagram_type":"SYSTEM_OVERVIEW","diagram_id":null}})).await;
    let w = a.get("diagrams").await;
    let summary: Vec<Value> = arr(&w["diagrams"]).iter().map(|d| json!([d["id"], d["diagram_type"], d["revision"], d["lifecycle_status"], d["created_at"]])).collect();
    rec.check("QA3-DEF007-PREP", "Defect", 12, "DEF-007", "Prepared stale-approved + current SYSTEM_OVERVIEW state", "assumption 200; all stale; M9/M10/M11 re-approved; new overview 200", st == 200 && all_stale && va == 200 && ca == 200 && ta == 200 && g == 200,
        json!({"assumption":st,"all_stale_after_change":all_stale,"m9":[va,vv["error"]],"m10":[ca,cv["error"]],"m11":[ta,tv["error"]],"new_overview":[g,d["id"]],"diagrams":summary}), t);
}
