//! Explicit synthetic software inputs; these are not device or manufacturer specifications.
use pcb_domain::power::*;
use serde_json::{Value, json};
pub fn q(v: f64, u: &str) -> Value {
    json!({"value":v,"unit":u,"origin":"ASSUMED","evidence_ids":[],"rationale":"Explicit synthetic test assumption; not manufacturer data"})
}
pub fn voltage(v: f64) -> Value {
    json!({"minimum":q(v,"V"),"nominal":q(v,"V"),"maximum":q(v,"V")})
}
pub fn record(id: &str, kind: &str, fields: Value) -> Record {
    let t: Value = serde_json::from_str(include_str!("../../schema/power-templates.json")).unwrap();
    let mut input = t[kind].clone();
    for (k, v) in fields.as_object().unwrap() {
        input[k] = v.clone();
    }
    input["name"] = json!(format!("Synthetic {id}"));
    let entity: Entity = serde_json::from_value(json!({"kind":kind,"input":input})).unwrap();
    entity.validate().unwrap();
    Record {
        id: id.into(),
        architecture_id: "PWR-001".into(),
        entity: entity.clone(),
        original: entity,
        origin: ValueOrigin::Assumed,
        status: Review::Approved,
        revision: 1,
        created_at: "test".into(),
        updated_at: "test".into(),
    }
}
pub fn basic() -> Vec<Record> {
    vec![
        record(
            "SOURCE-001",
            "SOURCE",
            json!({"voltage":voltage(5.),"current_limit":q(5.,"A"),"peak_limit":q(10.,"A"),"power_limit":q(25.,"W")}),
        ),
        record(
            "RAIL-001",
            "RAIL",
            json!({"voltage":voltage(3.3),"current_limit":q(2.,"A"),"peak_limit":q(3.,"A")}),
        ),
        record(
            "STAGE-001",
            "STAGE",
            json!({"input_node_id":"SOURCE-001","output_rail_id":"RAIL-001","conversion_type":"BUCK","efficiency_model":"CONSTANT_EFFICIENCY","efficiency":q(90.,"%"),"quiescent_current":q(1.,"mA"),"shutdown_current":q(10.,"uA"),"output_current_limit":q(2.,"A")}),
        ),
        record(
            "LOAD-001",
            "LOAD",
            json!({"functional_block_id":"BLOCK-001","rail_id":"RAIL-001","voltage":voltage(3.3)}),
        ),
        record("MODE-001", "MODE", json!({"mode_type":"ACTIVE"})),
        record(
            "PROFILE-001",
            "PROFILE",
            json!({"load_id":"LOAD-001","mode_id":"MODE-001","typical":q(100.,"mA"),"maximum":q(200.,"mA"),"peak":q(300.,"mA")}),
        ),
        record(
            "PATH-001",
            "PATH",
            json!({"source_id":"SOURCE-001","condition":"Supply present","selection_group":"system","priority":1}),
        ),
        record(
            "SCENARIO-001",
            "SCENARIO",
            json!({"assignments":[{"load_id":"LOAD-001","mode_id":"MODE-001"}],"active_stage_ids":["STAGE-001"],"active_path_ids":["PATH-001"],"duty_percent":100.,"peak_policy":"SIMULTANEOUS","concurrency_reason":"Single test load"}),
        ),
        record(
            "BATTERY-001",
            "BATTERY",
            json!({"source_id":"SOURCE-001","voltage":voltage(5.),"rated_capacity":q(1000.,"mAh"),"usable_fraction":q(80.,"%"),"target_runtime":q(10.,"h"),"peak_limit":q(1.,"A")}),
        ),
    ]
}
pub fn wearable() -> Vec<Record> {
    let mut r = basic();
    if let Entity::Source(s) = &mut r[0].entity {
        s.source_type = SourceType::Battery;
    }
    r.push(record(
        "SOURCE-002",
        "SOURCE",
        json!({"source_type":"USB","voltage":voltage(5.)}),
    ));
    r.push(record("PATH-002","PATH",json!({"source_id":"SOURCE-002","condition":"USB present; exclusive alternate","selection_group":"system","priority":0})));
    for (i, name) in ["MCU", "LTE modem", "GNSS", "BLE"].iter().enumerate() {
        if i == 0 {
            continue;
        }
        let load = format!("LOAD-{:03}", i + 1);
        let profile = format!("PROFILE-{:03}", i + 1);
        r.push(record(&load,"LOAD",json!({"functional_block_id":format!("BLOCK-{:03}",i+1),"rail_id":"RAIL-001","voltage":voltage(3.3),"assumptions":[format!("{name}: synthetic software values")]})));
        r.push(record(&profile,"PROFILE",json!({"load_id":load,"mode_id":"MODE-001","typical":q(10.*(i+1)as f64,"mA"),"maximum":q(20.*(i+1)as f64,"mA"),"peak":q(50.*(i+1)as f64,"mA")})));
    }
    r.retain(|r| r.entity.kind() != "SCENARIO");
    for (i, (name, duty)) in [
        ("Sleep", 80.),
        ("GNSS acquisition", 5.),
        ("Normal", 10.),
        ("LTE transmission", 5.),
    ]
    .iter()
    .enumerate()
    {
        let modes = if i == 0 {
            r.push(record("MODE-002", "MODE", json!({"mode_type":"SLEEP"})));
            for j in 1..=4 {
                r.push(record(&format!("PROFILE-{:03}",4+j),"PROFILE",json!({"load_id":format!("LOAD-{j:03}"),"mode_id":"MODE-002","typical":q(1.,"mA"),"maximum":q(2.,"mA"),"peak":q(3.,"mA")})));
            }
            "MODE-002"
        } else {
            "MODE-001"
        };
        let mut scenario = record(
            &format!("SCENARIO-{:03}", i + 1),
            "SCENARIO",
            json!({"assignments":(1..=4).map(|j|json!({"load_id":format!("LOAD-{j:03}"),"mode_id":modes})).collect::<Vec<_>>(),"active_stage_ids":["STAGE-001"],"active_path_ids":["PATH-001"],"duty_percent":duty,"peak_policy":"EXPLICIT_GROUPS","peak_groups":(1..=4).map(|j|vec![format!("LOAD-{j:03}")]).collect::<Vec<_>>(),"concurrency_reason":"Individual peaks with other loads at maximum; test scheduling assumption"}),
        );
        if let Entity::Scenario(s) = &mut scenario.entity {
            s.name = (*name).into();
        }
        r.push(scenario);
    }
    r
}
pub fn daq() -> Vec<Record> {
    let mut r = basic();
    r.retain(|r| r.entity.kind() != "BATTERY");
    if let Entity::Source(s) = &mut r[0].entity {
        s.voltage = serde_json::from_value(voltage(12.)).unwrap();
        s.source_type = SourceType::DcInput;
        s.power_limit = serde_json::from_value(q(120., "W")).unwrap();
    }
    let rails = [1., 1.8, 2.5, 3.3, 1.8, 3.3, 5.];
    // Replace initial rail/stage/load/profile with seven independent synthetic domains.
    r.retain(|r| {
        !matches!(
            r.entity,
            Entity::Rail(_)
                | Entity::Stage(_)
                | Entity::Load(_)
                | Entity::Profile(_)
                | Entity::Scenario(_)
        )
    });
    for (i, v) in rails.iter().enumerate() {
        let n = i + 1;
        r.push(record(
            &format!("RAIL-{n:03}"),
            "RAIL",
            json!({"voltage":voltage(*v),"current_limit":q(5.,"A"),"peak_limit":q(8.,"A")}),
        ));
        r.push(record(&format!("STAGE-{n:03}"),"STAGE",json!({"input_node_id":"SOURCE-001","output_rail_id":format!("RAIL-{n:03}"),"conversion_type":"BUCK","efficiency_model":"CONSTANT_EFFICIENCY","efficiency":q(90.,"%"),"quiescent_current":q(1.,"mA"),"output_current_limit":q(5.,"A")})));
        r.push(record(&format!("LOAD-{n:03}"),"LOAD",json!({"functional_block_id":format!("BLOCK-{n:03}"),"rail_id":format!("RAIL-{n:03}"),"voltage":voltage(*v)})));
        r.push(record(&format!("PROFILE-{n:03}"),"PROFILE",json!({"load_id":format!("LOAD-{n:03}"),"mode_id":"MODE-001","typical":q(0.1*n as f64,"A"),"maximum":q(0.2*n as f64,"A"),"peak":q(0.3*n as f64,"A")})));
    }
    r.push(record("SCENARIO-001","SCENARIO",json!({"assignments":(1..=7).map(|n|json!({"load_id":format!("LOAD-{n:03}"),"mode_id":"MODE-001"})).collect::<Vec<_>>(),"active_stage_ids":(1..=7).map(|n|format!("STAGE-{n:03}")).collect::<Vec<_>>(),"active_path_ids":["PATH-001"],"duty_percent":100.,"peak_policy":"SIMULTANEOUS","concurrency_reason":"Explicit all-domain peak test"})));
    r.push(record("SEQUENCE-001","SEQUENCE",json!({"predecessor_rail_id":"RAIL-001","successor_rail_id":"RAIL-003","condition":"Core power good before I/O","delay":q(0.01,"s")})));
    r
}
