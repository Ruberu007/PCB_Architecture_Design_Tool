use pcb_domain::traceability::{self as t, engine as e, *};
use serde_json::json;
fn n(kind: ArtifactType, id: &str) -> Node {
    Node {
        id: t::node_id(kind, id),
        project_id: "project".into(),
        artifact_type: kind,
        artifact_id: id.into(),
        artifact_version: "1".into(),
        title: id.into(),
        summary: id.into(),
        lifecycle_status: "CURRENT".into(),
        source_baseline_id: Some("BASE-1".into()),
        data: json!({}),
    }
}
fn edge(a: &Node, b: &Node, r: Relationship) -> Edge {
    Edge {
        id: format!("TRACE:{}:{}:{r:?}", a.id, b.id),
        project_id: "project".into(),
        source_node_id: a.id.clone(),
        target_node_id: b.id.clone(),
        source_version: a.artifact_version.clone(),
        target_version: b.artifact_version.clone(),
        relationship_type: r,
        origin: Origin::ExistingDomainRelationship,
        review_status: ReviewStatus::SystemDerived,
        source_record_ids: vec!["SOURCE-1".into()],
        evidence_ids: vec![],
        rationale: "Synthetic relationship".into(),
        created_at: "test".into(),
        updated_at: "test".into(),
    }
}
fn graph() -> Graph {
    use ArtifactType as N;
    use Relationship as R;
    let req = n(N::Requirement, "REQ-001");
    let block = n(N::FunctionalBlock, "BLOCK-001");
    let sel = n(N::ComponentSelection, "SEL-001");
    let ev = n(N::EngineeringEvidence, "EVID-001");
    let source = n(N::ManufacturerSource, "SRC-001");
    let plan = n(N::VerificationPlan, "PLAN-001");
    let check = n(N::VerificationCheck, "CHECK-001");
    let mut result = n(N::VerificationResult, "VER-001");
    result.data = json!({"outcome":"FAIL"});
    let arch = n(N::SystemArchitecture, "ARCH-001");
    let edges = vec![
        edge(&req, &arch, R::AllocatedTo),
        edge(&req, &block, R::AllocatedTo),
        edge(&block, &sel, R::ImplementedBy),
        edge(&sel, &ev, R::SupportedByEvidence),
        edge(&ev, &source, R::ReferencesSource),
        edge(&req, &plan, R::VerifiedBy),
        edge(&plan, &check, R::ResultedIn),
        edge(&req, &check, R::VerifiedBy),
        edge(&check, &result, R::ResultedIn),
    ];
    Graph {
        project_id: "project".into(),
        nodes: vec![req, block, sel, ev, source, plan, check, result, arch],
        edges,
        baseline_context: json!({"consistent":true}),
        graph_version: VERSION.into(),
        fingerprint: "test".into(),
        status: "CURRENT".into(),
        generated_at: "test".into(),
        reused_node_ids: vec![],
    }
}
fn link(a: &Node, b: &Node, r: Relationship) -> LinkInput {
    LinkInput {
        source_node_id: a.id.clone(),
        target_node_id: b.id.clone(),
        source_version: a.artifact_version.clone(),
        target_version: b.artifact_version.clone(),
        relationship_type: r,
        evidence_ids: vec![],
        rationale: "Explicit synthetic manual association".into(),
    }
}
#[test]
fn traceability_is_independent_of_failed_verification() {
    let a = e::assess(graph());
    assert_eq!(a.matrix.len(), 1);
    assert_eq!(a.matrix[0].traceability_status, TraceStatus::Traceable);
    assert_eq!(a.matrix[0].verification_outcomes[0].1, "FAIL");
    assert_eq!(a.coverage.current_traceability_percent, Some(100.));
    assert!(!a.issues.iter().any(|i| i.description.contains("FAIL")));
}
#[test]
fn directions_multiple_paths_and_provenance_are_preserved() {
    let g = graph();
    let f = e::traverse(
        &g,
        "REQUIREMENT:REQ-001",
        Direction::Forward,
        8,
        100,
        0,
        false,
    );
    assert!(
        f.paths
            .iter()
            .any(|p| p.end_node == "MANUFACTURER_SOURCE:SRC-001")
    );
    assert_eq!(
        f.paths
            .iter()
            .filter(|p| p.end_node == "VERIFICATION_RESULT:VER-001")
            .count(),
        2
    );
    assert!(f.paths.iter().all(|p| !p.provenance.is_empty()));
    let b = e::traverse(
        &g,
        "COMPONENT_SELECTION:SEL-001",
        Direction::Backward,
        8,
        100,
        0,
        false,
    );
    assert!(b.paths.iter().any(|p| p.end_node == "REQUIREMENT:REQ-001"));
    assert_eq!(
        e::traverse(&g, "missing", Direction::Forward, 8, 100, 0, false)
            .paths
            .len(),
        0
    );
}
#[test]
fn cycles_are_valid_but_paths_are_bounded_and_paginated() {
    let mut g = graph();
    let a = n(ArtifactType::FunctionalBlock, "A");
    let b = n(ArtifactType::FunctionalBlock, "B");
    g.edges.extend([
        edge(&a, &b, Relationship::DependsOn),
        edge(&b, &a, Relationship::DependsOn),
    ]);
    g.nodes.extend([a.clone(), b]);
    let result = e::traverse(&g, &a.id, Direction::Both, 12, 500, 0, false);
    assert!(result.paths.len() <= 2);
    let page = e::traverse(
        &g,
        "REQUIREMENT:REQ-001",
        Direction::Forward,
        12,
        2,
        0,
        false,
    );
    assert_eq!(page.paths.len(), 2);
    assert!(page.truncated);
    assert_eq!(page.next_offset, Some(2));
    let next = e::traverse(
        &g,
        "REQUIREMENT:REQ-001",
        Direction::Forward,
        12,
        2,
        2,
        false,
    );
    assert_ne!(page.paths[0].edge_sequence, next.paths[0].edge_sequence);
}
#[test]
fn manual_links_validate_types_versions_project_duplicates_and_evidence() {
    let mut g = graph();
    assert!(
        e::validate_link(
            &g,
            &link(&g.nodes[0], &g.nodes[1], Relationship::AllocatedTo)
        )
        .is_err()
    );
    assert!(
        e::validate_link(&g, &link(&g.nodes[0], &g.nodes[3], Relationship::PoweredBy)).is_err()
    );
    let mut input = link(&g.nodes[1], &g.nodes[1], Relationship::DependsOn);
    assert!(e::validate_link(&g, &input).is_err());
    input = link(&g.nodes[1], &g.nodes[2], Relationship::RelatedTo);
    assert!(e::validate_link(&g, &input).is_ok());
    input.source_version = "old".into();
    assert!(e::validate_link(&g, &input).is_err());
    input.source_version = "1".into();
    input.evidence_ids = vec!["INVENTED".into()];
    assert!(e::validate_link(&g, &input).is_err());
    input.evidence_ids.clear();
    g.nodes[2].project_id = "other".into();
    assert!(e::validate_link(&g, &input).is_err());
}
#[test]
fn pending_rejected_stale_and_broken_edges_do_not_count_as_current_coverage() {
    for status in [
        ReviewStatus::PendingReview,
        ReviewStatus::Rejected,
        ReviewStatus::Stale,
    ] {
        let mut g = graph();
        g.edges[1].review_status = status;
        let a = e::assess(g);
        assert_ne!(a.matrix[0].traceability_status, TraceStatus::Traceable);
        assert!(a.matrix[0].component_selection_ids.is_empty());
    }
    let mut g = graph();
    g.nodes[1].artifact_version = "2".into();
    let a = e::assess(g);
    assert!(a.coverage.stale_links > 0);
    assert_eq!(a.matrix[0].traceability_status, TraceStatus::Stale);
    let mut g = graph();
    g.nodes
        .retain(|n| n.artifact_type != ArtifactType::EngineeringEvidence);
    let a = e::assess(g);
    assert!(a.coverage.broken_links > 0);
    assert!(a.matrix[0].evidence_ids.is_empty());
}
#[test]
fn untraceable_and_zero_requirement_denominators_are_explicit() {
    let mut g = graph();
    g.nodes.push(n(ArtifactType::Requirement, "REQ-002"));
    let a = e::assess(g);
    assert_eq!(a.coverage.approved_requirements, 2);
    assert_eq!(a.coverage.untraceable, 1);
    let mut g = graph();
    g.nodes
        .retain(|n| n.artifact_type != ArtifactType::Requirement);
    g.edges.clear();
    let a = e::assess(g);
    assert_eq!(a.coverage.current_traceability_percent, None);
    assert_eq!(a.coverage.orphan_components, 1);
}
#[test]
fn shared_architecture_never_allocates_every_component_to_every_requirement() {
    let mut g = graph();
    let req = n(ArtifactType::Requirement, "REQ-002");
    g.edges
        .push(edge(&req, &g.nodes[8], Relationship::AllocatedTo));
    g.nodes.push(req);
    g.edges
        .push(edge(&g.nodes[8], &g.nodes[1], Relationship::ImplementedBy));
    let a = e::assess(g);
    let r = a
        .matrix
        .iter()
        .find(|r| r.requirement_id == "REQ-002")
        .unwrap();
    assert!(r.component_selection_ids.is_empty());
}
#[test]
fn nonphysical_implementation_does_not_require_an_ic() {
    let mut g = graph();
    let mut external = n(ArtifactType::Other, "INSPECTION-001");
    external.data = json!({"traceability_implementation":true,"description":"Reviewed enclosure implementation record"});
    g.edges.retain(|e| {
        e.relationship_type != Relationship::AllocatedTo
            && e.relationship_type != Relationship::ImplementedBy
    });
    g.edges
        .push(edge(&g.nodes[0], &external, Relationship::ImplementedBy));
    g.edges.push(edge(
        &external,
        &g.nodes[3],
        Relationship::SupportedByEvidence,
    ));
    g.nodes.push(external);
    let a = e::assess(g);
    assert_eq!(a.matrix[0].traceability_status, TraceStatus::Traceable);
    assert!(a.matrix[0].component_selection_ids.is_empty());
}
#[test]
fn supporting_components_have_purpose_without_direct_requirements() {
    let mut g = graph();
    let support = n(ArtifactType::ComponentSelection, "SUPPORT");
    g.edges
        .push(edge(&g.nodes[2], &support, Relationship::DependsOn));
    g.nodes.push(support);
    let a = e::assess(g);
    assert_eq!(
        a.justifications
            .iter()
            .find(|j| j.selection_id == "SUPPORT")
            .unwrap()
            .status,
        "JUSTIFIED"
    );
}
#[test]
fn dry_run_impact_classifies_uncertainty_and_preserves_outcomes() {
    let g = graph();
    let before = serde_json::to_string(&g).unwrap();
    let impact = e::impact(
        &g,
        ImpactInput {
            source_node_id: "COMPONENT_SELECTION:SEL-001".into(),
            source_version: "1".into(),
            proposed_change_type: ChangeType::ComponentChange,
            proposed_change_description: "Replace synthetic selected ADC; do not execute".into(),
            analysis_depth: 8,
        },
    )
    .unwrap();
    assert!(impact.affected_requirements.contains(&"REQ-001".into()));
    assert!(
        impact
            .affected_artifacts
            .iter()
            .any(|a| a.impact_type == "POTENTIAL_IMPACT")
    );
    assert!(
        impact
            .affected_artifacts
            .iter()
            .any(|a| a.impact_type == "DIRECT_IMPACT")
    );
    assert_eq!(impact.status, "DRY_RUN_REVIEW_REQUIRED");
    assert_eq!(serde_json::to_string(&g).unwrap(), before);
}
#[test]
fn every_registry_relationship_is_explicit_and_wrong_endpoint_pairs_fail() {
    use ArtifactType as N;
    use Relationship as R;
    assert!(e::allowed(
        R::ResolvedBy,
        N::CompletenessFinding,
        N::CompletenessResolutionPlan
    ));
    assert!(!e::allowed(
        R::ResolvedBy,
        N::Requirement,
        N::ComponentSelection
    ));
    assert!(e::allowed(
        R::ReferencesSource,
        N::EngineeringEvidence,
        N::ManufacturerSource
    ));
    assert!(!e::allowed(
        R::VerifiedBy,
        N::ComponentIdentity,
        N::VerificationResult
    ));
}

#[test]
fn conflicting_supersession_requires_review_without_banning_dependency_cycles() {
    let mut g = graph();
    let a = n(ArtifactType::FunctionalBlock, "A");
    let b = n(ArtifactType::FunctionalBlock, "B");
    g.edges.extend([
        edge(&a, &b, Relationship::Supersedes),
        edge(&b, &a, Relationship::Supersedes),
    ]);
    g.nodes.extend([a, b]);
    let result = e::assess(g);
    assert_eq!(
        result
            .issues
            .iter()
            .filter(|i| i.issue_type == "CONFLICTING_RELATIONSHIP")
            .count(),
        2
    );
    assert!(
        result
            .graph
            .edges
            .iter()
            .filter(|e| e.relationship_type == Relationship::Supersedes)
            .all(|e| e.review_status == ReviewStatus::NeedsClarification)
    );
}
