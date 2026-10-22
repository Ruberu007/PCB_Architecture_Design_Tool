use pcb_domain::{
    components::{engine::*, *},
    requirements::Confidence,
    research::*,
};
use uuid::Uuid;
fn source() -> EngineeringSource {
    EngineeringSource {
        id: "CSRC-001".into(),
        project_id: Uuid::nil(),
        title: "Synthetic ordering and operating data".into(),
        publisher: Some("Manufacturer Test".into()),
        manufacturer: Some("Manufacturer Test".into()),
        url: "https://manufacturer.example/datasheet.pdf".into(),
        canonical_url: "https://manufacturer.example/datasheet.pdf".into(),
        domain: "manufacturer.example".into(),
        source_type: SourceType::Datasheet,
        trust_tier: TrustTier::Tier1Manufacturer,
        document_number: None,
        document_revision: None,
        publication_date: None,
        retrieved_at: Some("test".into()),
        content_hash: Some("hash".into()),
        status: SourceStatus::ReviewRequired,
        error_summary: None,
        requirement_ids: vec![],
        revision: 1,
        created_at: "test".into(),
        updated_at: "test".into(),
    }
}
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
fn constraint(key: &str, op: Operation, value: Value, unit: Unit) -> Constraint {
    Constraint {
        id: "CRIT-001".into(),
        parameter: key.into(),
        operation: op,
        required: value,
        unit,
        conditions: condition(),
        mandatory: true,
        requirement_ids: vec!["REQ-001".into()],
        origin: "APPROVED_ENGINEERING_DATA".into(),
        rationale: "Synthetic test constraint".into(),
    }
}
#[test]
fn exact_suffixes_and_identity_require_fetched_authoritative_text() {
    let p = part();
    assert_eq!(normalized_mpn(" TEST-16BIT-R1 ").unwrap(), "TEST-16BIT-R1");
    assert_ne!(
        normalized_mpn("TEST-16BIT-R1").unwrap(),
        normalized_mpn("TEST-16BIT-R2").unwrap()
    );
    assert!(normalized_mpn("../https://bad example").is_err());
    let chunk = DocumentChunk {
        index: 0,
        text: "Ordering: TEST-16BIT-R1 package variant".into(),
        locator: EvidenceLocator::default(),
    };
    assert_eq!(
        identity(&p.input, &source(), std::slice::from_ref(&chunk)),
        Identity::IdentityConfirmed
    );
    assert!(!contains_mpn(&chunk.text, "TEST-16BIT"));
    let mut s = source();
    s.content_hash = None;
    assert_eq!(
        identity(&p.input, &s, std::slice::from_ref(&chunk)),
        Identity::IdentityUnconfirmed
    );
    s = source();
    s.trust_tier = TrustTier::Tier4Community;
    assert_eq!(
        identity(&p.input, &s, std::slice::from_ref(&chunk)),
        Identity::IdentityUnconfirmed
    );
    s = source();
    s.manufacturer = Some("Another manufacturer".into());
    assert_eq!(
        identity(&p.input, &s, &[chunk]),
        Identity::ConflictingIdentity
    );
}
#[test]
fn voltage_ranges_and_absolute_maximum_are_independent() {
    let c = constraint(
        "SUPPLY_VOLTAGE",
        Operation::ContainsRange,
        Value::Range {
            minimum: 3.2,
            maximum: 3.4,
        },
        Unit::V,
    );
    let mut p = parameter(
        "SUPPLY_VOLTAGE",
        Value::Range {
            minimum: 2.7,
            maximum: 3.6,
        },
        Unit::V,
    );
    assert_eq!(
        evaluate(
            &part(),
            "BLOCK-001",
            std::slice::from_ref(&c),
            std::slice::from_ref(&p)
        )
        .results[0]
            .status,
        Status::Pass
    );
    p.input.value = Value::Range {
        minimum: 1.7,
        maximum: 1.9,
    };
    assert_eq!(
        evaluate(
            &part(),
            "BLOCK-001",
            std::slice::from_ref(&c),
            std::slice::from_ref(&p)
        )
        .suitability,
        Suitability::Ineligible
    );
    p.input.value = Value::Range {
        minimum: 0.,
        maximum: 4.2,
    };
    p.input.conditions.basis = Basis::AbsoluteMaximum;
    assert_eq!(
        evaluate(&part(), "BLOCK-001", &[c], &[p]).results[0].status,
        Status::NotVerified
    );
}
#[test]
fn typical_current_cannot_supply_a_maximum_limit() {
    let c = constraint(
        "CURRENT_MAXIMUM",
        Operation::AtMost,
        guaranteed_number(0.1),
        Unit::A,
    );
    let mut p = parameter(
        "CURRENT_MAXIMUM",
        Value::Numeric {
            minimum: None,
            typical: Some(25.),
            maximum: None,
        },
        Unit::Ma,
    );
    assert_eq!(
        evaluate(
            &part(),
            "BLOCK-001",
            std::slice::from_ref(&c),
            std::slice::from_ref(&p)
        )
        .results[0]
            .status,
        Status::NotVerified
    );
    p.input.value = Value::Numeric {
        minimum: None,
        typical: Some(25.),
        maximum: Some(80.),
    };
    assert_eq!(
        evaluate(
            &part(),
            "BLOCK-001",
            std::slice::from_ref(&c),
            std::slice::from_ref(&p)
        )
        .results[0]
            .status,
        Status::Pass
    );
    p.input.value = guaranteed_number(200.);
    assert_eq!(
        evaluate(&part(), "BLOCK-001", &[c], &[p]).results[0].status,
        Status::Fail
    );
}
#[test]
fn conditions_units_review_and_conflicts_never_silently_pass() {
    let c = constraint(
        "CURRENT_MAXIMUM",
        Operation::AtMost,
        guaranteed_number(0.1),
        Unit::A,
    );
    let mut p = parameter("CURRENT_MAXIMUM", guaranteed_number(0.05), Unit::A);
    p.input.conditions.operating_mode = Some("Tracking".into());
    assert_eq!(
        evaluate(
            &part(),
            "BLOCK-001",
            std::slice::from_ref(&c),
            std::slice::from_ref(&p)
        )
        .results[0]
            .status,
        Status::NotVerified
    );
    p.input.conditions.operating_mode = None;
    p.review_status = Review::PendingReview;
    assert_eq!(
        evaluate(
            &part(),
            "BLOCK-001",
            std::slice::from_ref(&c),
            std::slice::from_ref(&p)
        )
        .results[0]
            .status,
        Status::NotVerified
    );
    p.review_status = Review::Reviewed;
    let mut other = p.clone();
    other.input.value = guaranteed_number(0.08);
    let e = evaluate(&part(), "BLOCK-001", &[c], &[p, other]);
    assert_eq!(e.results[0].status, Status::NotVerified);
    assert!(e.results[0].explanation.contains("CONFLICTING_EVIDENCE"));
}
#[test]
fn adc_per_channel_aggregate_and_resolution_are_not_interchangeable() {
    let mut c = constraint(
        "ADC_SAMPLE_RATE",
        Operation::AtLeast,
        guaranteed_number(10.),
        Unit::Msps,
    );
    c.conditions.sampling = Sampling::PerChannel;
    let mut p = parameter("ADC_SAMPLE_RATE", guaranteed_number(80.), Unit::Msps);
    p.input.conditions.sampling = Sampling::Aggregate;
    assert_eq!(
        evaluate(
            &part(),
            "BLOCK-001",
            std::slice::from_ref(&c),
            std::slice::from_ref(&p)
        )
        .results[0]
            .status,
        Status::NotVerified
    );
    p.input.conditions.sampling = Sampling::PerChannel;
    assert_eq!(
        evaluate(
            &part(),
            "BLOCK-001",
            std::slice::from_ref(&c),
            std::slice::from_ref(&p)
        )
        .results[0]
            .status,
        Status::Pass
    );
    c.conditions.sampling = Sampling::Unspecified;
    assert_eq!(
        evaluate(&part(), "BLOCK-001", &[c], &[p]).results[0].status,
        Status::NotVerified
    );
    let c = constraint(
        "ADC_RESOLUTION",
        Operation::AtLeast,
        guaranteed_number(16.),
        Unit::Bit,
    );
    let p = parameter("ADC_RESOLUTION", guaranteed_number(12.), Unit::Bit);
    assert_eq!(
        evaluate(&part(), "BLOCK-001", &[c], &[p]).suitability,
        Suitability::Ineligible
    );
}
#[test]
fn interface_presence_is_not_electrical_compatibility() {
    for interface in ["UART", "SPI", "I2C", "USB", "CAN", "CAN_FD", "LVDS", "RF"] {
        let c = constraint(
            "INTERFACES",
            Operation::Includes,
            Value::List {
                values: vec![interface.into()],
            },
            Unit::None,
        );
        let p = parameter(
            "INTERFACES",
            Value::List {
                values: vec![interface.into()],
            },
            Unit::None,
        );
        assert_eq!(
            evaluate(&part(), "BLOCK-001", std::slice::from_ref(&c), &[p]).results[0].status,
            Status::Warning
        );
    }
    let c = constraint(
        "INTERFACES",
        Operation::Includes,
        Value::List {
            values: vec!["CAN_FD".into()],
        },
        Unit::None,
    );
    let p = parameter(
        "INTERFACES",
        Value::List {
            values: vec!["CAN".into()],
        },
        Unit::None,
    );
    assert_eq!(
        evaluate(&part(), "BLOCK-001", &[c], &[p]).results[0].status,
        Status::Fail
    );
}
#[test]
fn temperature_package_and_invalid_units() {
    let c = constraint(
        "OPERATING_TEMPERATURE",
        Operation::ContainsRange,
        Value::Range {
            minimum: -20.,
            maximum: 60.,
        },
        Unit::C,
    );
    let p = parameter(
        "OPERATING_TEMPERATURE",
        Value::Range {
            minimum: -40.,
            maximum: 85.,
        },
        Unit::C,
    );
    assert_eq!(
        evaluate(&part(), "BLOCK-001", &[c], &[p]).results[0].status,
        Status::Pass
    );
    let c = constraint(
        "PACKAGE_DIMENSIONS",
        Operation::DimensionsFit,
        Value::Dimension {
            values: vec![10., 10.],
        },
        Unit::Mm,
    );
    let mut p = parameter(
        "PACKAGE_DIMENSIONS",
        Value::Dimension {
            values: vec![0.8, 0.9],
        },
        Unit::Cm,
    );
    assert_eq!(
        evaluate(
            &part(),
            "BLOCK-001",
            std::slice::from_ref(&c),
            std::slice::from_ref(&p)
        )
        .results[0]
            .status,
        Status::Pass
    );
    p.input.unit = Unit::W;
    assert_eq!(
        evaluate(&part(), "BLOCK-001", &[c], &[p]).results[0].status,
        Status::NotVerified
    );
    assert!(
        Value::Range {
            minimum: 5.,
            maximum: 1.
        }
        .validate(Unit::V)
        .is_err()
    );
}
#[test]
fn quotation_grounding_is_local_numeric_and_condition_specific() {
    let p = parameter(
        "SUPPLY_VOLTAGE",
        Value::Range {
            minimum: 2.7,
            maximum: 3.6,
        },
        Unit::V,
    );
    let chunk = DocumentChunk {
        index: 0,
        text: p.input.excerpt.clone(),
        locator: p.input.locator.clone(),
    };
    assert!(grounded(&p.input, std::slice::from_ref(&chunk)).is_ok());
    let mut input = p.input;
    input.value = Value::Range {
        minimum: 2.7,
        maximum: 4.2,
    };
    assert!(grounded(&input, std::slice::from_ref(&chunk)).is_err());
    input.value = Value::Range {
        minimum: 2.7,
        maximum: 3.6,
    };
    input.conditions.temperature = Some([-40., 85.]);
    assert!(grounded(&input, std::slice::from_ref(&chunk)).is_err());
    input.conditions.temperature = None;
    input.unit = Unit::Mv;
    assert!(grounded(&input, &[chunk]).is_err());
}
#[test]
fn weighted_ranking_cannot_override_a_mandatory_failure_or_unknown() {
    let c = constraint(
        "SUPPLY_VOLTAGE",
        Operation::ContainsRange,
        Value::Range {
            minimum: 3.2,
            maximum: 3.4,
        },
        Unit::V,
    );
    let p = parameter(
        "SUPPLY_VOLTAGE",
        Value::Range {
            minimum: 2.7,
            maximum: 3.6,
        },
        Unit::V,
    );
    let mut pass = evaluate(&part(), "BLOCK-001", std::slice::from_ref(&c), &[p]);
    pass.id = "CEVAL-001".into();
    let fail = evaluate(&part(), "BLOCK-001", &[c], &[]);
    let weights = vec![Weight {
        parameter: "SUPPLY_VOLTAGE".into(),
        weight: 1.,
    }];
    let r = rank(&[pass, fail], &weights).unwrap();
    assert_eq!(r[0].score, Some(100.));
    assert_eq!(r[1].score, None);
    assert!(
        rank(
            &[],
            &[Weight {
                parameter: "POWER".into(),
                weight: f64::NAN
            }]
        )
        .is_err()
    );
}
