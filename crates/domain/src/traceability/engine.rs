use super::*;
use crate::DomainError;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
/// Registry is intentionally explicit. RELATED_TO is advisory and contributes no coverage.
pub fn allowed(r: Relationship, a: ArtifactType, b: ArtifactType) -> bool {
    use ArtifactType as N;
    use Relationship as R;
    match r {
        R::AllocatedTo => {
            a == N::Requirement
                && matches!(b, N::FunctionalBlock | N::SystemArchitecture | N::Other)
        }
        R::ImplementedBy => matches!(
            (a, b),
            (N::FunctionalBlock, N::ComponentSelection)
                | (N::SystemArchitecture, N::FunctionalBlock)
                | (N::Other, N::ComponentSelection)
                | (N::Requirement, N::Other)
        ),
        R::DerivedFrom => {
            matches!(
                a,
                N::SystemArchitecture
                    | N::FunctionalBlock
                    | N::FunctionalDependency
                    | N::Other
                    | N::VerificationPlan
            ) && matches!(
                b,
                N::Requirement | N::SystemArchitecture | N::ReferenceArchitecture | N::Other
            )
        }
        R::DependsOn => {
            matches!(
                a,
                N::FunctionalBlock
                    | N::FunctionalDependency
                    | N::ComponentSelection
                    | N::ComponentIdentity
                    | N::Other
                    | N::PowerLoad
                    | N::PowerRail
                    | N::PowerConversionStage
            ) && matches!(
                b,
                N::FunctionalBlock
                    | N::FunctionalDependency
                    | N::ComponentSelection
                    | N::ComponentIdentity
                    | N::Other
                    | N::PowerLoad
                    | N::PowerRail
                    | N::PowerSource
                    | N::PowerConversionStage
            )
        }
        R::InterfacesWith => {
            matches!(
                a,
                N::FunctionalBlock | N::ComponentSelection | N::InterBlockInterface
            ) && matches!(
                b,
                N::FunctionalBlock | N::ComponentSelection | N::InterBlockInterface
            )
        }
        R::PoweredBy => {
            matches!(
                a,
                N::ComponentSelection
                    | N::FunctionalBlock
                    | N::PowerLoad
                    | N::PowerRail
                    | N::PowerConversionStage
            ) && matches!(
                b,
                N::PowerSource | N::PowerRail | N::PowerConversionStage | N::PowerLoad
            )
        }
        R::SupportedByEvidence => b == N::EngineeringEvidence && a != N::ManufacturerSource,
        R::ReferencesSource => {
            b == N::ManufacturerSource
                && matches!(
                    a,
                    N::EngineeringEvidence
                        | N::ComponentIdentity
                        | N::ReferenceArchitecture
                        | N::Other
                )
        }
        R::VerifiedBy => {
            a == N::Requirement && matches!(b, N::VerificationCheck | N::VerificationPlan)
        }
        R::EvaluatedBy => {
            matches!(
                b,
                N::VerificationCheck | N::VerificationCalculation | N::Other
            ) && a != N::ManufacturerSource
        }
        R::ResultedIn => matches!(
            (a, b),
            (N::VerificationCheck, N::VerificationResult)
                | (N::VerificationPlan, N::VerificationCheck)
                | (N::VerificationResult, N::VerificationIssue)
        ),
        R::HasFinding => {
            b == N::CompletenessFinding
                && matches!(
                    a,
                    N::Requirement
                        | N::ComponentSelection
                        | N::FunctionalBlock
                        | N::InterBlockInterface
                        | N::PowerRail
                )
        }
        R::Affects => matches!(
            a,
            N::CompletenessFinding
                | N::EngineeringDecision
                | N::VerificationIssue
                | N::ComponentAllocation
                | N::Other
        ),
        R::ResolvedBy => matches!(
            (a, b),
            (N::CompletenessFinding, N::CompletenessResolutionPlan)
        ),
        R::ApprovedByDecision => b == N::EngineeringDecision && a != N::ManufacturerSource,
        R::Supersedes => a == b,
        R::RelatedTo => true,
    }
}
pub fn current(e: &Edge) -> bool {
    matches!(
        e.review_status,
        ReviewStatus::SystemDerived | ReviewStatus::Approved
    )
}
pub fn validate_link(g: &Graph, v: &LinkInput) -> Result<(), DomainError> {
    let a = g
        .nodes
        .iter()
        .find(|n| n.id == v.source_node_id)
        .ok_or(DomainError(
            "Source artifact does not exist in this project",
        ))?;
    let b = g
        .nodes
        .iter()
        .find(|n| n.id == v.target_node_id)
        .ok_or(DomainError(
            "Target artifact does not exist in this project",
        ))?;
    if a.project_id != g.project_id || b.project_id != g.project_id {
        return Err(DomainError("Cross-project traceability is prohibited"));
    }
    if a.id == b.id || !allowed(v.relationship_type, a.artifact_type, b.artifact_type) {
        return Err(DomainError(
            "Invalid relationship endpoints or self-relationship",
        ));
    }
    if a.artifact_version != v.source_version
        || b.artifact_version != v.target_version
        || a.lifecycle_status == "STALE"
        || b.lifecycle_status == "STALE"
    {
        return Err(DomainError("Artifact version is stale; refresh the graph"));
    }
    crate::comparison::check_text(&v.rationale, 4000)?;
    if v.evidence_ids.len() > 64
        || v.evidence_ids.iter().any(|id| {
            !g.nodes.iter().any(|n| {
                n.artifact_type == ArtifactType::EngineeringEvidence
                    && n.artifact_id == *id
                    && n.lifecycle_status == "CURRENT"
            })
        })
    {
        return Err(DomainError("Unknown or stale evidence reference"));
    }
    if g.edges.iter().any(|e| {
        e.source_node_id == a.id
            && e.target_node_id == b.id
            && e.relationship_type == v.relationship_type
            && e.review_status != ReviewStatus::Rejected
    }) {
        return Err(DomainError(
            "Equivalent authoritative or proposed relationship already exists",
        ));
    }
    Ok(())
}
/// Bounded breadth-first simple paths. Limits cap examined states as well as output;
/// cycles are legal, but a single path never visits the same node twice.
pub fn traverse(
    g: &Graph,
    start: &str,
    direction: Direction,
    depth: usize,
    limit: usize,
    offset: usize,
    include_noncurrent: bool,
) -> Traversal {
    let depth = depth.clamp(1, 12);
    let limit = limit.clamp(1, 500);
    let offset = offset.min(5000);
    let mut adjacency: BTreeMap<&str, Vec<(&Edge, &str)>> = BTreeMap::new();
    let nodes: BTreeSet<_> = g
        .nodes
        .iter()
        .filter(|n| n.project_id == g.project_id)
        .map(|n| n.id.as_str())
        .collect();
    for e in &g.edges {
        if e.project_id != g.project_id
            || !nodes.contains(e.source_node_id.as_str())
            || !nodes.contains(e.target_node_id.as_str())
            || (!include_noncurrent && !current(e))
        {
            continue;
        }
        if direction != Direction::Backward {
            adjacency
                .entry(&e.source_node_id)
                .or_default()
                .push((e, &e.target_node_id));
        }
        if direction != Direction::Forward {
            adjacency
                .entry(&e.target_node_id)
                .or_default()
                .push((e, &e.source_node_id));
        }
    }
    let mut q = VecDeque::new();
    if nodes.contains(start) {
        q.push_back(Path {
            start_node: start.into(),
            end_node: start.into(),
            node_sequence: vec![start.into()],
            edge_sequence: vec![],
            path_length: 0,
            provenance: vec![],
            status: "CURRENT".into(),
        });
    }
    let mut paths = vec![];
    let mut examined = 0;
    let mut skipped = 0;
    let mut truncated = false;
    while let Some(p) = q.pop_front() {
        if examined >= 20000 {
            truncated = true;
            break;
        }
        examined += 1;
        if p.path_length >= depth {
            if adjacency.get(p.end_node.as_str()).is_some_and(|a| {
                a.iter()
                    .any(|(_, n)| !p.node_sequence.iter().any(|id| id == n))
            }) {
                truncated = true;
            }
            continue;
        }
        for (edge, target) in adjacency.get(p.end_node.as_str()).into_iter().flatten() {
            if p.node_sequence.iter().any(|id| id == target) {
                continue;
            }
            let mut next = p.clone();
            next.end_node = target.to_string();
            next.node_sequence.push(target.to_string());
            next.edge_sequence.push(edge.id.clone());
            next.path_length += 1;
            next.provenance.extend(edge.source_record_ids.clone());
            if !current(edge) {
                let rank = |s: &str| match s {
                    "STALE" => 4,
                    "REJECTED" => 3,
                    "NEEDS_CLARIFICATION" => 2,
                    "PENDING_REVIEW" => 1,
                    _ => 0,
                };
                let incoming = token(&edge.review_status);
                if rank(&incoming) > rank(&next.status) {
                    next.status = incoming;
                }
            }
            if skipped < offset {
                skipped += 1
            } else if paths.len() < limit {
                paths.push(next.clone())
            } else {
                truncated = true;
                break;
            }
            if q.len() < 20000 {
                q.push_back(next)
            } else {
                truncated = true;
            }
        }
        if paths.len() >= limit && truncated {
            break;
        }
    }
    Traversal {
        next_offset: if truncated && paths.len() == limit {
            Some(offset + paths.len())
        } else {
            None
        },
        paths,
        truncated,
        examined,
        direction,
        included_noncurrent: include_noncurrent,
    }
}
fn ids(nodes: &[&Node], t: ArtifactType) -> Vec<String> {
    nodes
        .iter()
        .filter(|n| n.artifact_type == t)
        .map(|n| n.artifact_id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}
fn issue(kind: &str, key: &str, description: String, artifacts: Vec<String>) -> Issue {
    Issue{id:format!("TISSUE:{kind}:{key}"),issue_type:kind.into(),severity:if kind=="BROKEN_REFERENCE"{"HIGH"}else{"MEDIUM"}.into(),description,affected_artifact_ids:artifacts,related_requirement_ids:vec![],source_record_ids:vec![],status:IssueStatus::Open,origin:Origin::RuleDerived,recommended_action:"Review the authoritative source relationship, its versions and rationale; do not infer missing physical hardware".into()}
}
pub fn assess(mut g: Graph) -> Assessment {
    let mut issues = vec![];
    g.nodes.retain(|node| {
        if node.project_id == g.project_id {
            true
        } else {
            issues.push(issue(
                "BROKEN_REFERENCE",
                &node.id,
                "Artifact belongs to a different project and was excluded".into(),
                vec![node.id.clone()],
            ));
            false
        }
    });
    let byid: BTreeMap<_, _> = g.nodes.iter().map(|n| (n.id.clone(), n.clone())).collect();
    for e in &mut g.edges {
        let a = byid.get(&e.source_node_id);
        let b = byid.get(&e.target_node_id);
        let invalid = match (a, b) {
            (None, _) => Some(format!(
                "Source artifact {} is missing from the approved/current projection",
                e.source_node_id
            )),
            (_, None) => Some(format!(
                "Target artifact {} is missing from the approved/current projection",
                e.target_node_id
            )),
            (Some(a), Some(b))
                if a.project_id != g.project_id
                    || b.project_id != g.project_id
                    || e.project_id != g.project_id =>
            {
                Some("Relationship endpoint project does not match this graph".into())
            }
            (Some(a), Some(b)) if a.id == b.id => Some("Invalid self-relationship".into()),
            (Some(a), Some(b))
                if !allowed(e.relationship_type, a.artifact_type, b.artifact_type) =>
            {
                Some(format!(
                    "{} does not allow {:?} → {:?}",
                    token(&e.relationship_type),
                    a.artifact_type,
                    b.artifact_type
                ))
            }
            _ if e.source_record_ids.is_empty() => Some(
                "Relationship has no authoritative source record or manual-link provenance".into(),
            ),
            _ => e
                .evidence_ids
                .iter()
                .find(|id| !byid.contains_key(&node_id(ArtifactType::EngineeringEvidence, id)))
                .map(|id| format!("Cited evidence record {id} is missing from this project graph")),
        };
        if let Some(reason) = invalid {
            e.review_status = ReviewStatus::Stale;
            let mut i = issue(
                "BROKEN_REFERENCE",
                &e.id,
                reason,
                vec![e.source_node_id.clone(), e.target_node_id.clone()],
            );
            i.source_record_ids = e.source_record_ids.clone();
            issues.push(i);
            continue;
        }
        let (a, b) = (a.unwrap(), b.unwrap());
        if a.artifact_version != e.source_version
            || b.artifact_version != e.target_version
            || a.lifecycle_status == "STALE"
            || b.lifecycle_status == "STALE"
        {
            e.review_status = ReviewStatus::Stale;
        }
        if e.review_status == ReviewStatus::Stale {
            issues.push(issue(
                "STALE_RELATIONSHIP",
                &e.id,
                "Artifact version, source record or source baseline is stale".into(),
                vec![a.id.clone(), b.id.clone()],
            ));
        }
    }
    let supersessions: BTreeSet<_> = g
        .edges
        .iter()
        .filter(|e| current(e) && e.relationship_type == Relationship::Supersedes)
        .map(|e| (e.source_node_id.clone(), e.target_node_id.clone()))
        .collect();
    for edge in &mut g.edges {
        if current(edge)
            && edge.relationship_type == Relationship::Supersedes
            && supersessions.contains(&(edge.target_node_id.clone(), edge.source_node_id.clone()))
        {
            edge.review_status = ReviewStatus::NeedsClarification;
            let mut i=issue("CONFLICTING_RELATIONSHIP",&edge.id,"Both artifacts claim to supersede one another; reconcile the source decisions instead of choosing an arbitrary current version".into(),vec![edge.source_node_id.clone(),edge.target_node_id.clone()]);
            i.source_record_ids = edge.source_record_ids.clone();
            issues.push(i);
        }
    }
    let mut rows = vec![];
    let allowed_graph = Graph {
        edges: g
            .edges
            .iter()
            .filter(|e| {
                current(e)
                    && matches!(
                        e.relationship_type,
                        Relationship::AllocatedTo
                            | Relationship::ImplementedBy
                            | Relationship::SupportedByEvidence
                            | Relationship::VerifiedBy
                            | Relationship::ResultedIn
                            | Relationship::ApprovedByDecision
                            | Relationship::HasFinding
                            | Relationship::DerivedFrom
                    )
                    && byid.get(&e.target_node_id).is_some_and(|n| {
                        n.artifact_type != ArtifactType::SystemArchitecture
                            && n.artifact_type != ArtifactType::Requirement
                    })
            })
            .cloned()
            .collect(),
        ..g.clone()
    };
    for req in g
        .nodes
        .iter()
        .filter(|n| n.artifact_type == ArtifactType::Requirement)
    {
        // Do not fan through a shared architecture or unrelated verification/finding into
        // other requirements. Matrix coverage follows only implementation/evidence links.
        let t = traverse(
            &allowed_graph,
            &req.id,
            Direction::Forward,
            8,
            500,
            0,
            false,
        );
        let reached: BTreeSet<_> = t.paths.iter().map(|p| p.end_node.as_str()).collect();
        let ns: Vec<_> = g
            .nodes
            .iter()
            .filter(|n| reached.contains(n.id.as_str()))
            .collect();
        let blocks = ids(&ns, ArtifactType::FunctionalBlock);
        let components = ids(&ns, ArtifactType::ComponentSelection);
        let evidence = ids(&ns, ArtifactType::EngineeringEvidence);
        let plans = ids(&ns, ArtifactType::VerificationPlan);
        let verification = ns
            .iter()
            .filter(|n| {
                n.artifact_type == ArtifactType::VerificationResult
                    && n.data
                        .get("requirement_id")
                        .and_then(Value::as_str)
                        .is_none_or(|id| id == req.artifact_id)
            })
            .map(|n| n.artifact_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let external = ns.iter().any(|n| {
            n.artifact_type == ArtifactType::Other
                && n.data
                    .get("traceability_implementation")
                    .and_then(Value::as_bool)
                    == Some(true)
        });
        let mut missing: Vec<String> = vec![];
        if blocks.is_empty() && !external {
            missing.push("FUNCTIONAL_ALLOCATION".into())
        }
        if components.is_empty() && !external {
            missing.push("IMPLEMENTATION_MAPPING".into())
        }
        if evidence.is_empty() {
            missing.push("EVIDENCE_ASSOCIATION".into())
        }
        if plans.is_empty() {
            missing.push("VERIFICATION_PLAN".into())
        }
        if verification.is_empty() {
            missing.push("VERIFICATION_RESULT".into())
        }
        let has_any = !ns.is_empty();
        let stale = req.lifecycle_status == "STALE"
            || g.status == "STALE"
            || g.edges.iter().any(|e| {
                e.review_status == ReviewStatus::Stale
                    && (e.source_node_id == req.id
                        || reached.contains(e.source_node_id.as_str())
                        || reached.contains(e.target_node_id.as_str()))
            });
        let review = g.status == "REVIEW_REQUIRED"
            || t.truncated
            || ns.iter().any(|n| n.lifecycle_status == "REVIEW_REQUIRED");
        let status = if stale {
            TraceStatus::Stale
        } else if !has_any {
            TraceStatus::NotTraceable
        } else if review {
            TraceStatus::ReviewRequired
        } else if missing.is_empty() {
            TraceStatus::Traceable
        } else {
            TraceStatus::PartiallyTraceable
        };
        let architecture_ids = g
            .edges
            .iter()
            .filter(|e| current(e) && e.source_node_id == req.id)
            .filter_map(|e| byid.get(&e.target_node_id))
            .filter(|n| n.artifact_type == ArtifactType::SystemArchitecture)
            .map(|n| n.artifact_id.clone())
            .collect();
        let outcomes = ns
            .iter()
            .filter(|n| {
                n.artifact_type == ArtifactType::VerificationResult
                    && verification.contains(&n.artifact_id)
            })
            .map(|n| {
                (
                    n.artifact_id.clone(),
                    if n.lifecycle_status == "STALE" {
                        "STALE".into()
                    } else {
                        n.data
                            .get("outcome")
                            .and_then(Value::as_str)
                            .unwrap_or("NOT_VERIFIED")
                            .into()
                    },
                )
            })
            .collect();
        for defect in &missing {
            let kind = match defect.as_str() {
                "FUNCTIONAL_ALLOCATION" => "UNALLOCATED_REQUIREMENT",
                "IMPLEMENTATION_MAPPING" => "UNIMPLEMENTED_REQUIREMENT",
                "EVIDENCE_ASSOCIATION" => "MISSING_EVIDENCE_LINK",
                "VERIFICATION_PLAN" | "VERIFICATION_RESULT" => "MISSING_VERIFICATION_LINK",
                _ => "INCOMPLETE_TRACEABILITY",
            };
            let mut i = issue(
                kind,
                &format!("{}:{defect}", req.artifact_id),
                format!(
                    "{} lacks {defect}; this is a traceability defect, not a new verification outcome",
                    req.artifact_id
                ),
                vec![req.id.clone()],
            );
            i.related_requirement_ids = vec![req.artifact_id.clone()];
            issues.push(i);
        }
        if review || stale {
            let mut i=issue("INCOMPLETE_TRACEABILITY",&req.artifact_id,if stale{"Requirement trace includes stale source versions or incompatible engineering baseline context"}else{"Associated artifacts require review, or bounded traversal did not establish an exhaustive trace"}.into(),vec![req.id.clone()]);
            i.related_requirement_ids = vec![req.artifact_id.clone()];
            issues.push(i);
        }
        rows.push(MatrixRow {
            requirement_id: req.artifact_id.clone(),
            requirement_version: req.artifact_version.clone(),
            requirement_title: req.title.clone(),
            priority: req
                .data
                .pointer("/content/priority")
                .and_then(Value::as_str)
                .unwrap_or("UNSPECIFIED")
                .into(),
            architecture_ids,
            functional_block_ids: blocks,
            component_selection_ids: components,
            evidence_ids: evidence,
            verification_plan_ids: plans,
            verification_ids: verification,
            completeness_finding_ids: ids(&ns, ArtifactType::CompletenessFinding),
            engineering_decision_ids: ids(&ns, ArtifactType::EngineeringDecision),
            verification_outcomes: outcomes,
            traceability_status: status,
            missing_relationships: missing,
            implementation_applicability: if external {
                "EXTERNAL_OR_NONCOMPONENT_IMPLEMENTATION"
            } else {
                "COMPONENT_OR_BLOCK_MAPPING"
            }
            .into(),
        });
    }
    let mut justifications = vec![];
    for selection in g.nodes.iter().filter(|n| {
        n.artifact_type == ArtifactType::ComponentSelection
            && n.data
                .pointer("/input/status")
                .and_then(Value::as_str)
                .is_none_or(|status| status == "SELECTED")
            && n.data.get("deleted").and_then(Value::as_bool) != Some(true)
    }) {
        let purpose_graph = Graph {
            edges: g
                .edges
                .iter()
                .filter(|e| {
                    matches!(
                        e.relationship_type,
                        Relationship::AllocatedTo
                            | Relationship::ImplementedBy
                            | Relationship::DependsOn
                            | Relationship::PoweredBy
                    )
                })
                .cloned()
                .collect(),
            ..g.clone()
        };
        let t = traverse(
            &purpose_graph,
            &selection.id,
            Direction::Backward,
            6,
            500,
            0,
            false,
        );
        let reached: BTreeSet<_> = t.paths.iter().map(|p| p.end_node.as_str()).collect();
        let ns: Vec<_> = g
            .nodes
            .iter()
            .filter(|n| reached.contains(n.id.as_str()))
            .collect();
        let requirement_ids = ids(&ns, ArtifactType::Requirement);
        let block_ids = ids(&ns, ArtifactType::FunctionalBlock);
        let outgoing: Vec<_> = g
            .edges
            .iter()
            .filter(|e| current(e) && e.source_node_id == selection.id)
            .filter_map(|e| byid.get(&e.target_node_id))
            .collect();
        let decisions = ids(&outgoing, ArtifactType::EngineeringDecision);
        let supporting = ns.iter().any(|n| {
            matches!(
                n.artifact_type,
                ArtifactType::ComponentSelection
                    | ArtifactType::PowerLoad
                    | ArtifactType::FunctionalDependency
                    | ArtifactType::Other
            )
        });
        let status = if selection.lifecycle_status == "STALE" {
            "NOT_VERIFIED"
        } else if !requirement_ids.is_empty() || supporting || !decisions.is_empty() {
            "JUSTIFIED"
        } else if !block_ids.is_empty() {
            "PARTIALLY_JUSTIFIED"
        } else {
            "UNJUSTIFIED"
        };
        if status == "UNJUSTIFIED" {
            issues.push(issue("UNJUSTIFIED_COMPONENT",&selection.artifact_id,"No current requirement, functional allocation, supporting dependency or approved engineering decision establishes a purpose; do not remove the component automatically".into(),vec![selection.id.clone()]));
        }
        justifications.push(Justification{selection_id:selection.artifact_id.clone(),node_id:selection.id.clone(),component_identity_ids:ids(&outgoing,ArtifactType::ComponentIdentity),requirement_ids,functional_block_ids:block_ids,dependency_ids:ns.iter().filter(|n|matches!(n.artifact_type,ArtifactType::FunctionalDependency|ArtifactType::Other)).map(|n|n.id.clone()).collect(),evidence_ids:ids(&outgoing,ArtifactType::EngineeringEvidence),decision_ids:decisions,status:status.into(),rationale:"Purpose is evaluated through current authoritative/reviewed paths, including support functions; it does not establish electrical compatibility".into()});
    }
    for e in g
        .nodes
        .iter()
        .filter(|n| n.artifact_type == ArtifactType::EngineeringEvidence)
    {
        if !g
            .edges
            .iter()
            .any(|edge| current(edge) && edge.target_node_id == e.id)
        {
            let mut i = issue(
                "INCOMPLETE_TRACEABILITY",
                &e.id,
                "Unlinked evidence may remain valid research material; no deletion is proposed"
                    .into(),
                vec![e.id.clone()],
            );
            i.severity = "INFO".into();
            issues.push(i);
        }
    }
    let mut coverage = Coverage {
        approved_requirements: rows.len(),
        orphan_components: justifications
            .iter()
            .filter(|j| j.status == "UNJUSTIFIED")
            .count(),
        broken_links: issues
            .iter()
            .filter(|i| i.issue_type == "BROKEN_REFERENCE")
            .count(),
        stale_links: issues
            .iter()
            .filter(|i| i.issue_type == "STALE_RELATIONSHIP")
            .count(),
        open_issues: issues.len(),
        ..Coverage::default()
    };
    for r in &rows {
        coverage.with_functional_allocation += usize::from(!r.functional_block_ids.is_empty());
        coverage.with_implementation += usize::from(
            !r.component_selection_ids.is_empty()
                || r.implementation_applicability == "EXTERNAL_OR_NONCOMPONENT_IMPLEMENTATION",
        );
        coverage.with_evidence += usize::from(!r.evidence_ids.is_empty());
        coverage.with_verification +=
            usize::from(!r.verification_plan_ids.is_empty() || !r.verification_ids.is_empty());
        coverage.with_current_verification +=
            usize::from(r.verification_outcomes.iter().any(|(_, s)| s != "STALE"));
        match r.traceability_status {
            TraceStatus::Traceable => coverage.traceable += 1,
            TraceStatus::PartiallyTraceable => coverage.partial += 1,
            TraceStatus::NotTraceable => coverage.untraceable += 1,
            TraceStatus::ReviewRequired => coverage.review_required += 1,
            TraceStatus::Stale => coverage.stale += 1,
        }
    }
    let pct = |n: usize| {
        if rows.is_empty() {
            None
        } else {
            Some(n as f64 * 100.0 / rows.len() as f64)
        }
    };
    coverage.allocation_percent = pct(coverage.with_functional_allocation);
    coverage.implementation_percent = pct(coverage.with_implementation);
    coverage.evidence_percent = pct(coverage.with_evidence);
    coverage.verification_percent = pct(coverage.with_verification);
    coverage.current_traceability_percent = pct(coverage.traceable);
    Assessment {
        graph: g,
        matrix: rows,
        justifications,
        issues,
        coverage,
    }
}
pub fn impact(g: &Graph, input: ImpactInput) -> Result<Impact, DomainError> {
    let source = g
        .nodes
        .iter()
        .find(|n| n.id == input.source_node_id)
        .ok_or(DomainError("Unknown impact source in this project"))?;
    if source.artifact_version != input.source_version
        || input.analysis_depth == 0
        || input.analysis_depth > 12
    {
        return Err(DomainError(
            "Stale artifact version or invalid impact depth",
        ));
    }
    let applicable = match input.proposed_change_type {
        ChangeType::RequirementChange => source.artifact_type == ArtifactType::Requirement,
        ChangeType::ArchitectureChange => matches!(
            source.artifact_type,
            ArtifactType::SystemArchitecture
                | ArtifactType::ReferenceArchitecture
                | ArtifactType::Other
        ),
        ChangeType::FunctionalBlockChange => matches!(
            source.artifact_type,
            ArtifactType::FunctionalBlock | ArtifactType::FunctionalDependency
        ),
        ChangeType::PowerArchitectureChange => matches!(
            source.artifact_type,
            ArtifactType::PowerSource
                | ArtifactType::PowerRail
                | ArtifactType::PowerLoad
                | ArtifactType::PowerConversionStage
                | ArtifactType::Other
        ),
        ChangeType::ComponentChange => matches!(
            source.artifact_type,
            ArtifactType::ComponentIdentity
                | ArtifactType::ComponentSelection
                | ArtifactType::ComponentAllocation
        ),
        ChangeType::InterfaceChange => source.artifact_type == ArtifactType::InterBlockInterface,
        ChangeType::EvidenceChange => matches!(
            source.artifact_type,
            ArtifactType::EngineeringEvidence
                | ArtifactType::ManufacturerSource
                | ArtifactType::Other
        ),
        ChangeType::VerificationChange => matches!(
            source.artifact_type,
            ArtifactType::VerificationPlan
                | ArtifactType::VerificationCheck
                | ArtifactType::VerificationResult
                | ArtifactType::VerificationCalculation
                | ArtifactType::VerificationIssue
        ),
        ChangeType::CompletenessChange => matches!(
            source.artifact_type,
            ArtifactType::CompletenessFinding | ArtifactType::CompletenessResolutionPlan
        ),
    };
    if !applicable {
        return Err(DomainError(
            "Change type does not match the source artifact",
        ));
    }
    crate::comparison::check_text(&input.proposed_change_description, 4000)?;
    let t = traverse(
        g,
        &source.id,
        Direction::Both,
        input.analysis_depth,
        500,
        0,
        true,
    );
    let mut affected = BTreeMap::new();
    for path in t.paths {
        let n = g.nodes.iter().find(|n| n.id == path.end_node).unwrap();
        let edges: Vec<_> = path
            .edge_sequence
            .iter()
            .filter_map(|id| g.edges.iter().find(|e| e.id == *id))
            .collect();
        let potential = edges.iter().any(|e| {
            !current(e)
                || matches!(
                    e.relationship_type,
                    Relationship::RelatedTo
                        | Relationship::ReferencesSource
                        | Relationship::SupportedByEvidence
                        | Relationship::Affects
                )
        });
        let recheck = match n.artifact_type {
            ArtifactType::Requirement => "Review requirement allocation and implementation trace",
            ArtifactType::VerificationCheck
            | ArtifactType::VerificationPlan
            | ArtifactType::VerificationResult => {
                "Re-run the applicable M9 verification; no outcome is changed by this preview"
            }
            ArtifactType::CompletenessFinding | ArtifactType::CompletenessResolutionPlan => {
                "Re-run the applicable M10 completeness rules and review findings"
            }
            ArtifactType::PowerRail
            | ArtifactType::PowerLoad
            | ArtifactType::PowerSource
            | ArtifactType::PowerConversionStage => {
                "Review M6 supply mapping, budget, sequencing and peak-current assumptions"
            }
            ArtifactType::InterBlockInterface => {
                "Review endpoint, signaling, timing and physical-interface compatibility"
            }
            ArtifactType::EngineeringEvidence | ArtifactType::ManufacturerSource => {
                "Review exact identity, document revision, excerpt and claim applicability"
            }
            _ => "Review the linked allocation, dependency and engineering decision",
        };
        let a = ImpactArtifact {
            node_id: n.id.clone(),
            impact_type: if potential {
                "POTENTIAL_IMPACT"
            } else if path.path_length == 1 {
                "DIRECT_IMPACT"
            } else {
                "TRANSITIVE_IMPACT"
            }
            .into(),
            severity: if matches!(
                n.artifact_type,
                ArtifactType::PowerRail | ArtifactType::InterBlockInterface
            ) {
                "HIGH"
            } else {
                "MEDIUM"
            }
            .into(),
            confidence: if potential {
                "POSSIBLE"
            } else if path.path_length == 1 {
                "LIKELY"
            } else {
                "POSSIBLE"
            }
            .into(),
            reason: format!(
                "Reachable via {} typed relationship(s); review consequence, not automatic invalidation",
                path.path_length
            ),
            recommended_recheck: recheck.into(),
            affected_baseline: n.source_baseline_id.clone(),
            additional_paths: vec![],
            path,
        };
        affected
            .entry(n.id.clone())
            .and_modify(|old: &mut ImpactArtifact| {
                let rank = |kind: &str| match kind {
                    "DIRECT_IMPACT" => 3,
                    "TRANSITIVE_IMPACT" => 2,
                    _ => 1,
                };
                if rank(&a.impact_type) > rank(&old.impact_type) {
                    let prior = old.path.clone();
                    let paths = std::mem::take(&mut old.additional_paths);
                    *old = a.clone();
                    old.additional_paths = paths;
                    old.additional_paths.push(prior);
                } else {
                    old.additional_paths.push(a.path.clone());
                }
            })
            .or_insert(a);
    }
    let affected_artifacts: Vec<_> = affected.into_values().collect();
    let of = |types: &[ArtifactType]| {
        g.nodes
            .iter()
            .filter(|n| {
                types.contains(&n.artifact_type)
                    && affected_artifacts.iter().any(|a| a.node_id == n.id)
            })
            .map(|n| n.artifact_id.clone())
            .collect()
    };
    Ok(Impact {
        id: String::new(),
        project_id: g.project_id.clone(),
        fingerprint: g.fingerprint.clone(),
        input,
        affected_requirements: of(&[ArtifactType::Requirement]),
        affected_components: of(&[ArtifactType::ComponentSelection]),
        affected_interfaces: of(&[ArtifactType::InterBlockInterface]),
        affected_power_elements: of(&[
            ArtifactType::PowerSource,
            ArtifactType::PowerRail,
            ArtifactType::PowerConversionStage,
            ArtifactType::PowerLoad,
        ]),
        affected_verification_results: of(&[ArtifactType::VerificationResult]),
        affected_completeness_findings: of(&[ArtifactType::CompletenessFinding]),
        affected_artifacts,
        truncated: t.truncated,
        status: "DRY_RUN_REVIEW_REQUIRED".into(),
        generated_at: g.generated_at.clone(),
        actor: String::new(),
        rule_version: VERSION.into(),
    })
}
