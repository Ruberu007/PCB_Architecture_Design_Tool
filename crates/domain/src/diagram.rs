//! Presentation projections only: a diagram connection is not an electrical net.
use crate::traceability::{self as t, ArtifactType as A, Relationship as R};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiagramType {
    SystemOverview,
    FunctionalArchitecture,
    ComponentArchitecture,
    PowerDistribution,
    InterfaceArchitecture,
    Subsystem,
    CustomView,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LayoutMode {
    LeftToRight,
    TopToBottom,
    Hierarchical,
    PowerTree,
    Manual,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Position {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Annotation {
    pub id: String,
    pub text: String,
    pub position: Position,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    #[serde(default)]
    pub navigation_path: Vec<String>,
    #[serde(default)]
    pub groups: Vec<PresentationGroup>,
    #[serde(default)]
    pub styles: BTreeMap<String, String>,
    #[serde(default)]
    pub edge_routes: BTreeMap<String, String>,
    pub mode: LayoutMode,
    pub positions: BTreeMap<String, Position>,
    pub viewport: Value,
    pub collapsed_groups: Vec<String>,
    pub visible_layers: Vec<String>,
    pub annotations: Vec<Annotation>,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            navigation_path: vec![],
            groups: vec![],
            styles: BTreeMap::new(),
            edge_routes: BTreeMap::new(),
            mode: LayoutMode::LeftToRight,
            positions: BTreeMap::new(),
            viewport: json!({"x":0,"y":0,"zoom":1}),
            collapsed_groups: vec![],
            visible_layers: vec![],
            annotations: vec![],
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PresentationGroup {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub artifact_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagramNode {
    pub id: String,
    pub artifact: t::Node,
    pub node_type: String,
    pub parent_node_id: Option<String>,
    pub verification: Vec<(String, String)>,
    pub verification_summary: String,
    pub evidence_reviews: Vec<(String, String)>,
    pub completeness_states: Vec<(String, String)>,
    pub traceability: Vec<(String, String)>,
    pub finding_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagramEdge {
    pub id: String,
    pub source_node_id: String,
    pub target_node_id: String,
    pub edge_type: String,
    pub label: String,
    pub engineering_status: String,
    pub source_artifact_reference: t::Edge,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagram {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub diagram_type: DiagramType,
    pub revision: i64,
    pub lifecycle_status: String,
    pub source_fingerprint: String,
    pub source_baseline_context: Value,
    pub nodes: Vec<DiagramNode>,
    pub edges: Vec<DiagramEdge>,
    pub layout: Layout,
    pub created_at: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validation {
    pub status: String,
    pub issues: Vec<String>,
}
fn included(k: A, view: DiagramType) -> bool {
    use DiagramType::*;
    match view {
        FunctionalArchitecture => matches!(
            k,
            A::FunctionalBlock | A::FunctionalDependency | A::InterBlockInterface
        ),
        ComponentArchitecture => matches!(
            k,
            A::FunctionalBlock
                | A::ComponentSelection
                | A::ComponentAllocation
                | A::InterBlockInterface
        ),
        PowerDistribution => matches!(
            k,
            A::PowerSource | A::PowerConversionStage | A::PowerRail | A::PowerLoad
        ),
        InterfaceArchitecture => matches!(
            k,
            A::FunctionalBlock | A::InterBlockInterface | A::ComponentSelection
        ),
        _ => matches!(
            k,
            A::SystemArchitecture
                | A::FunctionalBlock
                | A::ComponentSelection
                | A::PowerSource
                | A::PowerConversionStage
                | A::PowerRail
                | A::PowerLoad
                | A::InterBlockInterface
        ),
    }
}
pub fn generate(
    a: &t::Assessment,
    kind: DiagramType,
    id: String,
    revision: i64,
    previous: Option<&Diagram>,
) -> Diagram {
    let mut nodes: Vec<_> = a
        .graph
        .nodes
        .iter()
        .filter(|n| {
            included(n.artifact_type, kind)
                && !matches!(
                    n.lifecycle_status.as_str(),
                    "STALE" | "REJECTED" | "DELETED" | "SUPERSEDED"
                )
        })
        .map(|n| {
            let rows: Vec<_> = a
                .matrix
                .iter()
                .filter(|r| {
                    r.functional_block_ids.contains(&n.artifact_id)
                        || r.component_selection_ids.contains(&n.artifact_id)
                })
                .collect();
            DiagramNode {
                id: n.id.clone(),
                artifact: n.clone(),
                node_type: match n.artifact_type {
                    A::ComponentSelection => "SELECTED_COMPONENT",
                    A::FunctionalBlock => "FUNCTIONAL_BLOCK",
                    A::PowerSource => "POWER_SOURCE",
                    A::PowerRail => "POWER_RAIL",
                    A::PowerConversionStage => "POWER_CONVERSION",
                    A::PowerLoad => "POWER_LOAD",
                    A::InterBlockInterface => "INTERFACE",
                    _ => "SUBSYSTEM",
                }
                .into(),
                parent_node_id: n
                    .data
                    .get("parent_block_id")
                    .or_else(|| n.data.pointer("/input/parent_block_id"))
                    .and_then(Value::as_str)
                    .map(|id| t::node_id(A::FunctionalBlock, id)),
                evidence_reviews: {
                    let mut evidence_ids: BTreeSet<String> = rows
                        .iter()
                        .flat_map(|r| r.evidence_ids.iter().cloned())
                        .collect();
                    if let Some(ids) = n
                        .data
                        .get("evidence_ids")
                        .or_else(|| n.data.pointer("/input/evidence_ids"))
                        .and_then(Value::as_array)
                    {
                        evidence_ids
                            .extend(ids.iter().filter_map(Value::as_str).map(str::to_owned));
                    }
                    for e in a
                        .graph
                        .edges
                        .iter()
                        .filter(|e| e.source_node_id == n.id || e.target_node_id == n.id)
                    {
                        evidence_ids.extend(e.evidence_ids.iter().cloned());
                    }
                    evidence_ids
                        .into_iter()
                        .map(|id| {
                            let status = a
                                .graph
                                .nodes
                                .iter()
                                .find(|e| {
                                    e.artifact_type == A::EngineeringEvidence && e.artifact_id == id
                                })
                                .map(|e| {
                                    if e.lifecycle_status == "STALE" {
                                        "STALE".to_owned()
                                    } else {
                                        e.data
                                            .get("review_status")
                                            .and_then(Value::as_str)
                                            .unwrap_or("NOT_VERIFIED")
                                            .to_owned()
                                    }
                                })
                                .unwrap_or_else(|| "MISSING_REFERENCE".into());
                            (id, status)
                        })
                        .collect()
                },
                completeness_states: rows
                    .iter()
                    .flat_map(|r| r.completeness_finding_ids.iter())
                    .collect::<BTreeSet<_>>()
                    .into_iter()
                    .map(|id| {
                        let state = a
                            .graph
                            .nodes
                            .iter()
                            .find(|f| {
                                f.artifact_type == A::CompletenessFinding && f.artifact_id == *id
                            })
                            .map(|f| f.lifecycle_status.clone())
                            .unwrap_or_else(|| "NOT_VERIFIED".into());
                        (id.clone(), state)
                    })
                    .collect(),
                verification_summary: aggregate_related_results(
                    &rows
                        .iter()
                        .flat_map(|r| r.verification_outcomes.iter().map(|(_, v)| v.as_str()))
                        .collect::<Vec<_>>(),
                )
                .into(),
                verification: rows
                    .iter()
                    .flat_map(|r| r.verification_outcomes.clone())
                    .collect(),
                traceability: rows
                    .iter()
                    .map(|r| (r.requirement_id.clone(), t::token(&r.traceability_status)))
                    .collect(),
                finding_ids: rows
                    .iter()
                    .flat_map(|r| r.completeness_finding_ids.clone())
                    .collect(),
            }
        })
        .collect();
    nodes.sort_by(|a, b| a.id.cmp(&b.id));
    let known: BTreeSet<_> = nodes.iter().map(|n| n.id.clone()).collect();
    for n in &mut nodes {
        if n.parent_node_id
            .as_ref()
            .is_some_and(|p| !known.contains(p))
        {
            n.parent_node_id = None;
        }
        if n.artifact.artifact_type == A::FunctionalBlock {
            if let Some(id) = n
                .artifact
                .data
                .get("integrated_into")
                .or_else(|| n.artifact.data.pointer("/input/integrated_into"))
                .and_then(Value::as_str)
            {
                let parent = t::node_id(A::FunctionalBlock, id);
                if known.contains(&parent) {
                    n.node_type = "INTEGRATED_FUNCTION".into();
                    n.parent_node_id = Some(parent);
                }
            }
            if n.node_type != "INTEGRATED_FUNCTION"
                && !a.graph.edges.iter().any(|e| {
                    e.source_node_id == n.id
                        && e.relationship_type == R::ImplementedBy
                        && t::engine::current(e)
                })
            {
                n.node_type = "UNRESOLVED_FUNCTION".into();
            }
        }
    }

    let ids: BTreeSet<_> = nodes.iter().map(|n| n.id.as_str()).collect();
    let edges = a
        .graph
        .edges
        .iter()
        .filter(|e| {
            t::engine::current(e)
                && ids.contains(e.source_node_id.as_str())
                && ids.contains(e.target_node_id.as_str())
        })
        .filter(|e| {
            matches!(
                e.relationship_type,
                R::DependsOn
                    | R::InterfacesWith
                    | R::PoweredBy
                    | R::AllocatedTo
                    | R::ImplementedBy
                    | R::DerivedFrom
            )
        })
        .map(|e| DiagramEdge {
            id: e.id.clone(),
            source_node_id: if e.relationship_type == R::PoweredBy {
                e.target_node_id.clone()
            } else {
                e.source_node_id.clone()
            },
            target_node_id: if e.relationship_type == R::PoweredBy {
                e.source_node_id.clone()
            } else {
                e.target_node_id.clone()
            },
            edge_type: match e.relationship_type {
                R::PoweredBy => "POWER_CONNECTION",
                R::InterfacesWith => {
                    let interface = a.graph.nodes.iter().find(|n| {
                        n.artifact_type == A::InterBlockInterface
                            && (n.id == e.source_node_id || n.id == e.target_node_id)
                    });
                    let kind = interface
                        .and_then(|n| {
                            n.data
                                .get("interface_type")
                                .or_else(|| n.data.pointer("/input/interface_type"))
                        })
                        .and_then(Value::as_str);
                    match kind {
                        Some("CLOCK") => "CLOCK_CONNECTION",
                        Some("RESET") => "RESET_CONNECTION",
                        Some("RF") => "RF_CONNECTION",
                        Some("ANALOG") => "ANALOG_SIGNAL",
                        Some("DIGITAL") => "DIGITAL_SIGNAL",
                        Some("POWER") => "POWER_CONNECTION",
                        _ => "COMMUNICATION_INTERFACE",
                    }
                }
                R::DependsOn => "FUNCTIONAL_DEPENDENCY",
                _ => "ANNOTATION",
            }
            .into(),
            label: if e.relationship_type == R::PoweredBy {
                "POWER_SUPPLIES".into()
            } else {
                t::token(&e.relationship_type)
            },
            engineering_status: "FUNCTIONAL_ASSOCIATION_NOT_ELECTRICAL_VERIFICATION".into(),
            source_artifact_reference: e.clone(),
        })
        .collect();
    let mut d = Diagram {
        id,
        project_id: a.graph.project_id.clone(),
        name: t::token(&kind),
        diagram_type: kind,
        revision,
        lifecycle_status: "GENERATED".into(),
        source_fingerprint: a.graph.fingerprint.clone(),
        source_baseline_context: a.graph.baseline_context.clone(),
        nodes,
        edges,
        layout: previous.map(|p| p.layout.clone()).unwrap_or_default(),
        created_at: a.graph.generated_at.clone(),
    };
    let current: BTreeSet<_> = d.nodes.iter().map(|n| n.id.clone()).collect();
    d.layout.positions.retain(|id, _| current.contains(id));
    for (i, n) in d.nodes.iter().enumerate() {
        d.layout.positions.entry(n.id.clone()).or_insert(Position {
            x: 40.0 + (i % 4) as f64 * 320.0,
            y: 100.0 + (i / 4) as f64 * 180.0,
            width: 260.0,
            height: 110.0,
        });
    }
    if previous.is_none() {
        auto_layout(&mut d, LayoutMode::LeftToRight);
    }
    d
}
pub fn validate(d: &Diagram, g: &t::Graph) -> Validation {
    let mut issues = vec![];
    let mut invalid = false;
    if d.project_id != g.project_id {
        issues.push("PROJECT_MISMATCH".into());
        invalid = true;
    }
    let stale = d.source_fingerprint != g.fingerprint;
    if stale {
        issues.push("STALE_BASELINE: regenerate and reapprove".into());
    }
    let ids: BTreeSet<_> = d.nodes.iter().map(|n| n.id.as_str()).collect();
    if ids.len() != d.nodes.len() {
        issues.push("DUPLICATE_NODE".into());
        invalid = true;
    }
    for n in &d.nodes {
        if !g
            .nodes
            .iter()
            .any(|a| a.id == n.id && a.project_id == d.project_id && a == &n.artifact)
        {
            issues.push(format!("MISSING_ARTIFACT_REFERENCE: {}", n.id));
            invalid = true;
        }
        let mut visited = BTreeSet::new();
        let mut at = Some(n.id.as_str());
        while let Some(id) = at {
            if !visited.insert(id) {
                issues.push("INVALID_HIERARCHY: cycle".into());
                invalid = true;
                break;
            }
            at = d
                .nodes
                .iter()
                .find(|x| x.id == id)
                .and_then(|x| x.parent_node_id.as_deref());
            if at.is_some_and(|p| !ids.contains(p)) {
                issues.push("INVALID_HIERARCHY: missing parent".into());
                invalid = true;
                break;
            }
        }
    }
    if let Err(message) = validate_layout(&d.layout, d) {
        issues.push(format!("PRESENTATION_CONFLICT: {message}"));
        invalid = true;
    }
    let mut tuples = BTreeSet::new();
    for e in &d.edges {
        let reference = &e.source_artifact_reference;
        let valid_direction = if reference.relationship_type == R::PoweredBy {
            e.source_node_id == reference.target_node_id
                && e.target_node_id == reference.source_node_id
        } else {
            e.source_node_id == reference.source_node_id
                && e.target_node_id == reference.target_node_id
        };
        if !valid_direction {
            issues.push(format!(
                "INVALID_EDGE_REFERENCE: endpoint mismatch {}",
                e.id
            ));
            invalid = true;
        }
        if !ids.contains(e.source_node_id.as_str())
            || !ids.contains(e.target_node_id.as_str())
            || !g
                .edges
                .iter()
                .any(|a| a == &e.source_artifact_reference && t::engine::current(a))
        {
            issues.push(format!("INVALID_EDGE_REFERENCE: {}", e.id));
            invalid = true;
        }
        if !tuples.insert((&e.source_node_id, &e.target_node_id, &e.label)) {
            issues.push("DUPLICATE_RELATIONSHIP".into());
            invalid = true;
        }
    }
    if d.nodes.is_empty() {
        issues.push("MISSING_REQUIRED_FUNCTION: no source artifacts for this view".into());
    }
    if g.status != "CURRENT" {
        issues.push("SOURCE_BASELINES_REQUIRE_REVIEW".into());
    }
    Validation {
        status: if invalid {
            "INVALID"
        } else if stale {
            "STALE"
        } else if issues.is_empty() {
            "VALID"
        } else {
            "VALID_WITH_WARNINGS"
        }
        .into(),
        issues,
    }
}
pub fn validate_layout(l: &Layout, d: &Diagram) -> Result<(), String> {
    if l.positions.len() > 2000 || l.annotations.len() > 100 || l.collapsed_groups.len() > 2000 {
        return Err("Layout bounds exceeded".into());
    }
    for (id, p) in &l.positions {
        if !d.nodes.iter().any(|n| n.id == *id)
            || ![p.x, p.y, p.width, p.height]
                .iter()
                .all(|x| x.is_finite() && x.abs() <= 100000.0)
            || p.width < 80.0
            || p.height < 40.0
        {
            return Err("Invalid node position or dimensions".into());
        }
    }
    for a in &l.annotations {
        if a.text.len() > 4000
            || a.id.len() > 100
            || a.position.width < 80.0
            || a.position.height < 20.0
            || ![
                a.position.x,
                a.position.y,
                a.position.width,
                a.position.height,
            ]
            .iter()
            .all(|x| x.is_finite() && x.abs() <= 100000.0)
        {
            return Err("Invalid annotation".into());
        }
    }
    let group_ids: BTreeSet<_> = l.groups.iter().map(|g| g.id.as_str()).collect();
    if group_ids.len() != l.groups.len() || l.groups.len() > 200 {
        return Err("Duplicate or excessive groups".into());
    }
    for g in &l.groups {
        if g.id.len() > 100
            || g.name.len() > 200
            || g.artifact_ids
                .iter()
                .any(|id| !d.nodes.iter().any(|n| n.id == *id))
        {
            return Err("Invalid group artifact reference".into());
        }
        let mut visited = BTreeSet::new();
        let mut at = Some(g.id.as_str());
        while let Some(id) = at {
            if !visited.insert(id) {
                return Err("Invalid hierarchy cycle".into());
            }
            let current = l
                .groups
                .iter()
                .find(|g| g.id == id)
                .ok_or("Missing parent group")?;
            at = current.parent_id.as_deref();
        }
    }
    if l.navigation_path.len() > 32
        || l.navigation_path.iter().any(|id| {
            !d.nodes.iter().any(|n| n.id == *id)
                && !l.groups.iter().any(|g| format!("group:{}", g.id) == *id)
        })
    {
        return Err("Invalid subsystem navigation reference".into());
    }
    for (id, style) in &l.styles {
        if !d.nodes.iter().any(|n| n.id == *id)
            || !["DEFAULT", "EMPHASIS", "MUTED"].contains(&style.as_str())
        {
            return Err("Invalid presentation style".into());
        }
    }
    for (id, route) in &l.edge_routes {
        if !d.edges.iter().any(|e| e.id == *id)
            || !["SMOOTH_STEP", "BEZIER", "STRAIGHT"].contains(&route.as_str())
        {
            return Err("Invalid edge routing".into());
        }
    }
    for key in ["x", "y"] {
        if !l
            .viewport
            .get(key)
            .and_then(Value::as_f64)
            .is_some_and(|v| v.is_finite() && v.abs() <= 100000.0)
        {
            return Err("Invalid viewport position".into());
        }
    }
    if l.collapsed_groups.iter().any(|id| {
        !d.nodes.iter().any(|n| n.id == *id)
            && !l.groups.iter().any(|g| format!("group:{}", g.id) == *id)
    }) {
        return Err("Invalid collapsed group reference".into());
    }
    let z = l
        .viewport
        .get("zoom")
        .and_then(Value::as_f64)
        .unwrap_or(0.0);
    if !(0.05..=4.0).contains(&z) {
        return Err("Viewport zoom must be 0.05–4".into());
    }
    Ok(())
}

/// Stable bounded topological layering. Cyclic leftovers share a final layer.
pub fn auto_layout(d: &mut Diagram, mode: LayoutMode) {
    let mut incoming: BTreeMap<String, usize> = d.nodes.iter().map(|n| (n.id.clone(), 0)).collect();
    let mut outgoing: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut depth: BTreeMap<String, usize> = d.nodes.iter().map(|n| (n.id.clone(), 0)).collect();
    for e in &d.edges {
        let (source, target) = (&e.source_node_id, &e.target_node_id);
        if let Some(v) = incoming.get_mut(target) {
            *v += 1;
            outgoing
                .entry(source.clone())
                .or_default()
                .push(target.clone());
        }
    }
    let mut queue: std::collections::VecDeque<_> = incoming
        .iter()
        .filter(|(_, v)| **v == 0)
        .map(|(id, _)| id.clone())
        .collect();
    let mut visited = BTreeSet::new();
    while let Some(id) = queue.pop_front() {
        visited.insert(id.clone());
        for next in outgoing.get(&id).into_iter().flatten() {
            let value = depth[&id] + 1;
            depth
                .entry(next.clone())
                .and_modify(|v| *v = (*v).max(value));
            if let Some(count) = incoming.get_mut(next) {
                *count -= 1;
                if *count == 0 {
                    queue.push_back(next.clone());
                }
            }
        }
    }
    let last = depth.values().max().copied().unwrap_or(0) + 1;
    let mut slots = BTreeMap::new();
    for n in &d.nodes {
        let level = if visited.contains(&n.id) {
            depth[&n.id]
        } else {
            last
        };
        let slot = slots.entry(level).or_insert(0);
        let (x, y) = if matches!(
            mode,
            LayoutMode::TopToBottom | LayoutMode::PowerTree | LayoutMode::Hierarchical
        ) {
            (40.0 + *slot as f64 * 320.0, 100.0 + level as f64 * 180.0)
        } else {
            (40.0 + level as f64 * 420.0, 100.0 + *slot as f64 * 170.0)
        };
        *slot += 1;
        let p = d.layout.positions.entry(n.id.clone()).or_insert(Position {
            x,
            y,
            width: 260.0,
            height: 110.0,
        });
        p.x = x;
        p.y = y;
    }
    d.layout.mode = mode;
}

/// A summary of referenced checks only, never certification of a whole component.
pub fn aggregate_related_results(outcomes: &[&str]) -> &'static str {
    if outcomes.contains(&"FAIL") {
        "FAIL"
    } else if outcomes.contains(&"STALE") {
        "STALE"
    } else if outcomes.contains(&"WARNING") {
        "WARNING"
    } else if outcomes.is_empty()
        || outcomes
            .iter()
            .any(|o| !matches!(*o, "PASS" | "NOT_APPLICABLE"))
    {
        "NOT_VERIFIED"
    } else if outcomes.iter().all(|o| *o == "NOT_APPLICABLE") {
        "NOT_APPLICABLE"
    } else {
        "PASS"
    }
}
