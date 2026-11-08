//! Functional allocation is not physical implementation or electrical verification.
use crate::DomainError;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
macro_rules! vocabulary {($name:ident {$($value:ident),+ $(,)?}) => {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
    #[serde(rename_all="SCREAMING_SNAKE_CASE")]
    pub enum $name {$($value),+}
};}
vocabulary!(Category {
    Processing,
    Cellular,
    Gnss,
    Ble,
    Wifi,
    Rf,
    Power,
    Battery,
    Charging,
    Protection,
    Interface,
    Sensor,
    Storage,
    Security,
    Clock,
    Reset,
    Debug,
    UserInterface,
    Actuator,
    Analog,
    Digital,
    Isolation,
    Communication,
    MechanicalInterface,
    Other
});
vocabulary!(BlockRole {
    PrimaryFunction,
    SupportingFunction,
    InterfaceFunction,
    ProtectionFunction,
    InfrastructureFunction
});
vocabulary!(Necessity {
    Required,
    ConditionallyRequired,
    Optional
});
vocabulary!(Origin {
    RequirementDerived,
    ArchitectureDerived,
    EvidenceDerived,
    AiSuggested,
    EngineerAdded
});
vocabulary!(Review {
    Draft,
    PendingReview,
    Approved,
    Rejected,
    NeedsClarification,
    Superseded
});
vocabulary!(Integration {
    Integrated,
    External,
    Undecided
});
vocabulary!(DependencyType {
    Requires,
    Supplies,
    Controls,
    CommunicatesWith,
    Clocks,
    Resets,
    Protects,
    Measures,
    Other
});
vocabulary!(InterfaceType {
    Uart,
    Spi,
    I2c,
    Usb,
    Can,
    CanFd,
    Ethernet,
    Gpio,
    Pwm,
    Adc,
    Dac,
    I2s,
    Sdio,
    Pcie,
    Lvds,
    Rf,
    Analog,
    Digital,
    Power,
    Clock,
    Reset,
    Swd,
    Jtag,
    Other
});
vocabulary!(Direction {
    Input,
    Output,
    Bidirectional,
    Unspecified
});
vocabulary!(AllocationStatus {
    Allocated,
    PartiallyAllocated,
    NotAllocated,
    NeedsReview
});
vocabulary!(Severity {
    Critical,
    High,
    Medium,
    Low,
    Info
});
vocabulary!(IssueOrigin {
    RuleDetected,
    AiSuggested,
    EngineerAdded
});
vocabulary!(IssueStatus {
    Open,
    UnderReview,
    Resolved,
    AcceptedRisk,
    NotApplicable
});
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct BlockInput {
    pub name: String,
    pub description: String,
    pub category: Category,
    pub roles: Vec<BlockRole>,
    pub necessity: Necessity,
    pub integration: Integration,
    pub integrated_into: Option<String>,
    pub parent_block_id: Option<String>,
    pub reason: String,
    pub requirement_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub capability_ids: Vec<String>,
    pub assumptions: Vec<String>,
    pub limitations: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionalBlock {
    pub id: String,
    pub project_id: String,
    pub architecture_id: String,
    pub selection_id: String,
    #[serde(flatten)]
    pub input: BlockInput,
    pub origin: Origin,
    pub status: Review,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub original: BlockInput,
    pub review_required: bool,
    pub verification_status: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DependencyInput {
    pub source_block_id: String,
    pub target_block_id: String,
    pub dependency_type: DependencyType,
    pub necessity: Necessity,
    pub reason: String,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Dependency {
    pub id: String,
    #[serde(flatten)]
    pub input: DependencyInput,
    pub origin: Origin,
    pub status: Review,
    pub revision: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub name: String,
    pub value: Option<String>,
    pub unit: Option<String>,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InterfaceInput {
    pub source_block_id: String,
    pub target_block_id: String,
    pub interface_type: InterfaceType,
    pub direction: Direction,
    pub description: String,
    pub parameters: Vec<Parameter>,
    pub evidence_ids: Vec<String>,
    pub assumptions: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Interface {
    pub id: String,
    #[serde(flatten)]
    pub input: InterfaceInput,
    pub origin: Origin,
    pub status: Review,
    pub revision: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AllocationInput {
    pub block_id: String,
    pub requirement_id: String,
    pub reason: String,
    pub partial: bool,
    pub evidence_ids: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Allocation {
    pub id: String,
    #[serde(flatten)]
    pub input: AllocationInput,
    pub origin: Origin,
    pub status: Review,
    pub revision: i64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AllocationRow {
    pub requirement_id: String,
    pub title: String,
    pub mandatory: bool,
    pub block_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub status: AllocationStatus,
    pub explanation: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Issue {
    pub id: String,
    pub category: String,
    pub severity: Severity,
    pub description: String,
    pub block_ids: Vec<String>,
    pub requirement_ids: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub origin: IssueOrigin,
    pub status: IssueStatus,
    pub rationale: String,
    pub suggested_category: Option<Category>,
    pub suggested_name: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Baseline {
    pub id: String,
    pub project_id: String,
    pub selection_id: String,
    pub architecture_id: String,
    pub fingerprint: String,
    pub status: String,
    pub rationale: String,
    pub acknowledged: bool,
    pub actor: String,
    pub created_at: String,
    pub blocks: Vec<FunctionalBlock>,
    pub dependencies: Vec<Dependency>,
    pub interfaces: Vec<Interface>,
    pub allocations: Vec<Allocation>,
    pub issues: Vec<Issue>,
    pub assumptions: Vec<String>,
    pub requirement_revisions: Vec<(String, i64)>,
    pub evidence_revisions: Vec<(String, i64)>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Validation {
    pub id: String,
    pub fingerprint: String,
    pub created_at: String,
    pub issues: Vec<Issue>,
    pub allocations: Vec<AllocationRow>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IssueDecisionHistory {
    pub issue_id: String,
    pub selection_id: String,
    pub status: IssueStatus,
    pub rationale: String,
    pub applicable: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionalWorkspace {
    pub selection: Option<crate::comparison::Selection>,
    pub selection_current: bool,
    pub fingerprint: String,
    pub blocks: Vec<FunctionalBlock>,
    pub dependencies: Vec<Dependency>,
    pub interfaces: Vec<Interface>,
    pub allocations: Vec<Allocation>,
    pub allocation_matrix: Vec<AllocationRow>,
    pub issues: Vec<Issue>,
    pub validations: Vec<Validation>,
    pub baselines: Vec<Baseline>,
    pub approved_requirements: Vec<crate::requirements::EngineeringRequirement>,
    pub evidence: Vec<crate::research::EngineeringEvidence>,
    pub sources: Vec<crate::research::EngineeringSource>,
    pub decomposition_runs: Vec<DecompositionRun>,
    #[serde(default)]
    pub issue_review_history: Vec<IssueDecisionHistory>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecompositionRun {
    pub id: String,
    pub origin: Origin,
    pub provider: Option<String>,
    pub model: Option<String>,
    pub created_at: String,
    pub assumptions: Vec<String>,
    pub risks: Vec<String>,
    pub missing_capabilities: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProposedBlock {
    pub key: String,
    pub input: BlockInput,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decomposition {
    pub blocks: Vec<ProposedBlock>,
    pub dependencies: Vec<DependencyInput>,
    pub interfaces: Vec<InterfaceInput>,
    pub requirement_allocations: Vec<AllocationInput>,
    pub missing_capabilities: Vec<String>,
    pub assumptions: Vec<String>,
    pub risks: Vec<String>,
}
fn text(s: &str, max: usize) -> Result<(), DomainError> {
    crate::comparison::check_text(s, max)
}
pub fn unique(ids: &[String]) -> bool {
    let mut seen = HashSet::new();
    ids.iter().all(|id| seen.insert(id))
}
impl BlockInput {
    pub fn validate(&self) -> Result<(), DomainError> {
        text(&self.name, 160)?;
        text(&self.description, 3000)?;
        text(&self.reason, 2000)?;
        if self.roles.is_empty()
            || self.roles.len() > 5
            || self.requirement_ids.len() > 100
            || self.evidence_ids.len() > 32
            || self.capability_ids.len() > 32
            || !unique(&self.requirement_ids)
            || !unique(&self.evidence_ids)
            || !unique(&self.capability_ids)
        {
            return Err(DomainError("Invalid or duplicate block relationships"));
        }
        let roles = self
            .roles
            .iter()
            .map(|r| format!("{r:?}"))
            .collect::<Vec<_>>();
        if !unique(&roles) || self.assumptions.len() > 24 || self.limitations.len() > 24 {
            return Err(DomainError("Invalid block roles or notes"));
        }
        for note in self.assumptions.iter().chain(&self.limitations) {
            text(note, 1500)?;
        }
        if self.integration != Integration::Integrated && self.integrated_into.is_some() {
            return Err(DomainError(
                "Only an integrated function may name an integration host",
            ));
        }
        Ok(())
    }
}
pub fn validate_hierarchy(blocks: &[FunctionalBlock]) -> Result<(), DomainError> {
    if let Some(first) = blocks.first()
        && blocks.iter().any(|b| {
            b.project_id != first.project_id
                || b.selection_id != first.selection_id
                || b.architecture_id != first.architecture_id
        })
    {
        return Err(DomainError(
            "Blocks must belong to the same project and selected architecture baseline",
        ));
    }
    let ids = blocks.iter().map(|b| b.id.as_str()).collect::<HashSet<_>>();
    if ids.len() != blocks.len() {
        return Err(DomainError("Duplicate block IDs"));
    }
    let blocks = blocks
        .iter()
        .filter(|b| !matches!(b.status, Review::Rejected | Review::Superseded))
        .collect::<Vec<_>>();
    let ids = blocks.iter().map(|b| b.id.as_str()).collect::<HashSet<_>>();
    for integrated in [false, true] {
        let mut parents = HashMap::new();
        for b in &blocks {
            let parent = if integrated {
                &b.input.integrated_into
            } else {
                &b.input.parent_block_id
            };
            if let Some(p) = parent {
                if !ids.contains(p.as_str()) || p == &b.id {
                    return Err(DomainError("Invalid parent or integration host"));
                }
                parents.insert(b.id.as_str(), p.as_str());
            }
        }
        for b in &blocks {
            let mut path = HashSet::new();
            let mut at = b.id.as_str();
            while let Some(next) = parents.get(at) {
                if !path.insert(at) {
                    return Err(DomainError(
                        "Circular hierarchy or integration relationship",
                    ));
                }
                at = next;
            }
        }
    }
    Ok(())
}
fn endpoints(source: &str, target: &str, blocks: &[FunctionalBlock]) -> Result<(), DomainError> {
    if source == target
        || ![source, target].iter().all(|id| {
            blocks
                .iter()
                .any(|b| b.id == *id && !matches!(b.status, Review::Rejected | Review::Superseded))
        })
    {
        return Err(DomainError(
            "Invalid, rejected, missing or self-referencing endpoint",
        ));
    }
    Ok(())
}
pub fn validate_dependencies(
    items: &[Dependency],
    blocks: &[FunctionalBlock],
) -> Result<(), DomainError> {
    let mut seen = HashSet::new();
    let mut graph: HashMap<&str, Vec<&str>> = HashMap::new();
    for d in items
        .iter()
        .filter(|d| !matches!(d.status, Review::Rejected | Review::Superseded))
    {
        endpoints(&d.input.source_block_id, &d.input.target_block_id, blocks)?;
        text(&d.input.reason, 2000)?;
        if d.input.evidence_ids.len() > 32
            || !unique(&d.input.evidence_ids)
            || !seen.insert((
                &d.input.source_block_id,
                &d.input.target_block_id,
                format!("{:?}", d.input.dependency_type),
            ))
        {
            return Err(DomainError(
                "Duplicate dependency or invalid evidence links",
            ));
        }
        if matches!(
            d.input.dependency_type,
            DependencyType::Requires
                | DependencyType::Supplies
                | DependencyType::Clocks
                | DependencyType::Resets
        ) {
            // REQUIRES runs consumer -> provider; SUPPLIES/CLOCKS/RESETS run provider -> consumer.
            // Canonicalize them before cycle detection so A REQUIRES B + B SUPPLIES A is not a false cycle.
            let (consumer, provider) = if d.input.dependency_type == DependencyType::Requires {
                (&d.input.source_block_id, &d.input.target_block_id)
            } else {
                (&d.input.target_block_id, &d.input.source_block_id)
            };
            graph.entry(consumer).or_default().push(provider);
        }
    }
    fn visit<'a>(
        node: &'a str,
        graph: &HashMap<&'a str, Vec<&'a str>>,
        path: &mut HashSet<&'a str>,
        done: &mut HashSet<&'a str>,
    ) -> bool {
        if done.contains(node) {
            return false;
        }
        if !path.insert(node) {
            return true;
        }
        if graph
            .get(node)
            .is_some_and(|next| next.iter().any(|n| visit(n, graph, path, done)))
        {
            return true;
        }
        path.remove(node);
        done.insert(node);
        false
    }
    let mut done = HashSet::new();
    for node in graph.keys() {
        if visit(node, &graph, &mut HashSet::new(), &mut done) {
            return Err(DomainError(
                "Circular required, supply, clock or reset dependency",
            ));
        }
    }
    Ok(())
}
pub fn validate_interfaces(
    items: &[Interface],
    blocks: &[FunctionalBlock],
) -> Result<(), DomainError> {
    let mut seen = HashSet::new();
    for i in items
        .iter()
        .filter(|i| !matches!(i.status, Review::Rejected | Review::Superseded))
    {
        endpoints(&i.input.source_block_id, &i.input.target_block_id, blocks)?;
        text(&i.input.description, 2000)?;
        let mut pair = [
            i.input.source_block_id.as_str(),
            i.input.target_block_id.as_str(),
        ];
        pair.sort();
        if !seen.insert((pair, format!("{:?}", i.input.interface_type)))
            || i.input.parameters.len() > 24
            || i.input.assumptions.len() > 24
            || i.input.evidence_ids.len() > 32
            || !unique(&i.input.evidence_ids)
        {
            return Err(DomainError(
                "Duplicate interface or invalid parameter limits",
            ));
        }
        let mut names = HashSet::new();
        for p in &i.input.parameters {
            text(&p.name, 100)?;
            if !names.insert(p.name.to_lowercase())
                || p.value.as_ref().is_some_and(|v| v.len() > 300)
                || p.unit.as_ref().is_some_and(|u| u.len() > 40)
                || p.evidence_ids.len() > 32
                || !unique(&p.evidence_ids)
            {
                return Err(DomainError("Invalid or duplicate interface parameter"));
            }
        }
        for note in &i.input.assumptions {
            text(note, 1500)?;
        }
    }
    Ok(())
}
/// Required support is context dependent; these are investigation prompts, not imposed external ICs.
pub fn supporting_patterns(category: Category) -> &'static [(Category, &'static str)] {
    match category {
        Category::Cellular => &[
            (Category::Interface, "SIM / subscriber identity function"),
            (Category::Rf, "Cellular RF / antenna function"),
            (Category::Power, "Cellular supply function"),
        ],
        Category::Gnss => &[
            (Category::Rf, "GNSS RF / antenna function"),
            (Category::Interface, "GNSS host communication function"),
            (Category::Power, "GNSS supply function"),
        ],
        Category::Processing => &[
            (Category::Clock, "Processing clock function"),
            (Category::Reset, "Reset / startup function"),
            (Category::Debug, "Programming / debug function"),
            (Category::Power, "Processing supply function"),
        ],
        Category::Charging => &[
            (Category::Interface, "Charging input interface"),
            (
                Category::Protection,
                "Charging input / battery protection function",
            ),
        ],
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn block(id: &str) -> FunctionalBlock {
        let input = BlockInput {
            name: id.into(),
            description: "Conceptual functional responsibility".into(),
            category: Category::Processing,
            roles: vec![
                BlockRole::PrimaryFunction,
                BlockRole::InfrastructureFunction,
            ],
            necessity: Necessity::Required,
            integration: Integration::Undecided,
            integrated_into: None,
            parent_block_id: None,
            reason: "Explicit engineer planning decision".into(),
            requirement_ids: vec![],
            evidence_ids: vec![],
            capability_ids: vec![],
            assumptions: vec![],
            limitations: vec![],
        };
        FunctionalBlock {
            id: id.into(),
            project_id: "p".into(),
            architecture_id: "SYSARCH-001".into(),
            selection_id: "SEL-001".into(),
            original: input.clone(),
            input,
            origin: Origin::EngineerAdded,
            status: Review::Draft,
            revision: 1,
            created_at: String::new(),
            updated_at: String::new(),
            review_required: false,
            verification_status: "NOT_VERIFIED".into(),
        }
    }
    fn dep(a: &str, b: &str, kind: DependencyType) -> Dependency {
        Dependency {
            id: format!("{a}-{b}"),
            input: DependencyInput {
                source_block_id: a.into(),
                target_block_id: b.into(),
                dependency_type: kind,
                necessity: Necessity::ConditionallyRequired,
                reason: "Functional reason, not physical connection".into(),
                evidence_ids: vec![],
            },
            origin: Origin::AiSuggested,
            status: Review::PendingReview,
            revision: 1,
        }
    }
    #[test]
    fn vocabulary_round_trips_keep_roles_origin_necessity_review_and_integration_independent() {
        let b = block("BLOCK-001");
        b.input.validate().unwrap();
        let restored: FunctionalBlock =
            serde_json::from_value(serde_json::to_value(&b).unwrap()).unwrap();
        assert_eq!(restored.id, b.id);
        assert_eq!(restored.input.roles.len(), 2);
        assert_eq!(restored.origin, Origin::EngineerAdded);
        assert_eq!(restored.status, Review::Draft);
        assert_eq!(restored.input.necessity, Necessity::Required);
        assert_eq!(restored.verification_status, "NOT_VERIFIED");
        for (value, token) in [
            (InterfaceType::I2c, "I2C"),
            (InterfaceType::CanFd, "CAN_FD"),
            (InterfaceType::Pcie, "PCIE"),
            (InterfaceType::I2s, "I2S"),
        ] {
            assert_eq!(serde_json::to_value(value).unwrap(), token);
        }
    }
    #[test]
    fn hierarchy_and_integrated_functions_validate_references_duplicates_and_cycles() {
        let a = block("A");
        let mut b = block("B");
        b.input.parent_block_id = Some("A".into());
        b.input.integration = Integration::Integrated;
        b.input.integrated_into = Some("A".into());
        validate_hierarchy(&[a.clone(), b.clone()]).unwrap();
        b.input.parent_block_id = Some("missing".into());
        assert!(validate_hierarchy(&[a.clone(), b.clone()]).is_err());
        b.input.parent_block_id = Some("B".into());
        assert!(validate_hierarchy(&[a.clone(), b.clone()]).is_err());
        b.input.parent_block_id = Some("A".into());
        let mut a = a;
        a.input.parent_block_id = Some("B".into());
        assert!(validate_hierarchy(&[a, b]).is_err());
        assert!(validate_hierarchy(&[block("A"), block("A")]).is_err());
        let mut foreign = block("B");
        foreign.project_id = "other-project".into();
        assert!(validate_hierarchy(&[block("A"), foreign]).is_err());
    }
    #[test]
    fn dependency_validation_rejects_missing_self_duplicates_and_required_cycles() {
        let b = [block("A"), block("B")];
        let a = dep("A", "B", DependencyType::Requires);
        validate_dependencies(std::slice::from_ref(&a), &b).unwrap();
        assert!(validate_dependencies(&[a.clone(), a.clone()], &b).is_err());
        validate_dependencies(&[a, dep("B", "A", DependencyType::Supplies)], &b).unwrap();
        assert!(
            validate_dependencies(
                &[
                    dep("A", "B", DependencyType::Supplies),
                    dep("B", "A", DependencyType::Supplies)
                ],
                &b
            )
            .is_err()
        );
        assert!(validate_dependencies(&[dep("A", "A", DependencyType::Requires)], &b).is_err());
        assert!(
            validate_dependencies(&[dep("A", "missing", DependencyType::Requires)], &b).is_err()
        );
    }
    #[test]
    fn legitimate_bidirectional_communication_is_not_a_prohibited_dependency_cycle() {
        let b = [block("A"), block("B")];
        validate_dependencies(
            &[
                dep("A", "B", DependencyType::CommunicatesWith),
                dep("B", "A", DependencyType::CommunicatesWith),
            ],
            &b,
        )
        .unwrap();
    }
    #[test]
    fn interfaces_preserve_unknowns_and_reject_duplicate_reversed_pairs() {
        let b = [block("A"), block("B")];
        let i = Interface {
            id: "IF-001".into(),
            input: InterfaceInput {
                source_block_id: "A".into(),
                target_block_id: "B".into(),
                interface_type: InterfaceType::Uart,
                direction: Direction::Unspecified,
                description: "Unresolved logic interface".into(),
                parameters: vec![Parameter {
                    name: "Baud rate".into(),
                    value: None,
                    unit: Some("baud".into()),
                    evidence_ids: vec![],
                }],
                evidence_ids: vec![],
                assumptions: vec![],
            },
            origin: Origin::AiSuggested,
            status: Review::PendingReview,
            revision: 1,
        };
        validate_interfaces(std::slice::from_ref(&i), &b).unwrap();
        let restored: Interface =
            serde_json::from_str(&serde_json::to_string(&i).unwrap()).unwrap();
        assert!(restored.input.parameters[0].value.is_none());
        let mut reverse = i.clone();
        reverse.input.source_block_id = "B".into();
        reverse.input.target_block_id = "A".into();
        reverse.input.direction = Direction::Output;
        assert!(validate_interfaces(&[i, reverse], &b).is_err());
    }
    #[test]
    fn block_input_rejects_duplicate_links_and_external_hosts_and_patterns_are_conditional() {
        let mut b = block("A");
        b.input.requirement_ids = vec!["REQ-001".into(), "REQ-001".into()];
        assert!(b.input.validate().is_err());
        b.input.requirement_ids.clear();
        b.input.integrated_into = Some("B".into());
        assert!(b.input.validate().is_err());
        assert!(supporting_patterns(Category::Other).is_empty());
        assert!(
            supporting_patterns(Category::Cellular)
                .iter()
                .any(|(c, _)| *c == Category::Rf)
        );
    }
}
