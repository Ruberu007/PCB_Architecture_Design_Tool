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
#[test]
fn integrated_functions_do_not_multiply_physical_instances_and_many_components_can_share_a_block() {
    let parts = [part()];
    let selections = [selected("SEL-001", "COMP-001", 2)];
    let blocks = [block("BLOCK-001"), block("BLOCK-002")];
    let allocations = [
        allocation("CALLOC-001", &selections[0], "BLOCK-001"),
        allocation("CALLOC-002", &selections[0], "BLOCK-002"),
    ];
    let v = engine::evaluate(&context(&parts, &selections, &blocks, &allocations));
    assert_eq!(v.summary.physical_components, 2);
    assert_eq!(v.summary.component_types, 1);
    assert_eq!(v.summary.implemented, 2);
    assert!(!v.can_approve);
    let mut other = part();
    other.id = "COMP-002".into();
    let parts = [part(), other];
    let selections = [
        selected("SEL-001", "COMP-001", 2),
        selected("SEL-002", "COMP-002", 1),
    ];
    let allocations = [
        allocation("CALLOC-001", &selections[0], "BLOCK-001"),
        allocation("CALLOC-002", &selections[1], "BLOCK-001"),
    ];
    let v = engine::evaluate(&context(&parts, &selections, &blocks, &allocations));
    assert_eq!(v.summary.physical_components, 3);
    assert_eq!(v.completeness[0].selection_ids.len(), 2);
    assert_eq!(v.completeness[1].status, "NOT_IMPLEMENTED");
}
#[test]
fn quantity_duplicate_and_stale_selections_never_silently_validate() {
    let mut s = selected("SEL-001", "COMP-001", 0);
    assert!(sel::selection_input(&s.input).is_err());
    s.input.quantity = 2;
    assert!(sel::selection_input(&s.input).is_ok());
    let parts = [part()];
    let selections = [s.clone(), selected("SEL-002", "COMP-001", 1)];
    let v = engine::evaluate(&context(&parts, &selections, &[], &[]));
    assert!(
        v.issues
            .iter()
            .any(|i| i.issue_type == "CONFLICTING_SELECTION" && !i.waivable)
    );
    s.upstream_stamp = "old".into();
    let selections = [s];
    let v = engine::evaluate(&context(&parts, &selections, &[], &[]));
    assert!(
        v.issues
            .iter()
            .any(|i| i.key == "STALE:SEL-001" && !i.waivable)
    );
}
#[test]
fn mandatory_failure_remains_critical_with_a_separate_controlled_exception() {
    let parts = [part()];
    let selections = [selected("SEL-001", "COMP-001", 1)];
    let blocks = [block("BLOCK-001")];
    let allocations = [allocation("CALLOC-001", &selections[0], "BLOCK-001")];
    let evaluation = Evaluation {
        id: "CEVAL-001".into(),
        component_id: "COMP-001".into(),
        functional_block_id: "BLOCK-001".into(),
        fingerprint: "upstream".into(),
        status: "CURRENT".into(),
        suitability: Suitability::Ineligible,
        results: vec![Compatibility {
            id: "CHECK-001".into(),
            component_id: "COMP-001".into(),
            functional_block_id: "BLOCK-001".into(),
            constraint_id: "CRIT-001".into(),
            requirement_ids: vec!["REQ-001".into()],
            parameter: "SUPPLY_VOLTAGE".into(),
            required: Value::Range {
                minimum: 3.,
                maximum: 3.3,
            },
            component_value: Some(Value::Range {
                minimum: 1.8,
                maximum: 2.5,
            }),
            unit: Unit::V,
            status: Status::Fail,
            mandatory: true,
            explanation: "Confirmed operating range failure".into(),
            evidence_ids: vec!["CEVID-001".into()],
            missing_information: vec![],
        }],
        warnings: vec![],
        evaluated_at: "test".into(),
    };
    let evaluations = [evaluation];
    let mut c = context(&parts, &selections, &blocks, &allocations);
    c.evaluations = &evaluations;
    let v = engine::evaluate(&c);
    let exceptions = v
        .issues
        .iter()
        .filter(|i| i.blocking)
        .map(|i| {
            record(
                &format!("EX:{}", i.key),
                sel::ExceptionInput {
                    issue_key: i.key.clone(),
                    exception_type: "TEST".into(),
                    requirement_ids: i.requirement_ids.clone(),
                    selection_id: i.selection_id.clone(),
                    technical_justification: "Controlled synthetic exception".into(),
                    known_risk: "Failure preserved".into(),
                    corrective_action: "Redesign before implementation".into(),
                },
                "technical",
            )
        })
        .collect::<Vec<_>>();
    c.exceptions = &exceptions;
    let v = engine::evaluate(&c);
    assert!(v.can_approve);
    let failure = v
        .issues
        .iter()
        .find(|i| i.key.contains("CRIT-001"))
        .unwrap();
    assert_eq!(failure.severity, sel::Severity::Critical);
    assert_eq!(failure.status, sel::IssueStatus::AcceptedRisk);
    assert!(failure.description.contains("Fail"));
    assert_eq!(evaluations[0].results[0].status, Status::Fail);
}
#[test]
fn power_comparison_scales_quantity_preserves_unknowns_and_detects_differences() {
    let parts = [part()];
    let selections = [selected("SEL-001", "COMP-001", 1)];
    let blocks = [block("BLOCK-001")];
    let allocations = [allocation("CALLOC-001", &selections[0], "BLOCK-001")];
    let records = power_fixture::basic();
    let b = pcb_domain::power::Baseline {
        id: "PBASE-001".into(),
        architecture_id: "PWR-001".into(),
        selected_architecture_id: "SYSARCH-001".into(),
        functional_baseline_id: "FBASE-001".into(),
        fingerprint: "power".into(),
        status: "CURRENT".into(),
        rationale: "Synthetic planning".into(),
        acknowledged: true,
        actor: "TEST".into(),
        approved_at: "test".into(),
        calculation: pcb_domain::power::engine::PowerBudgetService::calculate(
            "PWR-001", &records, 20.,
        ),
        records,
    };
    let evaluation = Evaluation {
        id: "E".into(),
        component_id: "COMP-001".into(),
        functional_block_id: "BLOCK-001".into(),
        fingerprint: "upstream".into(),
        status: "CURRENT".into(),
        suitability: Suitability::ConditionallyEligible,
        results: vec![Compatibility {
            id: "CHECK".into(),
            component_id: "COMP-001".into(),
            functional_block_id: "BLOCK-001".into(),
            constraint_id: "V".into(),
            requirement_ids: vec![],
            parameter: "SUPPLY_VOLTAGE".into(),
            required: Value::Range {
                minimum: 3.,
                maximum: 3.3,
            },
            component_value: Some(Value::Range {
                minimum: 2.7,
                maximum: 3.6,
            }),
            unit: Unit::V,
            status: Status::Pass,
            mandatory: true,
            explanation: "Synthetic voltage".into(),
            evidence_ids: vec![],
            missing_information: vec![],
        }],
        warnings: vec![],
        evaluated_at: "test".into(),
    };
    let mut evaluations = [evaluation];
    let mut parameters = [
        ("CURRENT_TYPICAL", 0.1),
        ("CURRENT_MAXIMUM", 0.2),
        ("CURRENT_PEAK", 0.3),
        ("CURRENT_STARTUP", 0.0),
    ]
    .into_iter()
    .map(|(key, value)| {
        let mut p = parameter(
            key,
            Value::Numeric {
                minimum: None,
                typical: Some(value),
                maximum: Some(value),
            },
            Unit::A,
        );
        p.input.conditions.operating_mode = Some("Synthetic MODE-001".into());
        p.input.conditions.supply_domain = Some("Synthetic LOAD-001".into());
        p
    })
    .collect::<Vec<_>>();
    let mut b = b;
    if let pcb_domain::power::Entity::Profile(p) = &mut b.records[5].entity {
        p.inrush.value = Some(0.);
    }
    let assess = |parameters: &[Parameter], evaluations: &[Evaluation]| {
        let mut c = context(&parts, &selections, &blocks, &allocations);
        c.power = Some(&b);
        c.evaluations = evaluations;
        c.parameters = parameters;
        engine::evaluate(&c)
    };
    let v = assess(&parameters, &evaluations);
    assert_eq!(v.power_impacts[0].status, sel::PowerStatus::NoChange);
    assert_eq!(v.power_impacts[0].rail_ids, vec!["RAIL-001"]);
    assert_eq!(v.power_impacts[0].load_ids, vec!["LOAD-001"]);
    parameters[2].input.value = Value::Numeric {
        minimum: None,
        typical: None,
        maximum: Some(2.),
    };
    assert_eq!(
        assess(&parameters, &evaluations).power_impacts[0].status,
        sel::PowerStatus::ReviewRequired
    );
    parameters[2].review_status = Review::PendingReview;
    assert_eq!(
        assess(&parameters, &evaluations).power_impacts[0].status,
        sel::PowerStatus::NotVerified
    );
    evaluations[0].results[0].status = Status::Fail;
    assert_eq!(
        assess(&parameters, &evaluations).power_impacts[0].status,
        sel::PowerStatus::Conflict
    );
}
#[test]
fn integration_review_is_scoped_to_the_exact_interface_and_instances_are_stable() {
    let parts = [part()];
    let selections = [selected("SEL-001", "COMP-001", 2)];
    let blocks = [block("BLOCK-001"), block("BLOCK-002")];
    let allocations = [
        allocation("CALLOC-001", &selections[0], "BLOCK-001"),
        allocation("CALLOC-002", &selections[0], "BLOCK-002"),
    ];
    let interfaces=[("IFACE-001","UART"),("IFACE-002","SPI")].into_iter().map(|(id,protocol)|serde_json::from_value(json!({"id":id,"source_block_id":"BLOCK-001","target_block_id":"BLOCK-002","interface_type":protocol,"direction":"BIDIRECTIONAL","description":"Synthetic interface; independent review required","parameters":[],"evidence_ids":[],"assumptions":[],"origin":"ENGINEER_ADDED","status":"APPROVED","revision":1})).unwrap()).collect::<Vec<pcb_domain::functional::Interface>>();
    let dependency = record(
        "CDEP-001",
        sel::DependencyInput {
            requirement_key: Some("INTEGRATION:SEL-001:INTERFACE:IFACE-001".into()),
            selection_id: "SEL-001".into(),
            dependency_type: sel::DependencyType::HostCommunication,
            description: "Explicit synthetic UART review only".into(),
            related_block_id: Some("BLOCK-002".into()),
            related_selection_id: None,
            allocation_id: None,
            integrated: true,
            status: sel::IntegrationStatus::Satisfied,
            evidence_ids: vec!["CEVID-001".into()],
            rationale: "Reviewed synthetic integrated implementation".into(),
        },
        &engine::related_stamp("upstream", &selections[0]),
    );
    let dependencies = [dependency];
    let mut c = context(&parts, &selections, &blocks, &allocations);
    c.interfaces = &interfaces;
    c.dependencies = &dependencies;
    let parameters = [
        parameter(
            "INTERFACES",
            Value::List {
                values: vec!["UART".into()],
            },
            Unit::None,
        ),
        parameter(
            "REQUIRES_EXTERNAL_CLOCK",
            Value::Enum {
                value: "REQUIRED".into(),
            },
            Unit::None,
        ),
    ];
    c.parameters = &parameters;
    let v = engine::evaluate(&c);
    assert_eq!(
        v.integration
            .iter()
            .find(|i| i.key.ends_with("IFACE-001"))
            .unwrap()
            .status,
        sel::IntegrationStatus::Satisfied
    );
    assert_eq!(
        v.integration
            .iter()
            .find(|i| i.key.ends_with("IFACE-002"))
            .unwrap()
            .status,
        sel::IntegrationStatus::NotVerified
    );
    assert!(
        v.integration
            .iter()
            .any(|d| d.dependency_type.starts_with("DATASHEET:")
                && d.status == sel::IntegrationStatus::NotVerified
                && d.evidence_ids.contains(&"CEVID-001".into()))
    );
    assert_eq!(v.summary.component_types, 1);
    let physical = sel::instances(&selections[0]);
    assert_eq!(physical.len(), 2);
    assert_ne!(physical[0].id, physical[1].id);
    assert_eq!(physical[0].selection_id, "SEL-001");
    assert_eq!(sel::instances(&selections[0])[0].id, physical[0].id);
}
