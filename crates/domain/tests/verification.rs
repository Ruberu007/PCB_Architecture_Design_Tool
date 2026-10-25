#![allow(dead_code)]
use pcb_domain::selection::{
    self as sel,
    engine::{self, Context},
};
use pcb_domain::{components::*, requirements::Confidence, research::*};
use serde_json::json;
use uuid::Uuid;
#[path = "support/power_fixture.rs"]
#[allow(dead_code)]
mod power_fixture;
fn part() -> Component {
    let input = ComponentInput {
        manufacturer: "Manufacturer Test".into(),
        manufacturer_part_number: "TEST-16BIT-R1".into(),
        description: "Synthetic test fixture, not a manufacturer specification".into(),
        category: "ADC".into(),
        package: None,
        mounting_type: None,
        product_url: None,
        datasheet_url: None,
    };
    Component {
        id: "COMP-001".into(),
        project_id: Uuid::nil().to_string(),
        normalized_manufacturer: normalized_manufacturer(&input.manufacturer),
        normalized_mpn: normalized_mpn(&input.manufacturer_part_number).unwrap(),
        input,
        identity_status: Identity::IdentityConfirmed,
        lifecycle: Lifecycle::Active,
        source_ids: vec!["CSRC-001".into()],
        identity_evidence_ids: vec![],
        revision: 1,
        created_at: "test".into(),
        updated_at: "test".into(),
    }
}
fn condition() -> Conditions {
    Conditions {
        basis: Basis::RecommendedOperating,
        ..Default::default()
    }
}
fn evidence() -> EngineeringEvidence {
    EngineeringEvidence {
        id: "CEVID-001".into(),
        project_id: Uuid::nil(),
        source_id: "CSRC-001".into(),
        requirement_links: vec![],
        claim: "Synthetic declared operating data".into(),
        claim_type: ClaimType::ComponentSpecification,
        support_level: SupportLevel::Supports,
        extracted_value: None,
        unit: Some("V".into()),
        evidence_text: "Recommended operating supply 2.7 V to 3.6 V".into(),
        locator: EvidenceLocator::default(),
        extraction_method: ExtractionMethod::EngineerAdded,
        confidence: Confidence::High,
        review_status: EvidenceReview::Approved,
        source_hash: "hash".into(),
        source_chunk_index: 0,
        revision: 1,
        created_at: "test".into(),
        updated_at: "test".into(),
    }
}
fn parameter(key: &str, value: Value, unit: Unit) -> Parameter {
    let input = ParameterInput {
        parameter: key.into(),
        value,
        unit,
        conditions: condition(),
        source_id: "CSRC-001".into(),
        chunk_index: 0,
        excerpt: evidence().evidence_text,
        locator: EvidenceLocator::default(),
        rationale: "Explicit synthetic fixture".into(),
    };
    Parameter {
        id: "CPAR-001".into(),
        component_id: "COMP-001".into(),
        original: input.clone(),
        input,
        evidence: evidence(),
        source_authority: TrustTier::Tier1Manufacturer,
        review_status: Review::Reviewed,
        revision: 1,
        extraction_method: "ENGINEER_ENTERED".into(),
    }
}
fn record<T>(id: &str, input: T, stamp: &str) -> sel::Record<T> {
    sel::Record {
        id: id.into(),
        project_id: Uuid::nil().to_string(),
        input,
        revision: 1,
        upstream_stamp: stamp.into(),
        actor: "LOCAL_UNAUTHENTICATED:TEST".into(),
        created_at: "test".into(),
        updated_at: "test".into(),
        deleted: false,
    }
}
fn selected(id: &str, part: &str, quantity: u32) -> sel::Selection {
    record(
        id,
        sel::SelectionInput {
            component_id: part.into(),
            status: sel::SelectionStatus::Selected,
            role: sel::Role::Primary,
            origin: sel::Origin::EngineerSelected,
            quantity,
            rationale: "Explicit software test decision".into(),
            evidence_ids: vec![],
            acknowledged_unknowns: true,
            reference_designators: vec![],
        },
        "upstream",
    )
}
fn block(id: &str) -> pcb_domain::functional::FunctionalBlock {
    let input = json!({"name":format!("Synthetic {id}"),"description":"Test functional function","category":"PROCESSING","roles":["PRIMARY_FUNCTION"],"necessity":"REQUIRED","integration":"UNDECIDED","integrated_into":null,"parent_block_id":null,"reason":"Software fixture only","requirement_ids":["REQ-001"],"evidence_ids":[],"capability_ids":[],"assumptions":[],"limitations":[]});
    let mut b = input.clone();
    for(k,v)in json!({"id":id,"project_id":Uuid::nil().to_string(),"architecture_id":"SYSARCH-001","selection_id":"ARCHSEL-001","origin":"ENGINEER_ADDED","status":"APPROVED","revision":1,"created_at":"test","updated_at":"test","original":input,"review_required":false,"verification_status":"UNVERIFIED"}).as_object().unwrap(){b[k]=v.clone();}
    serde_json::from_value(b).unwrap()
}
fn allocation(id: &str, s: &sel::Selection, b: &str) -> sel::Allocation {
    record(
        id,
        sel::AllocationInput {
            selection_id: s.id.clone(),
            block_id: b.into(),
            allocation_type: sel::AllocationType::IntegratedFunction,
            status: sel::AllocationStatus::Implemented,
            capability_description:
                "Reviewed synthetic functional allocation; not schematic completeness".into(),
            rationale: "Test capability evidence".into(),
            evidence_ids: vec!["CEVID-001".into()],
        },
        &engine::related_stamp("upstream", s),
    )
}
fn context<'a>(
    parts: &'a [Component],
    selections: &'a [sel::Selection],
    blocks: &'a [pcb_domain::functional::FunctionalBlock],
    allocations: &'a [sel::Allocation],
) -> Context<'a> {
    Context {
        upstream_stamp: "upstream",
        ready: true,
        blocks,
        functional_dependencies: &[],
        interfaces: &[],
        components: parts,
        candidates: &[],
        parameters: &[],
        evaluations: &[],
        selections,
        allocations,
        alternatives: &[],
        dependencies: &[],
        exceptions: &[],
        reviews: &[],
        power: None,
        technical_stamp: "technical",
    }
}

use pcb_domain::{functional as f, power as p, requirements as req, verification as v};
fn requirement(
    title: &str,
    category: &str,
    target: serde_json::Value,
    unit: &str,
) -> req::EngineeringRequirement {
    serde_json::from_value(json!({"id":"REQ-001","project_id":Uuid::nil(),"analysis_id":null,"content":{"category":category,"title":title,"description":title,"requirement_type":if target["kind"]=="BOOLEAN"{"BOOLEAN"}else{"NUMERIC"},"target":target,"unit":unit,"tolerance":null,"minimum":null,"maximum":null,"priority":"MANDATORY"},"origin":"ENGINEER_ADDED","confidence":null,"verification_status":"UNVERIFIED","review_status":"APPROVED","rationale":"Synthetic software criterion","source_text":title,"assumptions":[],"dependencies":[],"revision":1,"content_revision":1,"created_at":"test","updated_at":"test"})).unwrap()
}
fn plan(r: &req::EngineeringRequirement) -> v::Plan {
    let mut input = v::planning::generate(r);
    input.status = v::PlanStatus::Reviewed;
    let sampling = input.planned_checks[0].conditions.sampling;
    input.planned_checks[0].conditions = condition();
    input.planned_checks[0].conditions.sampling = sampling;
    input.planned_checks[0].selection_ids = vec!["SEL-001".into()];
    v::Plan {
        id: "VPLAN-001".into(),
        project_id: Uuid::nil().to_string(),
        input,
        requirement_revision: 1,
        revision: 1,
        actor: "Synthetic test".into(),
        created_at: "test".into(),
        updated_at: "test".into(),
        origin: "RULE_GENERATED".into(),
    }
}
fn baselines() -> (sel::Baseline, f::Baseline, p::Baseline) {
    let parts = vec![part()];
    let selections = vec![selected("SEL-001", "COMP-001", 2)];
    let blocks = vec![block("BLOCK-001")];
    let allocations = vec![allocation("CALLOC-001", &selections[0], "BLOCK-001")];
    let validation = engine::evaluate(&context(&parts, &selections, &blocks, &allocations));
    let cb = sel::Baseline {
        id: "COMPBASE-001".into(),
        project_id: Uuid::nil().to_string(),
        version: 1,
        fingerprint: "test".into(),
        architecture_id: "SYSARCH-001".into(),
        functional_baseline_id: "FBASE-001".into(),
        power_baseline_id: "PBASE-001".into(),
        candidate_baseline_id: "CBASE-001".into(),
        approval_status: "APPROVED_WITH_EXCEPTIONS".into(),
        approved_by: "Synthetic test".into(),
        approved_at: "test".into(),
        rationale: "Software only".into(),
        validation,
        selections,
        allocations,
        alternatives: vec![],
        dependencies: vec![],
        decisions: vec![],
        exceptions: vec![],
        components: parts,
        parameters: vec![],
        evaluations: vec![],
        sources: vec![],
        identity_evidence: vec![],
    };
    let fb=serde_json::from_value(json!({"id":"FBASE-001","project_id":Uuid::nil(),"selection_id":"ARCHSEL-001","architecture_id":"SYSARCH-001","fingerprint":"test","status":"CURRENT","rationale":"Synthetic","acknowledged":true,"actor":"Test","created_at":"test","blocks":blocks,"dependencies":[],"interfaces":[],"allocations":[],"issues":[],"assumptions":[],"requirement_revisions":[["REQ-001",1]],"evidence_revisions":[]})).unwrap();
    let records = power_fixture::basic();
    let calculation = p::engine::PowerBudgetService::calculate("PWR-001", &records, 20.);
    let pb=serde_json::from_value(json!({"id":"PBASE-001","architecture_id":"PWR-001","selected_architecture_id":"SYSARCH-001","functional_baseline_id":"FBASE-001","fingerprint":"test","status":"CURRENT","rationale":"Synthetic power model","acknowledged":true,"actor":"Test","approved_at":"test","records":records,"calculation":calculation})).unwrap();
    (cb, fb, pb)
}
fn assessment(
    r: &req::EngineeringRequirement,
    plan: &v::Plan,
    params: &[Parameter],
) -> v::engine::Assessment {
    let (cb, fb, pb) = baselines();
    v::engine::evaluate(
        r,
        plan,
        &v::engine::Context {
            component: &cb,
            functional: &fb,
            power: &pb,
            calculation: &pb.calculation,
            parameters: params,
            links: &[],
            manual: &[],
            assumptions: &[],
            power_evidence: &[],
            power_evidence_complete: true,
        },
    )
}
#[test]
fn numeric_units_bounds_unknowns_and_evidence_are_conservative() {
    let r = requirement(
        "ADC resolution",
        "PROCESSING",
        json!({"kind":"NUMBER","value":16.}),
        "bit",
    );
    let plan = plan(&r);
    for (value, expected) in [
        (16., v::Outcome::Pass),
        (15., v::Outcome::Fail),
        (24., v::Outcome::Pass),
    ] {
        let mut param = parameter(
            "ADC_RESOLUTION",
            pcb_domain::components::engine::guaranteed_number(value),
            Unit::Bit,
        );
        assert_eq!(
            assessment(&r, &plan, std::slice::from_ref(&param))
                .result
                .outcome,
            expected
        );
        param.input.value = Value::Numeric {
            minimum: None,
            typical: Some(value),
            maximum: None,
        };
        assert_eq!(
            assessment(&r, &plan, std::slice::from_ref(&param))
                .result
                .outcome,
            v::Outcome::NotVerified
        );
        param.input.value = pcb_domain::components::engine::guaranteed_number(value);
        param.review_status = Review::PendingReview;
        assert_eq!(
            assessment(&r, &plan, std::slice::from_ref(&param))
                .result
                .outcome,
            v::Outcome::NotVerified
        );
        param.review_status = Review::Reviewed;
        param.input.conditions.basis = Basis::AbsoluteMaximum;
        assert_eq!(
            assessment(&r, &plan, &[param]).result.outcome,
            v::Outcome::NotVerified
        );
    }
    assert_eq!(Unit::Hour.normalize(72.), Some(259200.));
    assert_eq!(Unit::Kelvin.normalize(273.15), Some(0.));
    assert!((Unit::Fahrenheit.normalize(32.).unwrap()).abs() < 1e-10);
}
#[test]
fn maximum_range_and_conflicting_parameters() {
    let mut r = requirement(
        "GNSS TTFF maximum",
        "GNSS",
        json!({"kind":"NUMBER","value":30.}),
        "s",
    );
    let mut pl = plan(&r);
    pl.input.planned_checks[0].conditions.notes = "Cold start, defined signal conditions".into();
    let mut param = parameter(
        "GNSS_TTFF",
        pcb_domain::components::engine::guaranteed_number(31.),
        Unit::S,
    );
    param.input.conditions.notes = pl.input.planned_checks[0].conditions.notes.clone();
    assert_eq!(
        assessment(&r, &pl, std::slice::from_ref(&param))
            .result
            .outcome,
        v::Outcome::Fail
    );
    param.input.value = pcb_domain::components::engine::guaranteed_number(30.);
    assert_eq!(
        assessment(&r, &pl, std::slice::from_ref(&param))
            .result
            .outcome,
        v::Outcome::Pass
    );
    param.input.conditions.notes.clear();
    assert_eq!(
        assessment(&r, &pl, &[param]).result.outcome,
        v::Outcome::NotVerified
    );
    r = requirement(
        "Operating supply voltage",
        "POWER",
        json!({"kind":"RANGE","value":{"minimum":3.,"maximum":3.3}}),
        "V",
    );
    r.content.requirement_type = req::RequirementType::Range;
    r.content.category = req::RequirementCategory::Processing;
    let pl = plan(&r);
    let param = parameter(
        "SUPPLY_VOLTAGE",
        Value::Range {
            minimum: 2.7,
            maximum: 3.6,
        },
        Unit::V,
    );
    assert_eq!(
        assessment(&r, &pl, std::slice::from_ref(&param))
            .result
            .outcome,
        v::Outcome::Pass
    );
    let mut conflicting = param.clone();
    conflicting.id = "CPAR-002".into();
    conflicting.input.value = Value::Range {
        minimum: 3.1,
        maximum: 3.2,
    };
    assert_eq!(
        assessment(&r, &pl, &[param, conflicting]).result.outcome,
        v::Outcome::NotVerified
    );
}
#[test]
fn channels_use_physical_quantity_once_and_sample_rates_are_not_divided() {
    let r = requirement(
        "16 ADC channels",
        "PROCESSING",
        json!({"kind":"NUMBER","value":16.}),
        "count",
    );
    let pl = plan(&r);
    let param = parameter(
        "ADC_CHANNELS",
        pcb_domain::components::engine::guaranteed_number(8.),
        Unit::Count,
    );
    let mut fractional = param.clone();
    fractional.input.value = pcb_domain::components::engine::guaranteed_number(8.5);
    assert_eq!(
        assessment(&r, &pl, &[fractional]).result.outcome,
        v::Outcome::NotVerified
    );
    let a = assessment(&r, &pl, &[param]);
    assert_eq!(a.result.outcome, v::Outcome::Pass);
    assert_eq!(
        a.calculations[0]
            .inputs
            .iter()
            .filter(|i| i.reference == "SEL-001")
            .count(),
        1
    );
    let r = requirement(
        "200 kSPS per channel sampling",
        "PROCESSING",
        json!({"kind":"NUMBER","value":200.}),
        "kS/s",
    );
    let mut pl = plan(&r);
    pl.input.planned_checks[0].conditions.sampling = Sampling::PerChannel;
    let mut param = parameter(
        "ADC_SAMPLE_RATE",
        pcb_domain::components::engine::guaranteed_number(3200.),
        Unit::Ksps,
    );
    param.input.conditions.sampling = Sampling::Aggregate;
    let a = assessment(&r, &pl, &[param]);
    assert_eq!(a.result.outcome, v::Outcome::NotVerified);
    assert_eq!(a.result.checks[0].status, v::Outcome::NotVerified);
}
#[test]
fn aggregation_draft_plans_scope_and_required_checks() {
    let r = requirement(
        "ADC resolution",
        "PROCESSING",
        json!({"kind":"NUMBER","value":16.}),
        "bit",
    );
    let mut pl = plan(&r);
    let param = parameter(
        "ADC_RESOLUTION",
        pcb_domain::components::engine::guaranteed_number(16.),
        Unit::Bit,
    );
    let a = assessment(&r, &pl, std::slice::from_ref(&param));
    let mut checks = a.result.checks.clone();
    assert_eq!(v::engine::aggregate(&checks), v::Outcome::Pass);
    checks[0].status = v::Outcome::Warning;
    assert_eq!(v::engine::aggregate(&checks), v::Outcome::Warning);
    let mut missing = checks[0].clone();
    missing.status = v::Outcome::NotVerified;
    checks.push(missing);
    assert_eq!(v::engine::aggregate(&checks), v::Outcome::NotVerified);
    checks[0].status = v::Outcome::Fail;
    assert_eq!(v::engine::aggregate(&checks), v::Outcome::Fail);
    pl.input.status = v::PlanStatus::Draft;
    assert_eq!(
        assessment(&r, &pl, std::slice::from_ref(&param))
            .result
            .outcome,
        v::Outcome::NotVerified
    );
    pl.input.status = v::PlanStatus::Reviewed;
    pl.input.scope = v::Scope::SystemArchitectureLevel;
    assert_eq!(
        assessment(&r, &pl, &[param]).result.outcome,
        v::Outcome::NotVerified
    );
    pl.input.planned_checks.clear();
    assert!(v::planning::validate_plan(&r, &pl.input).is_err());
}
#[test]
fn physical_and_certification_require_actual_records_and_coverage_is_explicit() {
    for (title, category, scope) in [
        (
            "IP67 ingress",
            "ENVIRONMENTAL",
            v::Scope::PhysicalHardwareLevel,
        ),
        (
            "Carrier acceptance certification",
            "CELLULAR",
            v::Scope::RegulatoryLevel,
        ),
    ] {
        let r = requirement(
            title,
            category,
            json!({"kind":"BOOLEAN","value":true}),
            "none",
        );
        let pl = plan(&r);
        assert_eq!(pl.input.scope, scope);
        assert_eq!(
            assessment(&r, &pl, &[]).result.outcome,
            v::Outcome::NotVerified
        );
        let mut a = assessment(&r, &pl, &[]).result;
        let mut coverage = v::engine::coverage(
            std::slice::from_ref(&r),
            std::slice::from_ref(&pl),
            &[a.clone()],
        );
        assert_eq!(coverage.evaluated, 1);
        assert_eq!(coverage.pass, 0);
        assert_eq!(coverage.not_verified, 1);
        a.execution_state = "STALE".into();
        coverage = v::engine::coverage(&[r], &[pl], &[a]);
        assert_eq!(coverage.evaluated, 0);
        assert_eq!(coverage.stale, 1);
    }
}
#[test]
fn wearable_runtime_reuses_power_model_and_preserves_failed_estimate() {
    let mut r = requirement(
        "Battery runtime at least 72 hours",
        "BATTERY",
        json!({"kind":"NUMBER","value":72.}),
        "h",
    );
    let pl = plan(&r);
    let (mut cb, fb, pb) = baselines();
    cb.validation.power_impacts.clear();
    let ctx = v::engine::Context {
        component: &cb,
        functional: &fb,
        power: &pb,
        calculation: &pb.calculation,
        parameters: &[],
        links: &[],
        manual: &[],
        assumptions: &[],
        power_evidence: &[],
        power_evidence_complete: true,
    };
    let a = v::engine::evaluate(&r, &pl, &ctx);
    assert_eq!(a.result.outcome, v::Outcome::Fail);
    assert!(!a.calculations[0].inputs.is_empty());
    r.content.target = Some(req::EngineeringValue::Number(1.));
    let pl = plan(&r);
    assert_eq!(
        v::engine::evaluate(&r, &pl, &ctx).result.outcome,
        v::Outcome::Warning
    );
    r.content.unit = Some("min".into());
    r.content.target = Some(req::EngineeringValue::Number(60.));
    let minutes = plan(&r);
    let normalized = v::engine::evaluate(&r, &minutes, &ctx);
    assert_eq!(normalized.result.checks[0].actual_unit, Some(Unit::Hour));
    assert_eq!(normalized.calculations[0].unit, Unit::Hour);
    let ctx = v::engine::Context {
        power_evidence_complete: false,
        ..ctx
    };
    assert_eq!(
        v::engine::evaluate(&r, &pl, &ctx).result.outcome,
        v::Outcome::NotVerified
    );
}
#[test]
fn logic_thresholds_tolerance_and_endpoint_mapping_are_independent() {
    let r = requirement(
        "UART interface",
        "INTERFACE",
        json!({"kind":"BOOLEAN","value":true}),
        "none",
    );
    let mut pl = plan(&r);
    let (mut cb, mut fb, pb) = baselines();
    let mut peer = part();
    peer.id = "COMP-002".into();
    cb.components.push(peer);
    let peer = selected("SEL-002", "COMP-002", 1);
    cb.allocations
        .push(allocation("CALLOC-002", &peer, "BLOCK-002"));
    cb.selections.push(peer);
    fb.blocks.push(block("BLOCK-002"));
    fb.interfaces.push(serde_json::from_value(json!({"id":"IFACE-001","source_block_id":"BLOCK-001","target_block_id":"BLOCK-002","interface_type":"UART","direction":"OUTPUT","description":"Synthetic endpoint mapping","parameters":[],"evidence_ids":[],"assumptions":[],"origin":"ENGINEER_ADDED","status":"APPROVED","revision":1})).unwrap());
    let spec = pl
        .input
        .planned_checks
        .iter_mut()
        .find(|c| c.check_type == v::CheckType::LogicLevel)
        .unwrap();
    spec.selection_ids = vec!["SEL-001".into()];
    spec.peer_selection_id = Some("SEL-002".into());
    spec.implementation_id = Some("IFACE-001".into());
    spec.conditions = condition();
    spec.peer_conditions = condition();
    let key = spec.key.clone();
    let mut params = vec![];
    for (part, key, value) in [
        ("COMP-001", "VOH", 2.9),
        ("COMP-001", "VOL", 0.3),
        ("COMP-001", "IO_VOLTAGE", 3.3),
        ("COMP-002", "VIH", 2.0),
        ("COMP-002", "VIL", 0.8),
    ] {
        let mut p = parameter(
            key,
            pcb_domain::components::engine::guaranteed_number(value),
            Unit::V,
        );
        p.component_id = part.into();
        p.id = format!("{part}:{key}");
        params.push(p);
    }
    let mut tolerance = parameter(
        "INPUT_VOLTAGE_TOLERANCE",
        Value::Range {
            minimum: 0.,
            maximum: 3.6,
        },
        Unit::V,
    );
    tolerance.component_id = "COMP-002".into();
    params.push(tolerance);
    let evaluate = |params: &[Parameter]| {
        v::engine::evaluate(
            &r,
            &pl,
            &v::engine::Context {
                component: &cb,
                functional: &fb,
                power: &pb,
                calculation: &pb.calculation,
                parameters: params,
                links: &[],
                manual: &[],
                assumptions: &[],
                power_evidence: &[],
                power_evidence_complete: true,
            },
        )
    };
    let a = evaluate(&params);
    assert_eq!(
        a.result
            .checks
            .iter()
            .find(|c| c.spec.key == key)
            .unwrap()
            .status,
        v::Outcome::Pass
    );
    assert_eq!(a.result.outcome, v::Outcome::NotVerified);
    params[0].input.value = pcb_domain::components::engine::guaranteed_number(1.5);
    assert_eq!(evaluate(&params).result.outcome, v::Outcome::Fail);
    params[0].input.value = pcb_domain::components::engine::guaranteed_number(2.9);
    params.pop();
    assert_eq!(
        evaluate(&params)
            .result
            .checks
            .iter()
            .find(|c| c.spec.key == key)
            .unwrap()
            .status,
        v::Outcome::NotVerified
    );
}
#[test]
fn daq_serialized_throughput_includes_output_words_framing_and_quantity() {
    let r = requirement(
        "ADC sampling 200 kSPS per channel",
        "PROCESSING",
        json!({"kind":"NUMBER","value":200.}),
        "kS/s",
    );
    let mut pl = plan(&r);
    let (mut cb, mut fb, pb) = baselines();
    let mut host = part();
    host.id = "COMP-HOST".into();
    cb.components.push(host);
    let peer = selected("SEL-HOST", "COMP-HOST", 1);
    cb.allocations
        .push(allocation("CALLOC-HOST", &peer, "BLOCK-HOST"));
    cb.selections.push(peer);
    fb.blocks.push(block("BLOCK-HOST"));
    fb.interfaces.push(serde_json::from_value(json!({"id":"IFACE-DATA","source_block_id":"BLOCK-001","target_block_id":"BLOCK-HOST","interface_type":"LVDS","direction":"OUTPUT","description":"Synthetic serialized data path","parameters":[],"evidence_ids":[],"assumptions":[],"origin":"ENGINEER_ADDED","status":"APPROVED","revision":1})).unwrap());
    let throughput = pl
        .input
        .planned_checks
        .iter_mut()
        .find(|c| c.check_type == v::CheckType::AdcThroughput)
        .unwrap();
    throughput.selection_ids = vec!["SEL-001".into()];
    throughput.peer_selection_id = Some("SEL-HOST".into());
    throughput.implementation_id = Some("IFACE-DATA".into());
    let key = throughput.key.clone();
    let mut params = vec![
        parameter(
            "ADC_CHANNELS",
            pcb_domain::components::engine::guaranteed_number(8.),
            Unit::Count,
        ),
        parameter(
            "ADC_OUTPUT_WORD_BITS",
            pcb_domain::components::engine::guaranteed_number(24.),
            Unit::Bit,
        ),
        parameter(
            "INTERFACE_FRAMING_OVERHEAD",
            pcb_domain::components::engine::guaranteed_number(1.2),
            Unit::Ratio,
        ),
    ];
    let mut host = parameter(
        "INTERFACE_DATA_RATE",
        pcb_domain::components::engine::guaranteed_number(100.),
        Unit::Mbps,
    );
    host.component_id = "COMP-HOST".into();
    params.push(host);
    let evaluate = |params: &[Parameter]| {
        v::engine::evaluate(
            &r,
            &pl,
            &v::engine::Context {
                component: &cb,
                functional: &fb,
                power: &pb,
                calculation: &pb.calculation,
                parameters: params,
                links: &[],
                manual: &[],
                assumptions: &[],
                power_evidence: &[],
                power_evidence_complete: true,
            },
        )
    };
    let a = evaluate(&params);
    assert_eq!(
        a.result
            .checks
            .iter()
            .find(|c| c.spec.key == key)
            .unwrap()
            .status,
        v::Outcome::Pass
    );
    assert!(a.calculations.iter().any(|c| c.formula.contains("framing")));
    assert_eq!(a.result.outcome, v::Outcome::NotVerified);
    params.last_mut().unwrap().input.value = pcb_domain::components::engine::guaranteed_number(50.);
    assert_eq!(evaluate(&params).result.outcome, v::Outcome::Fail);
    params.remove(1);
    assert_eq!(
        evaluate(&params)
            .result
            .checks
            .iter()
            .find(|c| c.spec.key == key)
            .unwrap()
            .status,
        v::Outcome::NotVerified
    );
}
#[test]
fn protocols_require_exact_support_and_never_imply_complete_interface_feasibility() {
    for protocol in ["UART", "SPI", "I2C", "CAN", "CAN-FD", "LVDS"] {
        let mut r = requirement(
            &format!("{protocol} interface"),
            "INTERFACE",
            json!({"kind":"BOOLEAN","value":true}),
            "none",
        );
        r.content.requirement_type = req::RequirementType::Interface;
        r.content.target = Some(req::EngineeringValue::Text(protocol.into()));
        let pl = plan(&r);
        let mut param = parameter(
            "INTERFACES",
            Value::List {
                values: vec![protocol.into(), "EXTRA_SUPPORTED_PROTOCOL".into()],
            },
            Unit::None,
        );
        let a = assessment(&r, &pl, std::slice::from_ref(&param));
        assert_eq!(a.result.checks[0].status, v::Outcome::Warning);
        assert_eq!(a.result.outcome, v::Outcome::NotVerified);
        param.input.value = Value::List {
            values: vec![if protocol == "CAN" {
                "CAN-FD".into()
            } else {
                "UNRELATED_PROTOCOL".into()
            }],
        };
        assert_eq!(
            assessment(&r, &pl, &[param]).result.outcome,
            v::Outcome::Fail
        );
    }
}
