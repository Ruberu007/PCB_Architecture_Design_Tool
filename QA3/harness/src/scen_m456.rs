//! QA3 scenarios for DEF-001, DEF-002, DEF-005, DEF-010 and DEF-011.
use crate::flow::*;
use crate::infra::*;
use serde_json::{Value, json};
use std::time::Instant;

/// Shared M2–M5 setup: requirements, synthetic reference research, two architectures, selection of A.
pub struct M5 { pub a: Api, pub reqs: Vec<String>, pub arch_a: String, pub arch_b: String, pub cmp: String, pub evidence: Vec<String>, pub blocks: Vec<String> }
pub async fn setup_m5(env: &Env, name: &str, scenario: &str) -> M5 { setup_m5_with(env, name, scenario, &BLE_REQUIREMENTS[..]).await }
pub async fn setup_m5_with(env: &Env, name: &str, scenario: &str, items: &[(&str, &str, &str)]) -> M5 {
    let a = project(env, name, scenario).await;
    let reqs = requirements(&a, items).await;
    let w = import_source(env, &a, &reqs, "https://www.ti.com/qa3-ble-reference.html", "ev-reference", true).await;
    let evidence: Vec<String> = arr(&w["evidence"]).iter().map(|e| s(&e["id"])).collect();
    let ev_for = |rid: &str| -> Vec<String> { arr(&w["evidence"]).iter().filter(|e| arr(&e["requirement_links"]).iter().any(|l| l["requirement_id"] == json!(rid))).map(|e| s(&e["id"])).collect() };
    let caps_a = vec![
        capability("BLE", "BLE SoC with integrated radio", vec![reqs[0].clone(), reqs[7].clone()], ev_for(&reqs[0])),
        capability("SENSORS", "Temperature/humidity sensor", vec![reqs[1].clone(), reqs[2].clone()], ev_for(&reqs[1])),
        capability("BATTERY", "Single-cell Li-ion cell", vec![reqs[3].clone()], vec![]),
        capability("CHARGING", "USB-C linear charger", vec![reqs[4].clone()], ev_for(&reqs[4])),
        capability("POWER", "Low-power regulation", vec![reqs[5].clone()], vec![]),
        capability("DEBUG", "SWD programming header", vec![reqs[6].clone()], vec![]),
    ];
    let arch_a = architecture(&a, "QA3 Architecture A — integrated BLE SoC", caps_a, vec![]).await;
    // B deliberately omits the mandatory debug requirement (REQ for programming/debug).
    let caps_b = vec![
        capability("BLE", "BLE module", vec![reqs[0].clone(), reqs[7].clone()], vec![]),
        capability("SENSORS", "Discrete sensors", vec![reqs[1].clone(), reqs[2].clone()], vec![]),
        capability("BATTERY", "Li-ion cell", vec![reqs[3].clone()], vec![]),
        capability("CHARGING", "Charger", vec![reqs[4].clone()], vec![]),
        capability("POWER", "Regulation", vec![reqs[5].clone()], vec![]),
    ];
    let arch_b = architecture(&a, "QA3 Architecture B — module, no debug mapping", caps_b, vec![]).await;
    let (cmp, eval) = comparison(&a, &[arch_a.clone(), arch_b.clone()]).await;
    let gaps = mandatory_gaps(&a, &cmp, &arch_a).await;
    let (st, v) = select(&a, &arch_a, &cmp, &eval, gaps).await;
    assert_eq!(st, 200, "{v}");
    M5 { a, reqs, arch_a, arch_b, cmp, evidence, blocks: vec![] }
}
pub async fn build_functional(m: &mut M5) {
    let r = &m.reqs;
    let a = &m.a;
    let soc = add_block(a, block("BLE SoC (MCU + radio)", "BLE", vec![r[0].clone(), r[5].clone()], vec![], "UNDECIDED", None)).await;
    let sensor = add_block(a, block("Temperature/humidity sensor", "SENSOR", vec![r[1].clone(), r[2].clone()], vec![], "UNDECIDED", None)).await;
    let debug = add_block(a, block("SWD programming/debug access", "DEBUG", vec![r[6].clone()], vec![], "UNDECIDED", None)).await;
    let antenna = add_block(a, block("BLE antenna", "RF", vec![r[7].clone()], vec![], "UNDECIDED", None)).await;
    let battery = add_block(a, block("Single-cell Li-ion battery", "BATTERY", vec![r[3].clone()], vec![], "UNDECIDED", None)).await;
    let charger = add_block(a, block("USB-C charging", "CHARGING", vec![r[4].clone()], vec![], "UNDECIDED", None)).await;
    for (blk, rid) in [(&soc, &r[0]), (&sensor, &r[1]), (&sensor, &r[2]), (&battery, &r[3]), (&charger, &r[4]), (&soc, &r[5]), (&debug, &r[6]), (&antenna, &r[7])] {
        a.ok("PUT", "functional-allocations", json!({"block_id":blk,"requirement_id":rid,"reason":"QA3 explicit engineer allocation","partial":false,"evidence_ids":[]})).await;
    }
    a.ok("POST", "functional-dependencies", json!({"source_block_id":sensor,"target_block_id":soc,"dependency_type":"COMMUNICATES_WITH","necessity":"REQUIRED","reason":"Sensor data to SoC","evidence_ids":[]})).await;
    a.ok("POST", "functional-dependencies", json!({"source_block_id":charger,"target_block_id":battery,"dependency_type":"SUPPLIES","necessity":"REQUIRED","reason":"Charger supplies the cell","evidence_ids":[]})).await;
    a.ok("POST", "functional-interfaces", json!({"source_block_id":soc,"target_block_id":sensor,"interface_type":"I2C","direction":"BIDIRECTIONAL","description":"Sensor bus","parameters":[{"name":"Logic level","value":null,"unit":null,"evidence_ids":[]}],"evidence_ids":[],"assumptions":["Bus voltage unknown"]})).await;
    a.ok("POST", "functional-interfaces", json!({"source_block_id":soc,"target_block_id":debug,"interface_type":"SWD","direction":"BIDIRECTIONAL","description":"Programming/debug","parameters":[{"name":"Clock frequency","value":"4","unit":"MHz","evidence_ids":[]}],"evidence_ids":[],"assumptions":[]})).await;
    m.blocks = vec![soc, sensor, debug, antenna, battery, charger];
}
fn ids(v: &Value) -> Vec<String> { arr(v).iter().map(|x| s(&x["id"])).collect() }
fn counts(w: &Value) -> Value { json!({"blocks":arr(&w["blocks"]).len(),"allocations":arr(&w["allocations"]).len(),"dependencies":arr(&w["dependencies"]).len(),"interfaces":arr(&w["interfaces"]).len()}) }

pub async fn fk_check(url: &str) -> Value {
    use sqlx::{Row, sqlite::SqlitePoolOptions};
    let pool = SqlitePoolOptions::new().max_connections(1).connect(url).await.unwrap();
    let rows = sqlx::query("PRAGMA foreign_key_check").fetch_all(&pool).await.unwrap();
    let v: Vec<Value> = rows.iter().map(|r| json!({"table": r.get::<String, _>(0), "parent": r.get::<String, _>(2)})).collect();
    pool.close().await;
    json!({"violations": v.len(), "sample": v.into_iter().take(10).collect::<Vec<_>>()})
}
async fn sql_rows(url: &str, q: &str) -> Vec<Value> {
    use sqlx::{Column, Row, sqlite::SqlitePoolOptions};
    let pool = SqlitePoolOptions::new().max_connections(1).connect(url).await.unwrap();
    let rows = sqlx::query(q).fetch_all(&pool).await.unwrap();
    let out = rows.iter().map(|r| { let mut m = serde_json::Map::new(); for (i, c) in r.columns().iter().enumerate() { let v: Option<String> = r.try_get(i).ok(); m.insert(c.name().into(), json!(v)); } Value::Object(m) }).collect();
    pool.close().await;
    out
}

pub async fn def001(env: &Env, db: &str) {
    let rec = &env.rec;
    let t = Instant::now();
    let mut m = setup_m5(env, "QA3 DEF-001 — reconfirmation carry-forward", "DEF-001").await;
    build_functional(&mut m).await;
    let a = m.a.clone();
    // Engineer issue decision before reconfirmation (selection-scoped functional_issue_reviews).
    let w0 = fw(&a).await;
    let issue = arr(&w0["issues"]).into_iter().find(|i| i["severity"] != "CRITICAL");
    let mut issue_review = Value::Null;
    if let Some(i) = &issue {
        let (st, v) = a.call("POST", &format!("functional-issues/{}/review", enc(&s(&i["id"]))), json!({"status":"ACCEPTED_RISK","rationale":"QA3 explicit risk acceptance recorded before reconfirmation"})).await;
        issue_review = json!({"issue":i["id"],"status":st,"body":v});
    }
    approve_functional_records(&a).await;
    let (st, fb) = approve_functional_baseline(&a).await;
    rec.check("QA3-DEF001-01", "Defect", 5, "DEF-001", "Setup: functional baseline approved for selected architecture A", "200", st == 200, json!({"status":st,"body":fb}), t);
    a.ok("POST", "power-architecture", json!({"name":"QA3 power plan","description":"Engineer-entered synthetic values for software testing","warning_margin_percent":20.0})).await;
    let power_ids = seed_power(&a, &m.blocks[0], true, true).await;
    let v = power_validate(&a).await;
    accept_critical(&a, &v["issues"]).await;
    power_validate(&a).await;
    let (pst, pb) = power_approve(&a, "QA3 power baseline before reconfirmation").await;
    let before = fw(&a).await;
    let p_before = pw(&a).await;
    rec.check("QA3-DEF001-02", "Defect", 6, "DEF-001", "Setup: power baseline approved (critical issues individually accepted)", "200", pst == 200, json!({"status":pst,"body":pb,"records":power_ids.len()}), t);

    // Relevant evidence change makes the selection stale (expected invalidation).
    let t = Instant::now();
    let rw = a.get("research").await;
    let linked = arr(&rw["evidence"]).into_iter().find(|e| arr(&e["requirement_links"]).iter().any(|l| l["requirement_id"] == json!(m.reqs[0]))).unwrap();
    let (est, ev) = a.call("PATCH", &format!("evidence/{}", s(&linked["id"])), json!({"expected_revision":linked["revision"],"claim":"QA3 engineer-edited claim for capability-linked evidence"})).await;
    let stale = fw(&a).await;
    rec.check("QA3-DEF001-03", "Defect", 4, "DEF-001/DEF-002", "Editing capability-linked evidence invalidates the current selection", "selection_current=false", est == 200 && stale["selection_current"] == json!(false), json!({"edit_status":est,"edit":ev,"selection_current":stale["selection_current"]}), t);

    // Reconfirm the same architecture at the same revision.
    let t = Instant::now();
    let (rst, rv) = reselect(&a, &m.arch_a, &m.cmp).await;
    let after = fw(&a).await;
    let same_ids = ids(&before["blocks"]) == ids(&after["blocks"]) && ids(&before["allocations"]) == ids(&after["allocations"]) && ids(&before["dependencies"]) == ids(&after["dependencies"]) && ids(&before["interfaces"]) == ids(&after["interfaces"]);
    let pending = arr(&after["blocks"]).iter().all(|b| b["status"] != "APPROVED") && arr(&after["interfaces"]).iter().all(|b| b["status"] != "APPROVED");
    rec.check("QA3-DEF001-04", "Defect", 5, "DEF-001", "Reconfirming same architecture/revision carries blocks, allocations, dependencies and interfaces with stable IDs", "same IDs and counts; new selection id", rst == 200 && same_ids && after["selection"]["id"] != before["selection"]["id"],
        json!({"reselect_status":rst,"reselect":rv,"before":counts(&before),"after":counts(&after),"before_selection":before["selection"]["id"],"after_selection":after["selection"]["id"],"same_ids":same_ids}), t);
    rec.check("QA3-DEF001-05", "Defect", 5, "DEF-001", "Carried approved records require renewed review", "no carried record remains APPROVED", pending,
        json!({"block_statuses":arr(&after["blocks"]).iter().map(|b| json!([b["id"],b["status"],b["revision"]])).collect::<Vec<_>>()}), t);
    let (gst, _) = a.call("GET", &format!("functional-blocks/{}", m.blocks[0]), Value::Null).await;
    let (hst, hist) = a.call("GET", &format!("functional-blocks/{}/history", m.blocks[0]), Value::Null).await;
    rec.check("QA3-DEF001-06", "Defect", 5, "DEF-001", "Carried block accessible by ID and prior revisions archived in history", "200 and history length >= 2", gst == 200 && hst == 200 && arr(&hist).len().max(arr(&hist["revisions"]).len()) >= 2,
        json!({"get":gst,"history_status":hst,"history_entries":arr(&hist).len().max(arr(&hist["revisions"]).len())}), t);
    // Issue decision retention.
    let issue_after = issue.as_ref().map(|i| arr(&after["issues"]).into_iter().find(|x| x["id"] == i["id"]));
    let retained = match &issue_after { Some(Some(x)) => x["status"] == "ACCEPTED_RISK" || x["review_status"] == "ACCEPTED_RISK" , _ => false };
    rec.rec("QA3-DEF001-07", "Defect", 5, "DEF-001", "Engineer functional-issue decision recorded before reconfirmation is retained or explicitly superseded", "Reconfirm after an ACCEPTED_RISK functional issue review; inspect issue state", "Prior decision visible (or explicit re-review prompt with history)",
        json!({"review_before":issue_review,"issue_after":issue_after,"db_issue_reviews":sql_rows(db, &format!("SELECT selection_id,id,status FROM functional_issue_reviews WHERE project_id='{}'", a.p)).await,"current_selection":after["selection"]["id"]}),
        if issue.is_none() { "NOT_RUN" } else if retained { "PASS" } else { "FAIL" }, t,
        "functional_issue_reviews is selection-scoped and is not included in the remediation's carry-forward UPDATE list (code inspection: comparison/service.rs).");
    // Frozen functional baseline remains immutable.
    let (bst, base) = a.call("GET", "functional-architecture/baseline", Value::Null).await;
    rec.rec("QA3-DEF001-08", "Defect", 5, "DEF-001", "Previous functional baseline stays frozen (stale) after reconfirmation", "GET functional baseline after reconfirm", "Old baseline not CURRENT for new selection; snapshot unchanged",
        json!({"status":bst,"baseline_status":base["status"],"baseline_id":base["id"],"baselines":arr(&after["baselines"]).iter().map(|b| json!([b["id"],b["status"],b["selection_id"]])).collect::<Vec<_>>()}), "INFO", t, "Informational; see QA3-DEF001-10 for power side.");

    // Reapprove functional baseline -> power plan rebound.
    let t = Instant::now();
    let p_mid = pw(&a).await;
    approve_functional_records(&a).await;
    let (fst, fb2) = approve_functional_baseline(&a).await;
    let p_after = pw(&a).await;
    let rec_ids = |w: &Value| -> Vec<String> { ids(&w["records"]) };
    rec.check("QA3-DEF001-09", "Defect", 6, "DEF-001", "After functional reapproval the editable power plan is rebound with the same records", "power architecture present; identical record IDs; DRAFT status", fst == 200 && rec_ids(&p_after) == rec_ids(&p_before) && !rec_ids(&p_after).is_empty(),
        json!({"functional_approve":fst,"fb2":fb2["id"],"power_before":{"arch":p_before["architecture"]["id"],"fb":p_before["architecture"]["functional_baseline_id"],"status":p_before["architecture"]["status"],"records":rec_ids(&p_before).len()},
            "power_between":{"arch":p_mid["architecture"]["id"],"records":rec_ids(&p_mid).len()},
            "power_after":{"arch":p_after["architecture"]["id"],"fb":p_after["architecture"]["functional_baseline_id"],"status":p_after["architecture"]["status"],"records":rec_ids(&p_after).len()}}), t);
    let baselines = arr(&p_after["baselines"]);
    rec.check("QA3-DEF001-10", "Defect", 6, "DEF-001", "Frozen power baseline is not reused as current after rebinding", "old PBASE not CURRENT/APPROVED-current", baselines.iter().all(|b| b["status"] != "CURRENT" && b["status"] != "APPROVED") || baselines.is_empty(),
        json!({"baselines":baselines.iter().map(|b| json!([b["id"],b["status"]])).collect::<Vec<_>>(),"calculation_current":p_after["calculation"]["fingerprint"] == p_after["fingerprint"]}), t);
    let v = power_validate(&a).await;
    accept_critical(&a, &v["issues"]).await;
    power_validate(&a).await;
    let (pst2, pb2) = power_approve(&a, "QA3 re-approval of retained power plan").await;
    rec.check("QA3-DEF001-11", "Defect", 6, "DEF-001", "Retained power plan can be recalculated, validated and re-approved", "200", pst2 == 200, json!({"status":pst2,"body":pb2}), t);

    // Different revision of the same architecture must not inherit.
    let t = Instant::now();
    let d = a.get(&format!("system-architectures/{}", m.arch_a)).await;
    let arch = if d.get("architecture").is_some() { d["architecture"].clone() } else { d.clone() };
    let rev = arch["revision"].clone();
    let caps: Vec<Value> = arr(&arch["capabilities"]).iter().map(|c| json!({"kind":c["kind"],"name":c["name"],"description":c["description"],"requirement_ids":c["requirement_ids"],"evidence_ids":[],"assumptions":c["assumptions"],"limitations":c["limitations"]})).collect();
    let input = json!({"name":arch["name"],"description":"QA3 revised description (revision bump)","architecture_type":arch["architecture_type"],"reference_ids":arch["reference_ids"],"capabilities":caps,"assumptions":arch["assumptions"],"limitations":arch["limitations"]});
    let (pst3, pv) = a.call("PATCH", &format!("system-architectures/{}", m.arch_a), json!({"input":input,"expected_revision":rev,"status":"UNDER_REVIEW"})).await;
    let fresh = { let d = a.get(&format!("system-architectures/{}", m.arch_a)).await; if d.get("architecture").is_some() { d["architecture"].clone() } else { d } };
    let (cmp2, ev2) = comparison(&a, &[m.arch_a.clone(), m.arch_b.clone()]).await;
    let gaps = mandatory_gaps(&a, &cmp2, &m.arch_a).await;
    let (sst, sv) = select(&a, &m.arch_a, &cmp2, &ev2, gaps).await;
    let w_rev = fw(&a).await;
    rec.check("QA3-DEF001-12", "Defect", 5, "DEF-001", "Selecting a different revision of the architecture does not silently inherit the graph", "0 blocks in new selection workspace", pst3 == 200 && sst == 200 && arr(&w_rev["blocks"]).is_empty(),
        json!({"patch_status":pst3,"patch":pv,"revision_before":rev,"revision_after":fresh["revision"],"select_status":sst,"select":sv,"after":counts(&w_rev)}), t);

    // Different architecture must not inherit.
    let t = Instant::now();
    let (sst, sv) = reselect(&a, &m.arch_b, &cmp2).await;
    let w_b = fw(&a).await;
    rec.check("QA3-DEF001-13", "Defect", 5, "DEF-001", "Selecting a different architecture does not inherit unrelated engineering records", "0 blocks, 0 interfaces", sst == 200 && arr(&w_b["blocks"]).is_empty() && arr(&w_b["interfaces"]).is_empty(), json!({"status":sst,"body":sv,"after":counts(&w_b)}), t);
    let fk = fk_check(db).await;
    let orphans = sql_rows(db, &format!("SELECT b.id, b.selection_id, b.status FROM functional_blocks b WHERE b.project_id='{}' AND b.deleted_at IS NULL", a.p)).await;
    rec.check("QA3-DEF001-14", "Defect", 5, "DEF-001", "No foreign-key violations after reconfirm/reselection sequence", "PRAGMA foreign_key_check empty", fk["violations"] == json!(0), json!({"fk":fk,"block_rows":orphans}), t);

    // Persistence across restart: reopen the database file with a new store + router.
    let t = Instant::now();
    let env2 = Env::open(db, env.rec.clone()).await;
    let a2 = env2.api(&a.p, "DEF-001-restart");
    let w_r = fw(&a2).await;
    let c_r = a2.get("comparison-workspace").await;
    rec.check("QA3-DEF001-15", "Defect", 5, "DEF-001", "State persists across a backend restart (new pool on the same SQLite file)", "same selection and counts", w_r["selection"]["id"] == w_b["selection"]["id"] && counts(&w_r) == counts(&w_b),
        json!({"selection":w_r["selection"]["id"],"selections":arr(&c_r["workspace"]["selections"]).len(),"counts":counts(&w_r)}), t);

    // A -> B -> A: returning to an earlier architecture (not the immediately previous selection).
    let t = Instant::now();
    let (sst, _) = reselect(&a2, &m.arch_a, &cmp2).await;
    let w_aba = fw(&a2).await;
    rec.rec("QA3-DEF001-16", "Defect", 5, "DEF-001", "Returning to architecture A after selecting B (A->B->A)", "Reselect A after B", "Documented behaviour: not the immediately previous selection, so no carry-forward",
        json!({"status":sst,"after":counts(&w_aba)}), "INFO", t, "Claim scope is 'immediately previous architecture'; prior A graph remains only in history/frozen baselines.");
}

pub async fn def001_double(env: &Env) {
    // Reconfirm the same architecture twice before functional reapproval; is the power plan still rebound?
    let t = Instant::now();
    let mut m = setup_m5(env, "QA3 DEF-001b — double reconfirmation", "DEF-001b").await;
    build_functional(&mut m).await;
    let a = m.a.clone();
    approve_functional_records(&a).await;
    approve_functional_baseline(&a).await;
    a.ok("POST", "power-architecture", json!({"name":"QA3 power plan","description":"Synthetic","warning_margin_percent":20.0})).await;
    seed_power(&a, &m.blocks[0], true, false).await;
    let before = pw(&a).await;
    let (s1, _) = reselect(&a, &m.arch_a, &m.cmp).await;
    let (s2, _) = reselect(&a, &m.arch_a, &m.cmp).await;
    let w = fw(&a).await;
    approve_functional_records(&a).await;
    let (fst, _) = approve_functional_baseline(&a).await;
    let after = pw(&a).await;
    let same = ids(&before["records"]) == ids(&after["records"]) && !ids(&after["records"]).is_empty();
    env.rec.check("QA3-DEF001-17", "Defect", 6, "DEF-001", "Two consecutive same-architecture reconfirmations before functional reapproval still retain the power plan", "same power record IDs after reapproval", s1 == 200 && s2 == 200 && fst == 200 && same,
        json!({"reselect":[s1,s2],"functional_counts":counts(&w),"functional_approve":fst,"power_before":ids(&before["records"]).len(),"power_after":ids(&after["records"]).len(),"power_arch_after":after["architecture"]}), t);
}

pub async fn def002(env: &Env) {
    let rec = &env.rec;
    let t = Instant::now();
    let m = setup_m5(env, "QA3 DEF-002 — research fingerprint scope", "DEF-002").await;
    let a = &m.a;
    let fp = |w: &Value| w["workspace"]["fingerprint"].clone();
    let c0 = a.get("comparison-workspace").await;
    let f0 = fw(a).await;
    // Unrelated manufacturer source through the real import pipeline.
    import_source(env, a, &m.reqs[..1], "https://www.ti.com/qa3-unrelated-motor-note.html", "ev-unrelated", false).await;
    let c1 = a.get("comparison-workspace").await;
    let f1 = fw(a).await;
    rec.check("QA3-DEF002-01", "Defect", 3, "DEF-002", "Importing an unrelated manufacturer source leaves the architecture selection current", "fingerprint unchanged; selection_current=true", fp(&c0) == fp(&c1) && f1["selection_current"] == json!(true),
        json!({"fingerprint_before":fp(&c0),"fingerprint_after":fp(&c1),"selection_current_before":f0["selection_current"],"after":f1["selection_current"]}), t);
    let t = Instant::now();
    approve_research(a).await; // approves the unrelated source and its unlinked evidence
    let c2 = a.get("comparison-workspace").await;
    let f2 = fw(a).await;
    rec.check("QA3-DEF002-02", "Defect", 3, "DEF-002", "Approving the unrelated source/evidence does not invalidate the selection", "fingerprint unchanged", fp(&c0) == fp(&c2) && f2["selection_current"] == json!(true), json!({"after":fp(&c2),"selection_current":f2["selection_current"]}), t);
    // Determinism.
    let t = Instant::now();
    let c3 = a.get("comparison-workspace").await;
    rec.check("QA3-DEF002-03", "Defect", 4, "DEF-002", "Comparison fingerprint is deterministic across repeated reads", "identical", fp(&c2) == fp(&c3), json!({"a":fp(&c2),"b":fp(&c3)}), t);
    // Relevant capability-linked evidence change invalidates.
    let t = Instant::now();
    let rw = a.get("research").await;
    let linked = arr(&rw["evidence"]).into_iter().find(|e| arr(&e["requirement_links"]).iter().any(|l| l["requirement_id"] == json!(m.reqs[0])) && e["claim_type"] != "CONTEXT").unwrap();
    let (st, _) = a.call("POST", &format!("evidence/{}/reject", s(&linked["id"])), json!({"expected_revision":linked["revision"]})).await;
    let c4 = a.get("comparison-workspace").await;
    let f4 = fw(a).await;
    rec.check("QA3-DEF002-04", "Defect", 4, "DEF-002", "Rejecting capability-linked evidence invalidates the selection", "fingerprint changes; selection_current=false", st == 200 && fp(&c4) != fp(&c3) && f4["selection_current"] == json!(false), json!({"status":st,"after":fp(&c4),"selection_current":f4["selection_current"]}), t);
    // Risk change on candidate architecture invalidates too.
    let t = Instant::now();
    let (rs, rv) = reselect(a, &m.arch_a, &m.cmp).await;
    let c5 = a.get("comparison-workspace").await;
    let (st, v) = a.call("POST", &format!("system-architectures/{}/risks", m.arch_a), json!({"category":"RF","description":"QA3 risk: antenna detuning by enclosure is unverified","likelihood":3,"impact":3,"mitigation":"Evaluate with prototype","evidence_ids":[]})).await;
    let c6 = a.get("comparison-workspace").await;
    let f6 = fw(a).await;
    rec.rec("QA3-DEF002-05", "Defect", 4, "DEF-002", "Adding a risk to the selected candidate requires downstream review", "Reselect; add risk via API; inspect fingerprint/selection_current", "fingerprint changes; selection_current=false",
        json!({"reselect":rs,"reselect_body":rv,"risk_status":st,"risk_body":v,"before":fp(&c5),"after":fp(&c6),"selection_current":f6["selection_current"]}),
        if st != 200 && st != 201 { "BLOCKED" } else if fp(&c5) != fp(&c6) && f6["selection_current"] == json!(false) { "PASS" } else { "FAIL" }, t, "BLOCKED only if the risk payload contract differs from QA3's assumption.");
}

pub async fn def005(env: &Env) {
    let rec = &env.rec;
    let t = Instant::now();
    let a = project(env, "QA3 DEF-005 — mandatory capability gaps", "DEF-005").await;
    let reqs = requirements(&a, &BLE_REQUIREMENTS[..]).await;
    let full: Vec<Value> = vec![capability("BLE", "BLE + antenna", vec![reqs[0].clone(), reqs[7].clone()], vec![]), capability("SENSORS", "Sensors", vec![reqs[1].clone(), reqs[2].clone()], vec![]), capability("BATTERY", "Cell", vec![reqs[3].clone()], vec![]), capability("CHARGING", "Charger", vec![reqs[4].clone()], vec![]), capability("POWER", "Low power", vec![reqs[5].clone()], vec![]), capability("DEBUG", "SWD", vec![reqs[6].clone()], vec![])];
    let a_full = architecture(&a, "QA3 full coverage", full.clone(), vec![]).await;
    let mut one_gap = full.clone(); one_gap.pop();
    let a_gap = architecture(&a, "QA3 missing debug", one_gap.clone(), vec![]).await;
    let mut two_gap = one_gap.clone(); two_gap.remove(1);
    let a_gap2 = architecture(&a, "QA3 missing debug and sensors", two_gap, vec![]).await;
    let (cmp, eval) = comparison(&a, &[a_full.clone(), a_gap.clone(), a_gap2.clone()]).await;
    let d = a.get(&format!("comparisons/{cmp}")).await;
    let g_full = mandatory_gaps(&a, &cmp, &a_full).await;
    let g1 = mandatory_gaps(&a, &cmp, &a_gap).await;
    let g2 = mandatory_gaps(&a, &cmp, &a_gap2).await;
    let text = d.to_string();
    rec.check("QA3-DEF005-01", "Defect", 4, "DEF-005", "Missing mandatory capability is reported per requirement in comparison results", "gap list: full=[], one=[debug], two=[debug,sensors x2]", g_full.is_empty() && g1 == vec![reqs[6].clone()] && g2.len() == 3 && text.contains("MISSING MANDATORY CAPABILITY"),
        json!({"full":g_full,"one_gap":g1,"two_gaps":g2,"unresolved_mentions_missing":text.matches("MISSING MANDATORY CAPABILITY").count()}), t);
    // Eligibility comparison
    let elig = |id: &str| -> Value { let mut out = Value::Null; fn find(v: &Value, id: &str, out: &mut Value) { match v { Value::Object(m) => { if m.get("architecture_id") == Some(&json!(id)) && m.contains_key("eligibility") { *out = m["eligibility"].clone(); } for x in m.values() { find(x, id, out) } } Value::Array(a) => for x in a { find(x, id, out) }, _ => {} } } find(&d, id, &mut out); out };
    rec.rec("QA3-DEF005-02", "Defect", 4, "DEF-005", "Eligibility of full-coverage vs mandatory-gap candidates", "Compare eligibility fields", "A mandatory gap is distinguishable from full coverage (distinct flag or eligibility)",
        json!({"full":elig(&a_full),"one_gap":elig(&a_gap),"two_gaps":elig(&a_gap2)}), if elig(&a_full) != elig(&a_gap) || !g1.is_empty() { "PASS" } else { "FAIL" }, t, "Distinguishable via per-requirement missing_capability + unresolved text even if eligibility label is equal.");
    let t = Instant::now();
    let (s0, v0) = select(&a, &a_gap2, &cmp, &eval, vec![]).await;
    let (s1, v1) = select(&a, &a_gap2, &cmp, &eval, vec![g2[0].clone()]).await;
    rec.check("QA3-DEF005-03", "Defect", 4, "DEF-005", "Generic acknowledgment alone cannot select a candidate with mandatory gaps; partial per-gap acknowledgment also rejected", "400 then 400 naming the remaining requirement", s0 == 400 && s1 == 400, json!({"generic":[s0,v0],"partial":[s1,v1]}), t);
    let t = Instant::now();
    let (s2, v2) = select(&a, &a_gap2, &cmp, &eval, g2.clone()).await;
    let w = a.get("comparison-workspace").await;
    let sel = arr(&w["workspace"]["selections"]).last().cloned().unwrap_or(Value::Null);
    rec.check("QA3-DEF005-04", "Defect", 4, "DEF-005", "Each gap acknowledged individually allows selection and preserves rationale", "200; rationale and acknowledged IDs persisted", s2 == 200 && sel.to_string().contains("QA3 engineer selection"),
        json!({"status":s2,"body":v2,"selection":sel}), t);
    let t = Instant::now();
    let cov = a.get(&format!("system-architectures/{a_gap}/coverage")).await;
    let unsupported_shown_verified = cov.to_string().contains("\"VERIFIED\"");
    rec.check("QA3-DEF005-05", "Defect", 4, "DEF-005", "Unmapped mandatory capability is not presented as verified/supported", "no VERIFIED/SUPPORTED for the gap", !unsupported_shown_verified, json!({"coverage":cov}), t);
}

pub async fn def010(env: &Env) {
    let rec = &env.rec;
    let t = Instant::now();
    let mut m = setup_m5(env, "QA3 DEF-010 — critical power issues", "DEF-010").await;
    build_functional(&mut m).await;
    let a = m.a.clone();
    approve_functional_records(&a).await;
    approve_functional_baseline(&a).await;
    a.ok("POST", "power-architecture", json!({"name":"QA3 power","description":"Synthetic","warning_margin_percent":20.0})).await;
    let ids_ = seed_power(&a, &m.blocks[0], true, false).await;
    let v = power_validate(&a).await;
    let crit0: Vec<Value> = arr(&v["issues"]).into_iter().filter(|i| i["severity"] == "CRITICAL").collect();
    let (s0, b0) = power_approve(&a, "QA3 approval with no critical issues").await;
    rec.rec("QA3-DEF010-01", "Defect", 6, "DEF-010", "No critical issues: approval allowed", "Validate complete synthetic topology; approve", "200 when no CRITICAL issues", json!({"critical":crit0.len(),"status":s0,"body":b0}),
        if crit0.is_empty() { if s0 == 200 { "PASS" } else { "FAIL" } } else { "INFO" }, t, "");
    // Remove scenario -> critical issue.
    let t = Instant::now();
    let w = pw(&a).await;
    let sc = arr(&w["records"]).into_iter().find(|r| r["entity"]["kind"] == "SCENARIO").unwrap();
    a.ok("POST", &format!("power-records/{}/review", s(&sc["id"])), json!({"expected_revision":sc["revision"],"status":"REJECTED","rationale":"QA3: remove scenario to create critical issue"})).await;
    let v = power_validate(&a).await;
    let crit: Vec<Value> = arr(&v["issues"]).into_iter().filter(|i| i["severity"] == "CRITICAL").collect();
    let (s1, b1) = power_approve(&a, "QA3 generic acknowledgment only").await;
    rec.check("QA3-DEF010-02", "Defect", 6, "DEF-010", "Open CRITICAL issue with generic acknowledgment only is refused", "400", !crit.is_empty() && s1 == 400, json!({"critical":crit.iter().map(|i| json!([i["id"],i["category"],i["status"]])).collect::<Vec<_>>(),"status":s1,"body":b1}), t);
    let t = Instant::now();
    if crit.len() > 1 {
        let first = &crit[0];
        a.call("POST", &format!("power-architecture/issues/{}/review", enc(&s(&first["id"]))), json!({"status":"ACCEPTED_RISK","rationale":"QA3 accept only the first critical issue"})).await;
        power_validate(&a).await;
        let (s2, b2) = power_approve(&a, "QA3 partial decisions").await;
        rec.check("QA3-DEF010-03", "Defect", 6, "DEF-010", "Accepting only some critical issues is insufficient", "400", s2 == 400, json!({"status":s2,"body":b2}), t);
    } else {
        rec.rec("QA3-DEF010-03", "Defect", 6, "DEF-010", "Accepting only some critical issues is insufficient", "", "400", json!({"critical":crit.len()}), "NOT_APPLICABLE", t, "Only one critical issue produced by this topology");
    }
    let t = Instant::now();
    let (ers, erb) = a.call("POST", &format!("power-architecture/issues/{}/review", enc(&s(&crit[0]["id"]))), json!({"status":"ACCEPTED_RISK","rationale":""})).await;
    rec.check("QA3-DEF010-04", "Defect", 6, "DEF-010", "Risk acceptance without rationale is rejected", "400", ers == 400, json!({"status":ers,"body":erb}), t);
    let t = Instant::now();
    let n = accept_critical(&a, &json!(crit)).await;
    let (s3, b3) = power_approve(&a, "QA3 approve before recalculation").await;
    power_validate(&a).await;
    let (s4, b4) = power_approve(&a, "QA3 specific decisions recorded, recalculated").await;
    rec.check("QA3-DEF010-05", "Defect", 6, "DEF-010", "Specific per-issue decisions then recalculation allow approval; approval before recalculation is refused", "first 400/409, then 200", n == crit.len() && s3 != 200 && s4 == 200,
        json!({"accepted":n,"before_recalc":[s3,b3],"after_recalc":[s4,b4]}), t);
    let t = Instant::now();
    let base = a.get("power-architecture/baseline").await;
    let frozen_issue_states: Vec<Value> = { let mut out = vec![]; fn f(v: &Value, out: &mut Vec<Value>) { match v { Value::Object(m) => { if m.get("severity") == Some(&json!("CRITICAL")) { out.push(json!([m.get("id"), m.get("status")])); } for x in m.values() { f(x, out) } } Value::Array(a) => for x in a { f(x, out) }, _ => {} } } f(&base, &mut out); out };
    rec.check("QA3-DEF010-06", "Defect", 6, "DEF-010", "Baseline snapshot records each critical issue decision", "critical issues frozen as ACCEPTED_RISK", !frozen_issue_states.is_empty() && frozen_issue_states.iter().all(|x| x[1] == "ACCEPTED_RISK"), json!({"frozen":frozen_issue_states}), t);
    // Stale acceptance: re-add a scenario whose duty is 40% -> the SAME deterministic DUTY_CYCLE issue ID
    // recurs for a materially different cause. Does the old acceptance silently re-attach?
    let t = Instant::now();
    let tpl = pw(&a).await["templates"].clone();
    let w = pw(&a).await;
    let load = arr(&w["records"]).into_iter().find(|r| r["entity"]["kind"] == "LOAD").unwrap();
    let mode = arr(&w["records"]).into_iter().find(|r| r["entity"]["kind"] == "MODE").unwrap();
    let stage0 = arr(&w["records"]).into_iter().find(|r| r["entity"]["kind"] == "STAGE").unwrap();
    let path0 = arr(&w["records"]).into_iter().find(|r| r["entity"]["kind"] == "PATH").unwrap();
    let mut sc2 = tpl["SCENARIO"].clone();
    sc2["assignments"] = json!([{"load_id":load["id"],"mode_id":mode["id"]}]); sc2["active_stage_ids"] = json!([stage0["id"]]); sc2["active_path_ids"] = json!([path0["id"]]);
    sc2["duty_percent"] = json!(40.0); sc2["peak_policy"] = json!("SIMULTANEOUS"); sc2["concurrency_reason"] = json!("QA3 partial-duty scenario");
    let sc2 = add_power(&a, "SCENARIO", sc2, "QA3 40% duty scenario").await;
    let r = arr(&pw(&a).await["records"]).into_iter().find(|r| r["id"] == json!(sc2)).unwrap();
    a.ok("POST", &format!("power-records/{sc2}/review"), json!({"status":"APPROVED","expected_revision":r["revision"],"rationale":"QA3 review"})).await;
    let v = power_validate(&a).await;
    let duty: Vec<Value> = arr(&v["issues"]).into_iter().filter(|i| i["category"] == "DUTY_CYCLE").collect();
    let (s_st, b_st) = power_approve(&a, "QA3 approval relying on earlier acceptance").await;
    rec.rec("QA3-DEF010-10", "Defect", 6, "DEF-010", "Stale acceptance: earlier ACCEPTED_RISK re-attaches when the same issue ID recurs for a different cause", "Accept DUTY_CYCLE (no scenario); add 40% scenario; validate; approve without new decision", "Issue returns to OPEN (or requires re-review) because its cause changed",
        json!({"duty_issues":duty.iter().map(|i| json!([i["id"],i["status"],i["rationale"]])).collect::<Vec<_>>(),"approve_status":s_st,"approve_body":b_st}),
        if duty.iter().any(|i| i["status"] == "ACCEPTED_RISK") && s_st == 200 { "FAIL" } else if duty.is_empty() { "NOT_RUN" } else { "PASS" }, t,
        "power_issue_reviews are keyed by deterministic issue ID (category:target:description) per power architecture, with no input fingerprint.");
    // New critical issue after topology change.
    let t = Instant::now();
    let w = pw(&a).await;
    let stage = arr(&w["records"]).into_iter().find(|r| r["entity"]["kind"] == "STAGE").unwrap();
    a.ok("POST", &format!("power-records/{}/review", s(&stage["id"])), json!({"expected_revision":stage["revision"],"status":"REJECTED","rationale":"QA3: break the conversion path"})).await;
    let v = power_validate(&a).await;
    let crit2: Vec<Value> = arr(&v["issues"]).into_iter().filter(|i| i["severity"] == "CRITICAL").collect();
    let (s5, b5) = power_approve(&a, "QA3 approval after topology changed").await;
    rec.check("QA3-DEF010-07", "Defect", 6, "DEF-010", "New critical issue after topology change needs its own decision", "400", s5 == 400, json!({"critical_now":crit2.iter().map(|i| json!([i["id"],i["category"],i["status"]])).collect::<Vec<_>>(),"status":s5,"body":b5}), t);
    // Invalid topology: reject the only LOAD -> INVALID_MISSING_TOPOLOGY; accept every critical issue; approval must still be refused.
    let t = Instant::now();
    let w = pw(&a).await;
    let ld = arr(&w["records"]).into_iter().find(|r| r["entity"]["kind"] == "LOAD").unwrap();
    a.ok("POST", &format!("power-records/{}/review", s(&ld["id"])), json!({"expected_revision":ld["revision"],"status":"REJECTED","rationale":"QA3: remove load to make topology invalid"})).await;
    let v = power_validate(&a).await;
    let inv: Vec<Value> = arr(&v["issues"]).into_iter().filter(|i| s(&i["category"]).starts_with("INVALID_")).collect();
    let mut res = vec![];
    for i in arr(&v["issues"]).iter().filter(|i| i["severity"] == "CRITICAL") { let (st, _) = a.call("POST", &format!("power-architecture/issues/{}/review", enc(&s(&i["id"]))), json!({"status":"ACCEPTED_RISK","rationale":"QA3 attempt to waive including invalid topology"})).await; res.push(json!([i["id"],st])); }
    power_validate(&a).await;
    let (s6, b6) = power_approve(&a, "QA3 approval with waived invalid topology").await;
    rec.rec("QA3-DEF010-08", "Defect", 6, "DEF-010", "Invalid topology cannot become approvable through a waiver", "Reject LOAD; ACCEPTED_RISK all critical issues; approve", "Approval refused",
        json!({"invalid":inv.iter().map(|i| json!([i["id"],i["category"]])).collect::<Vec<_>>(),"waiver_attempts":res,"approve":[s6,b6],"seeded":ids_.len()}),
        if inv.is_empty() { "NOT_RUN" } else if s6 == 400 { "PASS" } else { "FAIL" }, t, "Waiver review itself is accepted (200); the guard is enforced at approval.");
    let (hst, hist) = a.call("GET", &format!("power-records/{}/history", s(&stage["id"])), Value::Null).await;
    rec.check("QA3-DEF010-09", "Defect", 6, "DEF-010", "Power record audit history retained", "history >= 2 entries", hst == 200 && arr(&hist).len().max(arr(&hist["revisions"]).len()) >= 2, json!({"status":hst,"entries":arr(&hist).len().max(arr(&hist["revisions"]).len())}), t);
}

pub async fn def011(env: &Env) {
    let rec = &env.rec;
    let t = Instant::now();
    let mut m = setup_m5(env, "QA3 DEF-011 — interface parameter provenance", "DEF-011").await;
    build_functional(&mut m).await;
    let a = m.a.clone();
    let ev = m.evidence.first().cloned().unwrap_or_default();
    let mk = |tgt: usize, name: &str, value: Value, unit: Value, evidence: Vec<String>| json!({"source_block_id":m.blocks[0],"target_block_id":m.blocks[tgt],"interface_type":"OTHER","direction":"BIDIRECTIONAL","description":format!("QA3 probe {name}"),"parameters":[{"name":name,"value":value,"unit":unit,"evidence_ids":evidence}],"evidence_ids":[],"assumptions":[]});
    let (s_sup, v_sup) = a.call("POST", "functional-interfaces", mk(3, "Bus voltage (evidence-cited)", json!("3.3"), json!("V"), vec![ev.clone()])).await;
    let (s_unk, _) = a.call("POST", "functional-interfaces", mk(4, "Pull-up value", Value::Null, Value::Null, vec![])).await;
    let (s_bad, v_bad) = a.call("POST", "functional-interfaces", mk(5, "Invalid evidence ref", json!("100"), json!("kHz"), vec!["EVID-999".into()])).await;
    let mut neg = mk(5, "", json!("x"), json!("??"), vec![]); neg["source_block_id"] = json!(m.blocks[1]);
    let (s_neg, v_neg) = a.call("POST", "functional-interfaces", neg).await;
    approve_functional_records(&a).await;
    a.ok("POST", "functional-architecture/validate", Value::Null).await;
    let w = fw(&a).await;
    let issues: Vec<Value> = arr(&w["issues"]).into_iter().filter(|i| i["category"] == "UNVERIFIED_INTERFACE_PARAMETER").collect();
    let swd = arr(&w["interfaces"]).into_iter().find(|i| i["interface_type"] == "SWD").unwrap();
    let swd_flag = issues.iter().any(|i| i["description"].as_str().unwrap_or("").contains(&s(&swd["id"])));
    rec.check("QA3-DEF011-01", "Defect", 5, "DEF-011", "SWD clock entered without evidence produces UNVERIFIED_INTERFACE_PARAMETER even after approval", "issue present and interface APPROVED", swd_flag && swd["status"] == "APPROVED",
        json!({"swd":[swd["id"],swd["status"]],"issues":issues.iter().map(|i| json!([i["id"],i["severity"],i["description"]])).collect::<Vec<_>>()}), t);
    let sup_id = s(&v_sup["id"]);
    let sup_flag = issues.iter().any(|i| i["description"].as_str().unwrap_or("").contains(&format!("{sup_id} /")));
    rec.check("QA3-DEF011-02", "Defect", 5, "DEF-011", "Evidence-cited parameter is not flagged unverified-for-provenance", "no issue for evidence-cited parameter", s_sup == 200 && !sup_flag, json!({"status":s_sup,"id":sup_id,"flagged":sup_flag}), t);
    rec.check("QA3-DEF011-03", "Defect", 5, "DEF-011", "Unknown (null) parameter accepted without fabricated value", "200", s_unk == 200, json!({"status":s_unk}), t);
    rec.check("QA3-DEF011-04", "Defect", 5, "DEF-011", "Parameter citing non-existent evidence is rejected", "400", s_bad == 400, json!({"status":s_bad,"body":v_bad}), t);
    rec.rec("QA3-DEF011-05", "Defect", 5, "DEF-011", "Invalid parameter (empty name, non-numeric value) handling", "POST interface with empty name/value 'x'", "Rejected or flagged", json!({"status":s_neg,"body":v_neg}), if s_neg == 400 { "PASS" } else { "FAIL" }, t, "");
    let text = w.to_string();
    rec.check("QA3-DEF011-06", "Defect", 5, "DEF-011", "Human approval is not presented as electrical verification", "issue text says NOT VERIFIED", text.contains("NOT VERIFIED"), json!({"contains_not_verified":text.contains("NOT VERIFIED")}), t);
    // AI-generated interface value via functional decomposition generate (mock not configured for this schema -> record outcome)
    let (gs, gv) = a.call("POST", "functional-blocks/generate", json!({})).await;
    rec.rec("QA3-DEF011-07", "Defect", 5, "DEF-011", "AI-generated numerical interface value path", "POST functional-blocks/generate with QA3 mock", "AI values flagged as unverified", json!({"status":gs,"body":gv}), "BLOCKED", t,
        "QA3 in-process mock does not implement the functional-decomposition schema; repository test 'functional.rs mode 9' covers AI value '3.3'. Not independently executed.");
}
