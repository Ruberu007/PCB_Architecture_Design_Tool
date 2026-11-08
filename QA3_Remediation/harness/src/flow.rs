//! Reusable QA3 workflow builders. Requirements are engineer-entered statements of the QA3 brief;
//! no battery capacity, sensor accuracy, runtime, PCB size, RF range or charging current is invented.
use crate::infra::*;
use serde_json::{Value, json};

pub fn arr(v: &Value) -> Vec<Value> { v.as_array().cloned().unwrap_or_default() }
pub fn s(v: &Value) -> String { v.as_str().unwrap_or("").to_string() }

pub async fn project(env: &Env, name: &str, scenario: &str) -> Api {
    let a = env.api("", scenario);
    let (st, p) = a.call("POST", "/api/projects", json!({"name":name,"description":"Disposable QA3 project in an isolated database. SYNTHETIC software-test data; not production hardware.","natural_language_requirements":BLE_INPUT})).await;
    assert!(st == 201 || st == 200, "{st} {p}");
    env.api(p["id"].as_str().unwrap(), scenario)
}

pub const BLE_REQUIREMENTS: [(&str, &str, &str); 8] = [
    ("BLE", "Bluetooth Low Energy communication", "Communicate over Bluetooth Low Energy. No range or throughput specified."),
    ("SENSOR", "Temperature sensing", "Measure ambient temperature. No accuracy, resolution or range specified."),
    ("SENSOR", "Humidity sensing", "Measure relative humidity. No accuracy, resolution or range specified."),
    ("BATTERY", "Single-cell rechargeable Li-ion battery", "Operate from a single-cell rechargeable Li-ion battery. Capacity and runtime not specified."),
    ("CHARGING", "USB-C charging", "Charge through a USB-C connector. Charging current not specified."),
    ("POWER", "Low-power operation", "Support low-power operation. No current or duty-cycle limit specified."),
    ("FIRMWARE", "Programming/debug interface", "Provide a programming/debug interface. Interface type not specified."),
    ("RF", "Suitable antenna implementation", "Provide a suitable BLE antenna implementation. Antenna type and gain not specified."),
];

pub async fn requirements(a: &Api, items: &[(&str, &str, &str)]) -> Vec<String> {
    let mut ids = vec![];
    for (cat, title, desc) in items {
        let w = a.ok("POST", "requirements", json!({"content":{"category":cat,"title":title,"description":desc,"requirement_type":"TEXT","target":{"kind":"TEXT","value":title},"unit":null,"tolerance":null,"minimum":null,"maximum":null,"priority":"MANDATORY"}})).await;
        let r = arr(&w["requirements"]).last().cloned().unwrap();
        ids.push(s(&r["id"]));
    }
    let w = a.get("requirements").await;
    for r in arr(&w["requirements"]) {
        if ids.contains(&s(&r["id"])) && r["review_status"] != "APPROVED" {
            a.ok("POST", &format!("requirements/{}/approve", s(&r["id"])), json!({"expected_revision":r["revision"]})).await;
        }
    }
    ids
}

pub async fn wait_research(a: &Api) -> Value {
    for _ in 0..400 {
        let w = a.get("research").await;
        if !arr(&w["sessions"]).iter().any(|x| matches!(x["status"].as_str(), Some("QUEUED" | "PLANNING" | "SEARCHING" | "PROCESSING"))) { return w; }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    panic!("research did not finish");
}
/// Import a synthetic trusted-domain document through the real M3 pipeline (fetch, parse, mock AI
/// extraction, grounding validation). Optionally approves the resulting records.
pub async fn import_source(env: &Env, a: &Api, reqs: &[String], url: &str, scenario: &str, approve: bool) -> Value {
    env.set(scenario);
    let (st, v) = a.call("POST", "sources/import", json!({"requirement_ids":reqs,"urls":[url]})).await;
    assert!(st == 202 || st == 200, "{st} {v}");
    let w = wait_research(a).await;
    if approve { approve_research(a).await; }
    env.set("default");
    if approve { a.get("research").await } else { w }
}
pub async fn approve_research(a: &Api) {
    let w = a.get("research").await;
    for x in arr(&w["sources"]) {
        if x["status"] != "APPROVED" && x["status"] != "REJECTED" {
            a.call("POST", &format!("sources/{}/review", s(&x["id"])), json!({"status":"APPROVED","expected_revision":x["revision"]})).await;
        }
    }
    let w = a.get("research").await;
    for x in arr(&w["evidence"]) {
        if x["review_status"] != "APPROVED" && x["review_status"] != "REJECTED" {
            a.call("POST", &format!("evidence/{}/approve", s(&x["id"])), json!({"expected_revision":x["revision"]})).await;
        }
    }
    for x in arr(&w["architectures"]) {
        if x["status"] != "ENGINEER_APPROVED" && x["status"] != "ENGINEER_REJECTED" {
            a.call("POST", &format!("architectures/{}/approve", s(&x["id"])), json!({"expected_revision":x["revision"]})).await;
        }
    }
}

pub fn capability(kind: &str, name: &str, reqs: Vec<String>, evidence: Vec<String>) -> Value {
    json!({"kind":kind,"name":name,"description":format!("{name}; implementation under investigation"),"requirement_ids":reqs,"evidence_ids":evidence,"assumptions":[],"limitations":[]})
}
pub async fn architecture(a: &Api, name: &str, caps: Vec<Value>, refs: Vec<String>) -> String {
    let (st, v) = a.call("POST", "system-architectures", json!({"name":name,"description":"QA3 conceptual BLE sensor architecture; integration unverified","architecture_type":"ENGINEER_DEFINED","reference_ids":refs,"capabilities":caps,"assumptions":[],"limitations":[]})).await;
    assert_eq!(st, 201, "{v}");
    s(&v["id"])
}
pub async fn comparison(a: &Api, ids: &[String]) -> (String, String) {
    let v = a.ok("POST", "comparisons", json!({"name":"QA3 tradeoff comparison","architecture_ids":ids})).await;
    let cmp = s(&v["id"]);
    let e = a.ok("POST", &format!("comparisons/{cmp}/evaluate"), Value::Null).await;
    (cmp, s(&e["evaluation_id"]))
}
pub async fn select(a: &Api, arch: &str, cmp: &str, eval: &str, unverified: Vec<String>) -> (u16, Value) {
    let w = a.get("comparison-workspace").await;
    a.call("POST", &format!("system-architectures/{arch}/select"), json!({"comparison_id":cmp,"evaluation_id":eval,"expected_fingerprint":w["workspace"]["fingerprint"],"rationale":"QA3 engineer selection for software testing; feasibility not verified","acknowledged":true,"known_risks":[],"unverified_requirements":unverified})).await
}
/// Re-evaluate then select; acknowledges every mandatory gap explicitly by requirement ID.
pub async fn reselect(a: &Api, arch: &str, cmp: &str) -> (u16, Value) {
    let e = a.ok("POST", &format!("comparisons/{cmp}/evaluate"), Value::Null).await;
    let gaps = mandatory_gaps(a, cmp, arch).await;
    select(a, arch, cmp, &s(&e["evaluation_id"]), gaps).await
}
pub async fn mandatory_gaps(a: &Api, cmp: &str, arch: &str) -> Vec<String> {
    let d = a.get(&format!("comparisons/{cmp}")).await;
    let mut out = vec![];
    fn walk(v: &Value, arch: &str, out: &mut Vec<String>) {
        match v {
            Value::Object(m) => {
                if m.get("mandatory") == Some(&json!(true)) && m.get("missing_capability") == Some(&json!(true)) {
                    let owner = m.get("architecture_id").and_then(|x| x.as_str()).unwrap_or(arch);
                    if owner == arch { if let Some(r) = m.get("requirement_id").and_then(|x| x.as_str()) { if !out.contains(&r.to_string()) { out.push(r.into()); } } }
                }
                for x in m.values() { walk(x, arch, out); }
            }
            Value::Array(a) => for x in a { walk(x, arch, out) },
            _ => {}
        }
    }
    walk(&d, arch, &mut out);
    out
}

pub fn block(name: &str, category: &str, reqs: Vec<String>, evidence: Vec<String>, integration: &str, into: Option<&str>) -> Value {
    json!({"name":name,"description":format!("{name}; functional concept, no IC selected"),"category":category,"roles":["PRIMARY_FUNCTION"],"necessity":"REQUIRED","integration":integration,"integrated_into":into,"parent_block_id":null,"reason":"Allocated from approved QA3 requirement","requirement_ids":reqs,"evidence_ids":evidence,"capability_ids":[],"assumptions":["Electrical compatibility requires review"],"limitations":[]})
}
pub async fn add_block(a: &Api, b: Value) -> String { s(&a.ok("POST", "functional-blocks", b).await["id"]) }
pub async fn fw(a: &Api) -> Value { a.get("functional-workspace").await }
pub async fn approve_functional_records(a: &Api) {
    let w = fw(a).await;
    for b in arr(&w["blocks"]) { if b["status"] != "APPROVED" { a.ok("POST", &format!("functional-blocks/{}/review", s(&b["id"])), json!({"expected_revision":b["revision"],"status":"APPROVED"})).await; } }
    for (kind, path) in [("allocations", "functional-allocations"), ("dependencies", "functional-dependencies"), ("interfaces", "functional-interfaces")] {
        let w = fw(a).await;
        for x in arr(&w[kind]) { if x["status"] != "APPROVED" { a.ok("POST", &format!("{path}/{}/review", s(&x["id"])), json!({"expected_revision":x["revision"],"status":"APPROVED"})).await; } }
    }
}
pub async fn approve_functional_baseline(a: &Api) -> (u16, Value) {
    a.ok("POST", "functional-architecture/validate", Value::Null).await;
    let w = fw(a).await;
    a.call("POST", "functional-architecture/approve", json!({"expected_fingerprint":w["fingerprint"],"rationale":"QA3 functional baseline; incomplete capabilities acknowledged","acknowledged":true})).await
}

pub fn q(v: Option<f64>, unit: &str) -> Value {
    json!({"value":v,"unit":unit,"origin":"ENGINEER_ENTERED","evidence_ids":[],"rationale": if v.is_some() {"Explicit QA3 synthetic software-test value, not manufacturer data"} else {"UNKNOWN; not stated in QA3 brief"}})
}
pub fn volts(v: Option<f64>) -> Value { json!({"minimum":q(v,"V"),"nominal":q(v,"V"),"maximum":q(v,"V")}) }
pub async fn pw(a: &Api) -> Value { a.get("power-workspace").await }
pub async fn add_power(a: &Api, kind: &str, mut input: Value, name: &str) -> String {
    input["name"] = json!(name);
    s(&a.ok("POST", "power-records", json!({"entity":{"kind":kind,"input":input},"expected_revision":null,"rationale":"QA3 engineer-entered record"})).await["id"])
}
/// Seeds a power topology. With `synthetic_numbers` false, every value the brief does not state stays UNKNOWN.
pub async fn seed_power(a: &Api, load_block: &str, synthetic_numbers: bool, battery: bool) -> Vec<String> {
    let t = pw(a).await["templates"].clone();
    let n = |v: f64| if synthetic_numbers { Some(v) } else { None };
    let mut ids = vec![];
    let mut src = t["SOURCE"].clone();
    src["source_type"] = json!("USB");
    src["voltage"] = volts(n(5.0)); src["current_limit"] = q(n(0.5), "A"); src["peak_limit"] = q(n(0.5), "A"); src["power_limit"] = q(n(2.5), "W");
    let src = add_power(a, "SOURCE", src, "USB-C input (QA3)").await; ids.push(src.clone());
    let mut rail = t["RAIL"].clone();
    rail["voltage"] = volts(n(3.3)); rail["current_limit"] = q(n(0.3), "A"); rail["peak_limit"] = q(n(0.3), "A");
    let rail = add_power(a, "RAIL", rail, "3V3 system rail (QA3)").await; ids.push(rail.clone());
    let mut st = t["STAGE"].clone();
    st["input_node_id"] = json!(src); st["output_rail_id"] = json!(rail); st["conversion_type"] = json!("LDO");
    st["efficiency_model"] = json!("CONSTANT_EFFICIENCY"); st["efficiency"] = q(n(66.0), "%"); st["quiescent_current"] = q(n(0.001), "mA");
    let stage = add_power(a, "STAGE", st, "3V3 regulator (QA3)").await; ids.push(stage.clone());
    let mut load = t["LOAD"].clone();
    load["functional_block_id"] = json!(load_block); load["rail_id"] = json!(rail); load["voltage"] = volts(n(3.3));
    let load = add_power(a, "LOAD", load, "BLE SoC load (QA3)").await; ids.push(load.clone());
    let mode = add_power(a, "MODE", t["MODE"].clone(), "Active (QA3)").await; ids.push(mode.clone());
    let mut pr = t["PROFILE"].clone();
    pr["load_id"] = json!(load); pr["mode_id"] = json!(mode); pr["typical"] = q(n(10.0), "mA"); pr["maximum"] = q(n(20.0), "mA"); pr["peak"] = q(n(30.0), "mA");
    let pr = add_power(a, "PROFILE", pr, "Active profile (QA3)").await; ids.push(pr);
    let mut path = t["PATH"].clone();
    path["source_id"] = json!(src); path["condition"] = json!("USB-C connected");
    let path = add_power(a, "PATH", path, "USB path (QA3)").await; ids.push(path.clone());
    let mut sc = t["SCENARIO"].clone();
    sc["assignments"] = json!([{"load_id":load,"mode_id":mode}]); sc["active_stage_ids"] = json!([stage]); sc["active_path_ids"] = json!([path]);
    sc["duty_percent"] = json!(100.0); sc["peak_policy"] = json!("SIMULTANEOUS"); sc["concurrency_reason"] = json!("Single active load (QA3)");
    let sc = add_power(a, "SCENARIO", sc, "USB active scenario (QA3)").await; ids.push(sc);
    if battery {
        let mut b = t["BATTERY"].clone();
        b["source_id"] = json!(src); b["chemistry"] = json!("LI_ION"); b["configuration"] = json!("1S");
        b["voltage"] = volts(n(3.7)); b["rated_capacity"] = q(None, "Ah"); b["usable_fraction"] = q(None, "ratio");
        ids.push(add_power(a, "BATTERY", b, "Single-cell Li-ion (QA3; capacity UNKNOWN)").await);
    }
    for id in &ids {
        let w = pw(a).await;
        let r = arr(&w["records"]).into_iter().find(|r| r["id"] == json!(id)).unwrap();
        a.ok("POST", &format!("power-records/{id}/review"), json!({"status":"APPROVED","expected_revision":r["revision"],"rationale":"QA3 engineer review of entered record; not verified hardware"})).await;
    }
    ids
}
pub async fn power_validate(a: &Api) -> Value { a.ok("POST", "power-architecture/validate", Value::Null).await }
pub async fn power_approve(a: &Api, rationale: &str) -> (u16, Value) {
    let w = pw(a).await;
    a.call("POST", "power-architecture/approve", json!({"expected_fingerprint":w["fingerprint"],"rationale":rationale,"acknowledged":true})).await
}
pub fn enc(id: &str) -> String { id.bytes().map(|b| format!("%{b:02X}")).collect() }
pub async fn accept_critical(a: &Api, issues: &Value) -> usize {
    let mut n = 0;
    for i in arr(issues).iter().filter(|i| i["severity"] == "CRITICAL") {
        let (st, _) = a.call("POST", &format!("power-architecture/issues/{}/review", enc(&s(&i["id"]))), json!({"status":"ACCEPTED_RISK","rationale":format!("QA3 explicit acceptance of {} for planning only; no hardware verification", s(&i["id"]))})).await;
        if st == 200 { n += 1; }
    }
    n
}
