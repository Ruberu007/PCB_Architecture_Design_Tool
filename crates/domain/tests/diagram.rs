use pcb_domain::{
    diagram::*,
    traceability::{self as t, *},
};
use serde_json::json;
fn node(k: ArtifactType, id: &str) -> t::Node {
    t::Node {
        id: t::node_id(k, id),
        project_id: "p".into(),
        artifact_type: k,
        artifact_id: id.into(),
        artifact_version: "1".into(),
        title: id.into(),
        summary: "".into(),
        lifecycle_status: "CURRENT".into(),
        source_baseline_id: Some("B1".into()),
        data: json!({}),
    }
}
fn graph() -> t::Graph {
    use ArtifactType as A;
    let nodes = vec![
        node(A::FunctionalBlock, "F1"),
        node(A::FunctionalBlock, "F2"),
        node(A::ComponentSelection, "C1"),
        node(A::ComponentSelection, "C2"),
        node(A::PowerSource, "S"),
        node(A::PowerRail, "R"),
        node(A::PowerLoad, "L"),
        node(A::InterBlockInterface, "I"),
    ];
    let mut edges = vec![];
    for (a, b, r) in [
        (0, 2, Relationship::ImplementedBy),
        (0, 3, Relationship::ImplementedBy),
        (1, 2, Relationship::ImplementedBy),
        (5, 4, Relationship::PoweredBy),
        (6, 5, Relationship::PoweredBy),
        (0, 7, Relationship::InterfacesWith),
        (7, 1, Relationship::InterfacesWith),
    ] {
        edges.push(t::Edge {
            id: format!("E{a}-{b}"),
            project_id: "p".into(),
            source_node_id: nodes[a].id.clone(),
            target_node_id: nodes[b].id.clone(),
            source_version: "1".into(),
            target_version: "1".into(),
            relationship_type: r,
            origin: Origin::ExistingDomainRelationship,
            review_status: ReviewStatus::SystemDerived,
            source_record_ids: vec!["SOURCE".into()],
            evidence_ids: vec![],
            rationale: "Authoritative relationship".into(),
            created_at: "test".into(),
            updated_at: "test".into(),
        });
    }
    t::Graph {
        project_id: "p".into(),
        nodes,
        edges,
        baseline_context: json!({}),
        graph_version: VERSION.into(),
        fingerprint: "fp".into(),
        status: "CURRENT".into(),
        generated_at: "test".into(),
        reused_node_ids: vec![],
    }
}
fn diagram(kind: DiagramType) -> Diagram {
    generate(&t::engine::assess(graph()), kind, "D1".into(), 1, None)
}
#[test]
fn many_to_many_allocation_never_duplicates_physical_parts() {
    let d = diagram(DiagramType::ComponentArchitecture);
    assert_eq!(
        d.nodes
            .iter()
            .filter(|n| n.node_type == "SELECTED_COMPONENT")
            .count(),
        2
    );
    assert_eq!(
        d.edges
            .iter()
            .filter(|e| e.label == "IMPLEMENTED_BY")
            .count(),
        3
    );
    assert!(
        d.edges
            .iter()
            .filter(|e| e.label == "IMPLEMENTED_BY")
            .all(|e| e.edge_type == "ANNOTATION")
    );
    assert_eq!(validate(&d, &graph()).status, "VALID");
}
#[test]
fn regeneration_preserves_manual_layout_and_annotations() {
    let a = t::engine::assess(graph());
    let mut d = diagram(DiagramType::SystemOverview);
    d.layout.positions.values_mut().next().unwrap().x = -123.0;
    d.layout.annotations.push(Annotation {
        id: "N1".into(),
        text: "Unknown power remains unknown".into(),
        position: Position {
            x: 10.,
            y: 10.,
            width: 200.,
            height: 50.,
        },
    });
    let next = generate(&a, d.diagram_type, d.id.clone(), 2, Some(&d));
    assert_eq!(
        serde_json::to_value(d.layout).unwrap(),
        serde_json::to_value(next.layout).unwrap()
    );
}
#[test]
fn missing_cross_project_stale_and_forged_edges_are_rejected() {
    let mut d = diagram(DiagramType::SystemOverview);
    let g = graph();
    d.project_id = "other".into();
    assert_eq!(validate(&d, &g).status, "INVALID");
    d.project_id = "p".into();
    d.source_fingerprint = "old".into();
    assert_eq!(validate(&d, &g).status, "STALE");
    d.source_fingerprint = "fp".into();
    d.edges[0].source_artifact_reference.rationale = "fabricated".into();
    assert_eq!(validate(&d, &g).status, "INVALID");
}
#[test]
fn hierarchy_cycle_and_duplicate_relationship_are_invalid() {
    let mut d = diagram(DiagramType::SystemOverview);
    let a = d.nodes[0].id.clone();
    let b = d.nodes[1].id.clone();
    d.nodes[0].parent_node_id = Some(b);
    d.nodes[1].parent_node_id = Some(a);
    assert_eq!(validate(&d, &graph()).status, "INVALID");
    d.nodes[0].parent_node_id = None;
    d.nodes[1].parent_node_id = None;
    d.edges.push(d.edges[0].clone());
    assert_eq!(validate(&d, &graph()).status, "INVALID");
}
#[test]
fn layout_bounds_and_group_cycles_are_checked() {
    let d = diagram(DiagramType::SystemOverview);
    let mut l = d.layout.clone();
    l.positions.values_mut().next().unwrap().width = 0.;
    assert!(validate_layout(&l, &d).is_err());
    let mut l = d.layout.clone();
    l.groups = vec![PresentationGroup {
        id: "g".into(),
        name: "Cycle".into(),
        parent_id: Some("g".into()),
        artifact_ids: vec![],
    }];
    assert!(validate_layout(&l, &d).is_err());
    l.groups[0].parent_id = None;
    assert!(validate_layout(&l, &d).is_ok());
    l.viewport["x"] = json!("invalid");
    assert!(validate_layout(&l, &d).is_err());
}
#[test]
fn power_layout_follows_sources_and_unknown_data_is_preserved() {
    let mut g = graph();
    g.nodes
        .iter_mut()
        .find(|n| n.artifact_id == "L")
        .unwrap()
        .data = json!({"typical_current":null,"origin":"UNKNOWN"});
    let mut d = generate(
        &t::engine::assess(g),
        DiagramType::PowerDistribution,
        "D".into(),
        1,
        None,
    );
    auto_layout(&mut d, LayoutMode::PowerTree);
    assert!(d.layout.positions["POWER_SOURCE:S"].y < d.layout.positions["POWER_RAIL:R"].y);
    assert!(d.layout.positions["POWER_RAIL:R"].y < d.layout.positions["POWER_LOAD:L"].y);
    assert!(
        d.nodes
            .iter()
            .find(|n| n.artifact.artifact_id == "L")
            .unwrap()
            .artifact
            .data["typical_current"]
            .is_null()
    );
}
#[test]
fn interfaces_preserve_all_parameters_and_never_assume_pass() {
    for kind in [
        "UART", "SPI", "I2C", "CAN", "CAN_FD", "ETHERNET", "USB", "LVDS", "RF", "ANALOG", "CLOCK",
        "RESET", "POWER",
    ] {
        let mut g = graph();
        g.nodes.last_mut().unwrap().data = json!({"input":{"interface_type":kind,"direction":"BIDIRECTIONAL","data_rate":null,"voltage_domain":null}});
        let d = generate(
            &t::engine::assess(g),
            DiagramType::InterfaceArchitecture,
            "D".into(),
            1,
            None,
        );
        let n = d.nodes.iter().find(|n| n.node_type == "INTERFACE").unwrap();
        assert_eq!(n.artifact.data["input"]["interface_type"], kind);
        assert!(n.verification.is_empty());
        assert!(n.artifact.data["input"]["data_rate"].is_null());
    }
}
#[test]
fn integrated_functions_and_unresolved_functions_are_visible() {
    let mut g = graph();
    g.nodes[1].data = json!({"integrated_into":"F1","parent_block_id":"F1"});
    g.nodes.push(node(ArtifactType::FunctionalBlock, "MISSING"));
    let d = generate(
        &t::engine::assess(g),
        DiagramType::FunctionalArchitecture,
        "D".into(),
        1,
        None,
    );
    assert!(d.nodes.iter().any(|n| n.node_type == "INTEGRATED_FUNCTION"));
    assert!(d.nodes.iter().any(|n| n.node_type == "UNRESOLVED_FUNCTION"));
}

#[test]
fn related_check_aggregation_preserves_failure_and_unknown() {
    assert_eq!(aggregate_related_results(&[]), "NOT_VERIFIED");
    assert_eq!(
        aggregate_related_results(&["PASS", "UNKNOWN"]),
        "NOT_VERIFIED"
    );
    assert_eq!(aggregate_related_results(&["PASS", "FAIL"]), "FAIL");
    assert_eq!(aggregate_related_results(&["PASS", "STALE"]), "STALE");
    assert_eq!(aggregate_related_results(&["PASS", "WARNING"]), "WARNING");
    assert_eq!(
        aggregate_related_results(&["NOT_APPLICABLE"]),
        "NOT_APPLICABLE"
    );
    assert_eq!(aggregate_related_results(&["PASS", "PASS"]), "PASS");
}

#[test]
fn wearable_and_daq_synthetic_topologies_support_all_views_without_fake_specs() {
    for (name, functions) in [
        (
            "Wearable panic button",
            vec![
                "Main MCU",
                "LTE Modem",
                "GNSS",
                "BLE",
                "Battery Charging",
                "Power Regulation",
                "SIM Interface",
                "RF Antennas",
                "Programming Interface",
            ],
        ),
        (
            "High-speed DAQ",
            vec![
                "FPGA/SoC",
                "Multichannel ADC",
                "ADC Clocking",
                "Analog Inputs",
                "Ethernet",
                "CAN/CAN-FD",
                "USB",
                "GNSS",
                "Storage",
                "Power Regulation",
                "External Sensors",
            ],
        ),
    ] {
        let mut g = graph();
        g.baseline_context = json!({"synthetic_approved_fixture":true,"scenario":name,"manufacturer_specifications":null});
        for (i, title) in functions.iter().enumerate() {
            let mut n = node(ArtifactType::FunctionalBlock, &format!("SCENARIO-{i}"));
            n.title = title.to_string();
            n.data = json!({"input":{"necessity":"REQUIRED"},"engineering_status":"NOT_VERIFIED","manufacturer_specifications":null});
            g.nodes.push(n);
        }
        let a = t::engine::assess(g.clone());
        for kind in [
            DiagramType::SystemOverview,
            DiagramType::FunctionalArchitecture,
            DiagramType::ComponentArchitecture,
            DiagramType::PowerDistribution,
            DiagramType::InterfaceArchitecture,
        ] {
            let d = generate(&a, kind, "D".into(), 1, None);
            assert_eq!(validate(&d, &g).status, "VALID");
            assert!(d.nodes.iter().all(|n| n.verification.is_empty()));
            if kind == DiagramType::FunctionalArchitecture {
                for title in &functions {
                    assert!(d.nodes.iter().any(
                        |n| n.artifact.title == *title && n.node_type == "UNRESOLVED_FUNCTION"
                    ));
                }
            }
        }
    }
}

#[test]
fn large_cyclic_graph_layout_is_bounded_and_repeatable() {
    let mut g = graph();
    for i in 0..250 {
        g.nodes
            .push(node(ArtifactType::FunctionalBlock, &format!("F-LARGE-{i}")));
    }
    let a = t::engine::assess(g.clone());
    let mut d = generate(
        &a,
        DiagramType::FunctionalArchitecture,
        "LARGE".into(),
        1,
        None,
    );
    auto_layout(&mut d, LayoutMode::Hierarchical);
    let before = serde_json::to_value(&d.layout).unwrap();
    auto_layout(&mut d, LayoutMode::Hierarchical);
    assert_eq!(before, serde_json::to_value(&d.layout).unwrap());
    assert!(validate_layout(&d.layout, &d).is_ok());
    assert_eq!(d.nodes.len(), 253);
}
