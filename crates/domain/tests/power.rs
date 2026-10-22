#[path = "support/power_fixture.rs"]
mod fixture;
use fixture::*;
use pcb_domain::power::{engine::*, *};
use serde_json::json;
fn calc(r: &[Record]) -> Calculation {
    PowerBudgetService::calculate("PWR-001", r, 20.)
}
fn approx(a: Option<f64>, b: f64) {
    assert!((a.unwrap() - b).abs() < 1e-9, "{a:?} != {b}");
}
#[test]
fn units_and_numeric_guards() {
    approx(power(3.3, 0.1), 0.33);
    approx(current(0.33, 3.3), 0.1);
    assert_eq!(current(1., 0.), None);
    assert_eq!(power(f64::INFINITY, 1.), None);
    let v: Quantity = serde_json::from_value(q(1000., "mAh")).unwrap();
    approx(v.si(Dimension::Capacity), 1.);
    assert!(v.validate(Dimension::Current).is_err());
    let mut v = v;
    v.value = Some(-1.);
    assert!(v.validate(Dimension::Capacity).is_err());
}
#[test]
fn buck_budget_runtime_sizing_and_traces() {
    let c = calc(&basic());
    let p = 0.33 / 0.9 + 0.005;
    approx(c.average_power_w, p);
    approx(c.peak_power_w, 0.99 / 0.9 + 0.005);
    approx(c.runtimes[0].energy_wh, 5.);
    approx(c.runtimes[0].usable_energy_wh, 4.);
    approx(c.runtimes[0].runtime_h, 4. / p);
    approx(c.runtimes[0].required_capacity_ah, p * 10. / 0.8 / 5.);
    approx(
        c.traces
            .iter()
            .find(|t| t.calculation_type == "LOAD_POWER")
            .unwrap()
            .result,
        0.33,
    );
}
#[test]
fn unknowns_never_turn_into_zero() {
    let mut r = basic();
    if let Entity::Profile(p) = &mut r[5].entity {
        p.typical.value = None;
    }
    let c = calc(&r);
    assert_eq!(c.average_power_w, None);
    assert_eq!(c.runtimes[0].runtime_h, None);
    if let Entity::Profile(p) = &mut r[5].entity {
        p.typical.value = Some(100.);
    }
    if let Entity::Stage(s) = &mut r[2].entity {
        s.quiescent_current.value = None;
    }
    assert_eq!(calc(&r).average_power_w, None);
    assert_eq!(calc(&[]).average_power_w, None);
}
#[test]
fn efficiency_table_no_extrapolation_and_ldo_losses() {
    let mut r = basic();
    if let Entity::Stage(s) = &mut r[2].entity {
        approx(
            stage_input(s, Some(0.33), Some(5.), Some(3.3)),
            0.33 / 0.9 + 0.005,
        );
        s.efficiency_model = EfficiencyModel::LoadDependentEfficiency;
        s.efficiency_points = vec![
            EfficiencyPoint {
                current: serde_json::from_value(q(0.1, "A")).unwrap(),
                efficiency: serde_json::from_value(q(80., "%")).unwrap(),
            },
            EfficiencyPoint {
                current: serde_json::from_value(q(0.3, "A")).unwrap(),
                efficiency: serde_json::from_value(q(90., "%")).unwrap(),
            },
        ];
        approx(efficiency(s, 0.2), 0.85);
        assert_eq!(efficiency(s, 0.01), None);
        s.conversion_type = ConversionType::Ldo;
        s.dropout = serde_json::from_value(q(0.2, "V")).unwrap();
        approx(stage_input(s, Some(0.33), Some(5.), Some(3.3)), 0.505);
        assert_eq!(stage_input(s, Some(0.33), Some(3.4), Some(3.3)), None);
    }
}
#[test]
fn voltage_and_margin() {
    let a: Voltage = serde_json::from_value(voltage(3.3)).unwrap();
    let b: Voltage = serde_json::from_value(voltage(1.8)).unwrap();
    assert_eq!(voltage_check(&a, &b), Check::Fail);
    assert_eq!(voltage_check(&a, &a), Check::PassWithAssumptions);
    assert_eq!(margin(Some(1.), Some(1.1), 20.).2, Check::Fail);
    assert_eq!(margin(Some(1.), Some(0.9), 20.).2, Check::Warning);
    assert_eq!(margin(None, Some(0.), 20.).2, Check::NotVerified);
}
#[test]
fn cycles_duplicates_and_disconnected() {
    let mut r = basic();
    r.push(record(
        "STAGE-002",
        "STAGE",
        json!({"input_node_id":"RAIL-001","output_rail_id":"RAIL-001"}),
    ));
    assert!(
        calc(&r)
            .issues
            .iter()
            .any(|i| i.category == "INVALID_CYCLE")
    );
    let mut r = basic();
    r.remove(2);
    assert_eq!(calc(&r).average_power_w, None);
}
#[test]
fn duties_and_runtime_targets() {
    let mut r = basic();
    if let Entity::Scenario(s) = &mut r[7].entity {
        s.duty_percent = 99.;
    }
    assert_eq!(calc(&r).average_power_w, None);
    if let Entity::Scenario(s) = &mut r[7].entity {
        s.duty_percent = 100.;
    }
    if let Entity::Battery(b) = &mut r[8].entity {
        b.target_runtime = serde_json::from_value(q(100., "h")).unwrap();
        b.peak_limit = serde_json::from_value(q(0.001, "A")).unwrap();
    }
    assert_eq!(calc(&r).runtimes[0].status, Check::Fail);
    assert_eq!(calc(&r).runtimes[0].discharge_status, Check::Fail);
}
#[test]
fn wearable_scenario_concurrency_and_unknown_pulse_capability() {
    let c = calc(&wearable());
    assert_eq!(c.scenarios.len(), 4);
    assert!(c.average_power_w.unwrap() > 0.);
    let active = &c.scenarios[1];
    approx(active.rails[0].current.peak, 0.5);
    assert!(c.issues.iter().any(|i| i.category == "BATTERY"));
    assert!(c.runtimes[0].runtime_h.is_some());
}
#[test]
fn daq_seven_rails_convert_power_instead_of_summing_currents() {
    let c = calc(&daq());
    assert_eq!(c.scenarios[0].rails.len(), 7);
    let output = 1. * 0.1 + 1.8 * 0.2 + 2.5 * 0.3 + 3.3 * 0.4 + 1.8 * 0.5 + 3.3 * 0.6 + 5. * 0.7;
    approx(c.average_power_w, output / 0.9 + 7. * 12. * 0.001);
    approx(
        c.scenarios[0].total_conversion_loss.typical,
        output / 0.9 - output + 7. * 12. * 0.001,
    );
    assert!(!c.issues.iter().any(|i| i.category.starts_with("INVALID_")));
}
#[test]
fn cascaded_ldo_loss_is_not_double_counted() {
    let mut r = basic();
    r.push(record("RAIL-002", "RAIL", json!({"voltage":voltage(1.8)})));
    r.push(record("STAGE-002","STAGE",json!({"input_node_id":"RAIL-001","output_rail_id":"RAIL-002","conversion_type":"LDO","dropout":q(0.2,"V"),"quiescent_current":q(1.,"mA")})));
    if let Entity::Load(l) = &mut r[3].entity {
        l.rail_id = "RAIL-002".into();
        l.voltage = serde_json::from_value(voltage(1.8)).unwrap();
    }
    if let Entity::Scenario(s) = &mut r[7].entity {
        s.active_stage_ids.push("STAGE-002".into());
    }
    approx(calc(&r).average_power_w, (3.3 * 0.101) / 0.9 + 0.005);
}
#[test]
fn explicit_source_selection_does_not_merge_alternate_capacity() {
    let mut r = wearable();
    let index = r
        .iter()
        .position(|r| matches!(r.entity, Entity::Scenario(_)))
        .unwrap();
    if let Entity::Scenario(s) = &mut r[index].entity {
        s.active_path_ids.push("PATH-002".into());
    }
    assert!(
        calc(&r)
            .issues
            .iter()
            .any(|i| i.category == "INVALID_SOURCE_SELECTION")
    );
    if let Entity::Scenario(s) = &mut r[index].entity {
        s.active_path_ids = vec!["PATH-002".into()];
    }
    // Battery-fed stage cannot silently draw power from the alternate USB source.
    assert_eq!(calc(&r).average_power_w, None);
}
#[test]
fn invalid_efficiency_ranges_and_numeric_overflow_are_not_results() {
    let mut r = basic();
    if let Entity::Stage(s) = &mut r[2].entity {
        s.efficiency.value = Some(101.);
        assert!(Entity::Stage(s.clone()).validate().is_err());
        s.efficiency.value = Some(f64::NAN);
        assert!(Entity::Stage(s.clone()).validate().is_err());
    }
    let mut r = basic();
    if let Entity::Battery(b) = &mut r[8].entity {
        b.rated_capacity.value = Some(f64::MAX);
        b.rated_capacity.unit = Unit::Ah;
    }
    assert_eq!(calc(&r).runtimes[0].energy_wh, None);
    let mut v: Voltage = serde_json::from_value(voltage(3.3)).unwrap();
    v.minimum.value = Some(4.);
    assert!(v.validate().is_err());
}
#[test]
fn scenario_quiescent_override_is_used_and_unknown_peak_policy_stays_unknown() {
    let mut r = basic();
    if let Entity::Scenario(s) = &mut r[7].entity {
        s.stage_quiescent_overrides = vec![StageCurrent {
            stage_id: "STAGE-001".into(),
            current: serde_json::from_value(q(2., "mA")).unwrap(),
        }];
        s.peak_policy = PeakPolicy::Unknown;
    }
    let c = calc(&r);
    approx(c.average_power_w, 0.33 / 0.9 + 0.01);
    assert_eq!(c.peak_power_w, None);
    if let Entity::Scenario(s) = &mut r[7].entity {
        s.stage_quiescent_overrides
            .push(s.stage_quiescent_overrides[0].clone());
        assert!(Entity::Scenario(s.clone()).validate().is_err());
    }
}
#[test]
fn startup_inrush_contributes_to_peak_and_power_margin_is_explicit() {
    let mut r = basic();
    if let Entity::Mode(m) = &mut r[4].entity {
        m.mode_type = ModeType::Startup;
    }
    if let Entity::Profile(p) = &mut r[5].entity {
        p.inrush = serde_json::from_value(q(0.5, "A")).unwrap();
    }
    let c = calc(&r);
    approx(c.scenarios[0].rails[0].current.peak, 0.5);
    approx(
        c.scenarios[0].sources[0].margin_w,
        25. - (0.66 / 0.9 + 0.005),
    );
    assert_eq!(margin(Some(0.), Some(1.), 20.).2, Check::Fail);
}
