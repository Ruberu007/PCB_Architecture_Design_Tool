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

use pcb_domain::completeness::{self as hc, engine as he};
fn analysis(
    cb: &sel::Baseline,
    fb: &f::Baseline,
    pb: &p::Baseline,
    deps: &[hc::Dependency],
) -> hc::Analysis {
    he::analyze(&he::Context {
        component: cb,
        functional: fb,
        power: pb,
        requirements: &[],
        verification: &[],
        dependencies: deps,
    })
}
fn dep(target: Option<&str>) -> hc::Dependency {
    serde_json::from_value(json!({"id":"HDEP-001","input":{"name":"External CAN physical layer","target_function_id":target,"category":"INTERFACE","selection_id":"SEL-001","classification":"MANDATORY_EXTERNAL","applicability":"APPLICABLE","condition":"Confirmed selected configuration requires external physical layer","implementation_status":"NOT_IMPLEMENTED","implementation_type":"NOT_IMPLEMENTED","implementation_selection_ids":[],"requirement_ids":["REQ-001"],"block_ids":["BLOCK-001"],"interface_ids":[],"power_rail_ids":[],"evidence_ids":["CEVID-001"],"rationale":"Synthetic reviewed absence with exact-part supporting evidence"},"revision":1,"fingerprint":"test","actor":"test","created_at":"test","evidence_valid":true})).unwrap()
}
#[test]
fn approved_integrated_allocation_suppresses_missing_function_but_not_power_review() {
    let (mut cb, fb, pb) = baselines();
    cb.allocations[0].input.allocation_type = sel::AllocationType::IntegratedFunction;
    let a = analysis(&cb, &fb, &pb, &[]);
    assert_eq!(
        a.functions[0].implementation_type,
        hc::ImplementationType::IntegratedFunction
    );
    assert_eq!(
        a.functions[0].implementation_status,
        hc::ImplementationStatus::Implemented
    );
    assert!(!a.findings.iter().any(|f| f.function_id == "FUNC:BLOCK-001"));
    assert!(a.findings.iter().any(|f| f.category == "POWER"));
    cb.selections[0].input.status = sel::SelectionStatus::Rejected;
    let a = analysis(&cb, &fb, &pb, &[]);
    assert_eq!(
        a.functions[0].implementation_status,
        hc::ImplementationStatus::NotVerified
    );
    assert_eq!(a.findings[0].determination, hc::Determination::NotVerified);
}
#[test]
fn mandatory_missing_requires_current_evidence_and_known_applicability() {
    let (cb, fb, pb) = baselines();
    let mut d = dep(None);
    let a = analysis(&cb, &fb, &pb, &[d.clone()]);
    assert!(
        a.findings
            .iter()
            .any(|f| f.determination == hc::Determination::ConfirmedMissing)
    );
    d.evidence_valid = false;
    assert!(
        !analysis(&cb, &fb, &pb, &[d.clone()])
            .findings
            .iter()
            .any(|f| f.determination == hc::Determination::ConfirmedMissing)
    );
    d.evidence_valid = true;
    d.input.applicability = hc::Applicability::Unknown;
    assert!(
        !analysis(&cb, &fb, &pb, &[d])
            .findings
            .iter()
            .any(|f| f.determination == hc::Determination::ConfirmedMissing)
    );
}
#[test]
fn optional_reference_circuit_never_becomes_mandatory_missing() {
    let (cb, fb, pb) = baselines();
    for class in [
        hc::Classification::Optional,
        hc::Classification::Recommended,
        hc::Classification::ReferenceDesignOnly,
    ] {
        let mut d = dep(None);
        d.input.classification = class;
        let a = analysis(&cb, &fb, &pb, &[d]);
        let f = a
            .findings
            .iter()
            .find(|f| f.category == "INTERFACE")
            .unwrap();
        assert_eq!(f.finding_type, "POTENTIAL_DESIGN_IMPROVEMENT");
        assert_eq!(f.determination, hc::Determination::NotApplicable);
        assert_eq!(a.metrics.confirmed_missing, 0);
    }
}
#[test]
fn explicit_manufacturer_resolution_suppresses_investigation_and_conflicts_stay_unknown() {
    let (cb, fb, pb) = baselines();
    let mut d = dep(Some("FUNC:POWER:SEL-001"));
    d.input.implementation_status = hc::ImplementationStatus::Implemented;
    d.input.implementation_type = hc::ImplementationType::IntegratedFunction;
    let a = analysis(&cb, &fb, &pb, &[d.clone()]);
    assert!(
        !a.findings
            .iter()
            .any(|f| f.function_id == "FUNC:POWER:SEL-001")
    );
    assert!(!a.functions.iter().any(|f| f.id == "FUNC:HDEP-001"));
    let mut conflict = d.clone();
    conflict.id = "HDEP-002".into();
    conflict.input.implementation_status = hc::ImplementationStatus::NotImplemented;
    let a = analysis(&cb, &fb, &pb, &[d, conflict]);
    let f = a
        .findings
        .iter()
        .find(|f| f.function_id == "FUNC:POWER:SEL-001")
        .unwrap();
    assert_eq!(f.determination, hc::Determination::NotVerified);
    assert!(f.description.contains("Conflicting"));
}
#[test]
fn optional_blocks_and_unknown_conditions_are_excluded_from_missing_claims() {
    let (mut cb, mut fb, pb) = baselines();
    cb.allocations.clear();
    fb.blocks[0].input.necessity = f::Necessity::Optional;
    let a = analysis(&cb, &fb, &pb, &[]);
    assert_eq!(a.metrics.required_functions, 2); // Power implementation and conditional battery protection.
    assert_eq!(a.metrics.confirmed_missing, 0);
    fb.blocks[0].input.necessity = f::Necessity::ConditionallyRequired;
    let a = analysis(&cb, &fb, &pb, &[]);
    assert_eq!(a.functions[0].applicability, hc::Applicability::Unknown);
    assert_eq!(a.metrics.missing, 0);
}
#[test]
fn interface_protocol_does_not_prove_external_chip_is_missing() {
    let (cb, mut fb, pb) = baselines();
    for protocol in [
        "CAN", "CAN_FD", "ETHERNET", "USB", "I2C", "LVDS", "RF", "SWD", "CLOCK", "RESET", "ADC",
    ] {
        fb.interfaces=vec![serde_json::from_value(json!({"id":"IF-001","source_block_id":"BLOCK-001","target_block_id":"BLOCK-001","interface_type":protocol,"direction":"BIDIRECTIONAL","description":"Synthetic topology","parameters":[],"evidence_ids":[],"assumptions":[],"origin":"ENGINEER_ADDED","status":"APPROVED","revision":1})).unwrap()];
        let a = analysis(&cb, &fb, &pb, &[]);
        let finding = a
            .findings
            .iter()
            .find(|f| !f.interface_ids.is_empty())
            .unwrap();
        assert_eq!(finding.applicability, hc::Applicability::Unknown);
        assert_eq!(finding.determination, hc::Determination::NotVerified);
    }
}
#[test]
fn root_cause_groups_same_documented_rail_but_not_unrelated_functions() {
    let (cb, fb, pb) = baselines();
    let mut a = dep(None);
    a.input.name = "Required rail regulator".into();
    a.input.category = "POWER".into();
    a.input.power_rail_ids = vec!["RAIL-001".into()];
    let mut b = a.clone();
    b.id = "HDEP-002".into();
    b.input.requirement_ids = vec!["REQ-002".into()];
    let mut result = analysis(&cb, &fb, &pb, &[a, b]);
    for (n, f) in result.findings.iter_mut().enumerate() {
        f.id = format!("GAP-{n:03}");
    }
    he::group_findings(&mut result);
    assert_eq!(result.groups.len(), 1);
    let root = result
        .findings
        .iter()
        .find(|f| f.id == result.groups[0].root_finding_id)
        .unwrap();
    assert!(
        root.requirement_ids.contains(&"REQ-001".into())
            && root.requirement_ids.contains(&"REQ-002".into())
    );
    assert_eq!(result.groups[0].related_finding_ids.len(), 1);
}
#[test]
fn cached_rules_never_reuse_human_approvals() {
    let (cb, fb, pb) = baselines();
    let mut old = analysis(&cb, &fb, &pb, &[]);
    old.findings[0].review_status = hc::ReviewStatus::ConfirmedByEngineer;
    old.findings[0].resolution_status = hc::ResolutionStatus::AcceptedRisk;
    let c = he::Context {
        component: &cb,
        functional: &fb,
        power: &pb,
        requirements: &[],
        verification: &[],
        dependencies: &[],
    };
    let fresh = he::analyze_incremental(&c, Some(&old));
    assert_eq!(
        fresh.findings[0].review_status,
        hc::ReviewStatus::PendingReview
    );
    assert_eq!(
        fresh.findings[0].resolution_status,
        hc::ResolutionStatus::Open
    );
}

#[test]
fn newly_implemented_function_waits_for_verification_before_closure() {
    let (cb, fb, pb) = baselines();
    let mut d = dep(None);
    let old = analysis(&cb, &fb, &pb, &[d.clone()]);
    d.input.implementation_status = hc::ImplementationStatus::Implemented;
    let mut fresh = analysis(&cb, &fb, &pb, &[d]);
    he::reconcile_previous(&mut fresh, &old, &[]);
    let f = fresh
        .findings
        .iter()
        .find(|f| f.function_id == "FUNC:HDEP-001")
        .unwrap();
    assert_eq!(
        f.resolution_status,
        hc::ResolutionStatus::ImplementedPendingVerification
    );
    assert_eq!(f.determination, hc::Determination::NotVerified);
    let pass = v::Result {
        id: "VER-001".into(),
        requirement_id: "REQ-001".into(),
        plan_id: "VPLAN-001".into(),
        method: v::Method::Analysis,
        scope: v::Scope::FunctionalBlockLevel,
        outcome: v::Outcome::Pass,
        execution_state: "COMPLETED".into(),
        summary: "Synthetic verified function".into(),
        checks: vec![],
        evidence_ids: vec!["CEVID-001".into()],
        calculation_ids: vec![],
        assumptions: vec![],
        limitations: vec![],
        dependency_fingerprint: "test".into(),
        reviewed_status: v::ReviewStatus::Reviewed,
        created_at: "test".into(),
    };
    he::reconcile_previous(&mut fresh, &old, std::slice::from_ref(&pass)); // Already pending entry requires a fresh run, not in-place promotion.
    assert_eq!(
        fresh
            .findings
            .iter()
            .find(|f| f.function_id == "FUNC:HDEP-001")
            .unwrap()
            .resolution_status,
        hc::ResolutionStatus::ImplementedPendingVerification
    );
    let mut clean = fresh.clone();
    clean.findings.retain(|f| f.function_id != "FUNC:HDEP-001");
    he::reconcile_previous(&mut clean, &old, std::slice::from_ref(&pass));
    assert_eq!(
        clean
            .findings
            .iter()
            .find(|f| f.function_id == "FUNC:HDEP-001")
            .unwrap()
            .resolution_status,
        hc::ResolutionStatus::Resolved
    );
    let mut not_app = old.clone();
    not_app
        .functions
        .iter_mut()
        .filter(|f| f.id == "FUNC:HDEP-001")
        .for_each(|f| {
            f.applicability = hc::Applicability::NotApplicable;
            f.implementation_status = hc::ImplementationStatus::NotApplicable;
        });
    not_app.findings.clear();
    he::reconcile_previous(&mut not_app, &old, &[]);
    assert_eq!(
        not_app.findings[0].resolution_status,
        hc::ResolutionStatus::Resolved
    );
}

#[test]
fn rechargeable_battery_creates_a_protection_investigation_without_claiming_missing_hardware() {
    let (cb, fb, pb) = baselines();
    let requirements = [requirement(
        "Rechargeable Li-ion battery",
        "BATTERY",
        json!({"kind":"BOOLEAN","value":true}),
        "",
    )];
    let result = he::analyze(&he::Context {
        component: &cb,
        functional: &fb,
        power: &pb,
        requirements: &requirements,
        verification: &[],
        dependencies: &[],
    });
    let f = result
        .findings
        .iter()
        .find(|f| f.category == "PROTECTION")
        .expect("Protection investigation");
    assert_eq!(f.determination, hc::Determination::NotVerified);
    assert_eq!(result.metrics.confirmed_missing, 0);
}

#[test]
fn backend_metrics_distinguish_unallocated_blocks_from_physical_missing_and_integrated_implementation()
 {
    let (mut cb, mut fb, pb) = baselines();
    cb.allocations.clear();
    let a = analysis(&cb, &fb, &pb, &[]);
    assert_eq!(a.metrics.required_functional_blocks, 1);
    assert_eq!(a.metrics.unallocated_required_blocks, 1);
    assert_eq!(a.metrics.confirmed_missing, 0);
    let mut integrated = dep(Some("FUNC:BLOCK-001"));
    integrated.input.classification = hc::Classification::ConditionallyMandatory;
    integrated.input.implementation_status = hc::ImplementationStatus::Implemented;
    integrated.input.implementation_type = hc::ImplementationType::IntegratedFunction;
    let a = analysis(&cb, &fb, &pb, &[integrated]);
    assert_eq!(a.metrics.implemented_required_blocks, 1);
    assert_eq!(a.metrics.unallocated_required_blocks, 0);
    fb.blocks[0].input.necessity = f::Necessity::Optional;
    assert_eq!(
        analysis(&cb, &fb, &pb, &[])
            .metrics
            .required_functional_blocks,
        0
    );
}
#[test]
fn battery_protection_is_chemistry_aware_and_enumerates_lithium_modes() {
    let (cb, fb, mut pb) = baselines();
    for (chemistry, expected) in [
        (p::Chemistry::LiIon, true),
        (p::Chemistry::LiPo, true),
        (p::Chemistry::LiFePo4, true),
        (p::Chemistry::PrimaryLithium, false),
        (p::Chemistry::Nimh, false),
        (p::Chemistry::Other, false),
    ] {
        for r in &mut pb.records {
            if let p::Entity::Battery(b) = &mut r.entity {
                b.chemistry = chemistry;
            }
        }
        let a = analysis(&cb, &fb, &pb, &[]);
        let protection = a
            .functions
            .iter()
            .find(|f| f.id == "FUNC:BATTERY_PROTECTION");
        assert_eq!(protection.is_some(), expected, "{chemistry:?}");
        if let Some(f) = protection {
            assert_eq!(
                f.protection_functions,
                vec![
                    "OVERCHARGE",
                    "OVERDISCHARGE",
                    "OVERCURRENT",
                    "SHORT_CIRCUIT"
                ]
            );
            assert_eq!(
                f.implementation_status,
                hc::ImplementationStatus::NotVerified
            );
        }
    }
    pb.records
        .retain(|r| !matches!(r.entity, p::Entity::Battery(_)));
    for title in [
        "non-rechargeable primary lithium coin cell",
        "non rechargeable lithium battery",
        "primary lithium battery",
    ] {
        let req = [requirement(
            title,
            "BATTERY",
            json!({"kind":"BOOLEAN","value":true}),
            "",
        )];
        let a = he::analyze(&he::Context {
            component: &cb,
            functional: &fb,
            power: &pb,
            requirements: &req,
            verification: &[],
            dependencies: &[],
        });
        assert!(
            !a.functions
                .iter()
                .any(|f| f.id == "FUNC:BATTERY_PROTECTION")
        );
        assert!(
            a.functions
                .iter()
                .any(|f| f.id == "FUNC:PRIMARY_BATTERY_SAFETY")
        );
    }
}
