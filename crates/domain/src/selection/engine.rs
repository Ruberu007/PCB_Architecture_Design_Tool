//! Deterministic selection completeness, integration and power impact; no AI authority.
use super::*;
use crate::{
    components::{self, Basis, Identity, Lifecycle, Review, Status, Value},
    functional::{self, FunctionalBlock},
    power::{self, Entity},
};
use std::collections::HashSet;
pub struct Context<'a> {
    pub upstream_stamp: &'a str,
    pub ready: bool,
    pub blocks: &'a [FunctionalBlock],
    pub functional_dependencies: &'a [functional::Dependency],
    pub interfaces: &'a [functional::Interface],
    pub components: &'a [components::Component],
    pub candidates: &'a [components::Candidate],
    pub parameters: &'a [components::Parameter],
    pub evaluations: &'a [components::Evaluation],
    pub selections: &'a [Selection],
    pub allocations: &'a [Allocation],
    pub alternatives: &'a [Alternative],
    pub dependencies: &'a [Dependency],
    pub exceptions: &'a [Exception],
    pub reviews: &'a [IssueReview],
    pub power: Option<&'a power::Baseline>,
    pub technical_stamp: &'a str,
}
pub fn active(s: &Selection) -> bool {
    !s.deleted && s.input.status == SelectionStatus::Selected && s.input.role != Role::Alternative
}
pub fn related_stamp(upstream: &str, s: &Selection) -> String {
    format!("{upstream}:{}:{}", s.id, s.revision)
}
// One explicit field per audit/issue column keeps snapshot writes reviewable.
#[allow(clippy::too_many_arguments)]
fn issue(
    v: &mut Validation,
    key: String,
    kind: &str,
    severity: Severity,
    description: String,
    s: Option<&Selection>,
    blocks: Vec<String>,
    req: Vec<String>,
    blocking: bool,
    waivable: bool,
) {
    v.issues.push(Issue {
        key,
        issue_type: kind.into(),
        severity,
        description,
        selection_id: s.map(|x| x.id.clone()),
        block_ids: blocks,
        requirement_ids: req,
        component_ids: s
            .map(|s| vec![s.input.component_id.clone()])
            .unwrap_or_default(),
        evidence_ids: vec![],
        origin: "RULE_DETECTED".into(),
        status: IssueStatus::Open,
        blocking,
        waivable,
        exception_id: None,
    });
}
pub fn evaluate(c: &Context<'_>) -> Validation {
    let mut v = Validation {
        id: String::new(),
        fingerprint: String::new(),
        status: "CURRENT".into(),
        can_approve: false,
        summary: Summary {
            functional_blocks: c.blocks.len(),
            ..Default::default()
        },
        completeness: vec![],
        issues: vec![],
        integration: vec![],
        power_impacts: vec![],
        created_at: String::new(),
    };
    if !c.ready {
        issue(&mut v,"PREREQUISITES".into(),"MISSING_EVIDENCE",Severity::Critical,"Current selected architecture, functional/power baselines and reviewed candidate baseline are required".into(),None,vec![],vec![],true,false);
    }
    let selections = c
        .selections
        .iter()
        .filter(|s| active(s))
        .collect::<Vec<_>>();
    let mut parts = HashSet::new();
    let mut refs = HashSet::new();
    for s in &selections {
        v.summary.physical_components += u64::from(s.input.quantity);
        if !parts.insert(&s.input.component_id) {
            issue(
                &mut v,
                format!("DUPLICATE:{}", s.id),
                "CONFLICTING_SELECTION",
                Severity::Critical,
                "Accidental duplicate component type; use quantity for physical instances".into(),
                Some(s),
                vec![],
                vec![],
                true,
                false,
            );
        }
        for r in &s.input.reference_designators {
            if !refs.insert(r) {
                issue(
                    &mut v,
                    format!("REF:{}:{r}", s.id),
                    "CONFLICTING_SELECTION",
                    Severity::Critical,
                    "Physical reference designator is duplicated".into(),
                    Some(s),
                    vec![],
                    vec![],
                    true,
                    false,
                );
            }
        }
        let part = c.components.iter().find(|p| p.id == s.input.component_id);
        if s.input.quantity == 0
            || part.is_none()
            || part.is_some_and(|p| p.identity_status != Identity::IdentityConfirmed)
        {
            issue(
                &mut v,
                format!("IDENTITY:{}", s.id),
                "INCOMPATIBLE_COMPONENT",
                Severity::Critical,
                "Selected component identity is absent/unconfirmed, or quantity is invalid".into(),
                Some(s),
                vec![],
                vec![],
                true,
                false,
            );
        }
        if s.upstream_stamp != c.upstream_stamp {
            issue(
                &mut v,
                format!("STALE:{}", s.id),
                "MISSING_EVIDENCE",
                Severity::High,
                "Selection requires explicit revalidation after upstream changes".into(),
                Some(s),
                vec![],
                vec![],
                true,
                false,
            );
        }
        if part.is_some_and(|p| {
            matches!(
                p.lifecycle,
                Lifecycle::Obsolete
                    | Lifecycle::NotRecommendedForNewDesigns
                    | Lifecycle::LastTimeBuy
                    | Lifecycle::Unknown
            )
        }) {
            issue(
                &mut v,
                format!("LIFECYCLE:{}", s.id),
                "LIFECYCLE_RISK",
                Severity::Medium,
                "Lifecycle is unknown or carries a manufacturer lifecycle risk".into(),
                Some(s),
                vec![],
                vec![],
                true,
                true,
            );
        }
        issue(
            &mut v,
            format!("AVAILABILITY:{}", s.id),
            "AVAILABILITY_RISK",
            Severity::Low,
            "Procurement availability, cost and lead time are UNKNOWN; no distributor integration"
                .into(),
            Some(s),
            vec![],
            vec![],
            false,
            true,
        );
        let allocations = c
            .allocations
            .iter()
            .filter(|a| !a.deleted && a.input.selection_id == s.id)
            .collect::<Vec<_>>();
        if allocations.is_empty() {
            issue(
                &mut v,
                format!("UNALLOCATED:{}", s.id),
                "MISSING_SELECTION",
                Severity::High,
                "Selected physical component has no functional allocation".into(),
                Some(s),
                vec![],
                vec![],
                true,
                true,
            );
        }
        for a in &allocations {
            let b = c.blocks.iter().find(|b| b.id == a.input.block_id);
            if b.is_none() || a.upstream_stamp != related_stamp(c.upstream_stamp, s) {
                issue(
                    &mut v,
                    format!("ALLOCATION:{}", a.id),
                    "MISSING_EVIDENCE",
                    Severity::High,
                    "Allocation references a missing/stale block or selection revision".into(),
                    Some(s),
                    vec![a.input.block_id.clone()],
                    vec![],
                    true,
                    false,
                );
                continue;
            }
            let evaluation = c.evaluations.iter().rev().find(|e| {
                e.component_id == s.input.component_id
                    && e.functional_block_id == a.input.block_id
                    && e.status == "CURRENT"
            });
            match evaluation {
                None => issue(
                    &mut v,
                    format!("EVALUATION:{}:{}", s.id, a.input.block_id),
                    "MISSING_EVIDENCE",
                    Severity::High,
                    "No current Milestone 7 evaluation for this component/block allocation".into(),
                    Some(s),
                    vec![a.input.block_id.clone()],
                    b.unwrap().input.requirement_ids.clone(),
                    true,
                    true,
                ),
                Some(e) => {
                    for r in &e.results {
                        if r.status == Status::Fail || (r.mandatory && r.status != Status::Pass) {
                            issue(
                                &mut v,
                                format!("COMPAT:{}:{}:{}", s.id, a.input.block_id, r.constraint_id),
                                if r.parameter.contains("INTERFACE")
                                    || r.parameter.contains("LOGIC")
                                {
                                    "INTERFACE_CONFLICT"
                                } else if r.parameter.contains("PACKAGE") {
                                    "PACKAGE_CONSTRAINT"
                                } else {
                                    "INCOMPATIBLE_COMPONENT"
                                },
                                if r.status == Status::Fail && r.mandatory {
                                    Severity::Critical
                                } else {
                                    Severity::High
                                },
                                format!("{}: {:?}; {}", r.parameter, r.status, r.explanation),
                                Some(s),
                                vec![a.input.block_id.clone()],
                                r.requirement_ids.clone(),
                                true,
                                r.status != Status::Fail || !r.requirement_ids.is_empty(),
                            );
                        }
                    }
                }
            }
        }
        let power = assess_power(c, s, &allocations);
        if power.status != PowerStatus::NoChange {
            issue(
                &mut v,
                format!("POWER:{}", s.id),
                if power.status == PowerStatus::Conflict {
                    "POWER_CONFLICT"
                } else {
                    "MISSING_EVIDENCE"
                },
                Severity::High,
                format!(
                    "Power {:?}: {}",
                    power.status,
                    power.observed_differences.join("; ")
                ),
                Some(s),
                allocations
                    .iter()
                    .map(|a| a.input.block_id.clone())
                    .collect(),
                vec![],
                true,
                power.status != PowerStatus::Conflict,
            );
            v.summary.power_review_required += 1;
        }
        v.power_impacts.push(power);
    }
    v.summary.component_types = parts.len();
    for b in c.blocks {
        let allocations = c
            .allocations
            .iter()
            .filter(|a| {
                !a.deleted
                    && a.input.block_id == b.id
                    && selections.iter().any(|s| {
                        s.id == a.input.selection_id
                            && a.upstream_stamp == related_stamp(c.upstream_stamp, s)
                    })
            })
            .collect::<Vec<_>>();
        let implemented = allocations
            .iter()
            .any(|a| a.input.status == AllocationStatus::Implemented);
        let status = if implemented {
            "IMPLEMENTED"
        } else if allocations
            .iter()
            .any(|a| a.input.status == AllocationStatus::PartiallyImplemented)
        {
            "PARTIALLY_IMPLEMENTED"
        } else if allocations.is_empty() {
            "NOT_IMPLEMENTED"
        } else {
            "NOT_VERIFIED"
        };
        match status {
            "IMPLEMENTED" => v.summary.implemented += 1,
            "PARTIALLY_IMPLEMENTED" => v.summary.partial += 1,
            "NOT_IMPLEMENTED" => v.summary.not_implemented += 1,
            _ => v.summary.not_verified += 1,
        }
        v.completeness.push(Completeness{block_id:b.id.clone(),status:status.into(),selection_ids:allocations.iter().map(|a|a.input.selection_id.clone()).collect(),rationale:"Engineer-declared functional allocation with reviewed evidence; does not establish complete schematic implementation or infer quantity/channel coverage".into()});
        if status != "IMPLEMENTED" && b.input.necessity != functional::Necessity::Optional {
            issue(
                &mut v,
                format!("BLOCK:{}", b.id),
                "MISSING_SELECTION",
                Severity::High,
                format!("{}: {status}", b.input.name),
                None,
                vec![b.id.clone()],
                b.input.requirement_ids.clone(),
                true,
                true,
            );
        }
    }
    // Dependencies derive from actual approved edges; they never auto-select supporting ICs.
    for s in &selections {
        let blocks = c
            .allocations
            .iter()
            .filter(|a| !a.deleted && a.input.selection_id == s.id)
            .map(|a| a.input.block_id.as_str())
            .collect::<HashSet<_>>();
        let mut requirements = vec![(
            "POWER_SUPPLY".to_string(),
            None,
            "Power supply mapping, startup and shutdown conditions".to_string(),
        )];
        for d in c
            .functional_dependencies
            .iter()
            .filter(|d| blocks.contains(d.input.source_block_id.as_str()))
        {
            requirements.push((
                format!("FUNCTIONAL:{}", d.id),
                Some(d.input.target_block_id.clone()),
                format!(
                    "Approved dependency {:?}: {}",
                    d.input.dependency_type, d.input.reason
                ),
            ));
        }
        for i in c.interfaces.iter().filter(|i| {
            blocks.contains(i.input.source_block_id.as_str())
                || blocks.contains(i.input.target_block_id.as_str())
        }) {
            let other = if blocks.contains(i.input.source_block_id.as_str()) {
                &i.input.target_block_id
            } else {
                &i.input.source_block_id
            };
            requirements.push((format!("INTERFACE:{}",i.id),Some(other.clone()),format!("{:?} {:?}: protocol, direction, logic levels, performance and pin availability require review",i.input.interface_type,i.input.direction)));
        }
        for parameter in c.parameters.iter().filter(|p| {
            p.component_id == s.input.component_id
                && p.review_status == Review::Reviewed
                && p.evidence.review_status == crate::research::EvidenceReview::Approved
                && matches!(
                    p.source_authority,
                    crate::research::TrustTier::Tier1Manufacturer
                        | crate::research::TrustTier::Tier2AuthorizedDistributor
                )
        }) {
            if [
                "REQUIRES_EXTERNAL_CLOCK",
                "REQUIRES_RESET",
                "REQUIRES_PROGRAMMING",
                "REQUIRES_DEBUG",
                "REQUIRES_RF_INTERFACE",
                "REQUIRES_ANTENNA",
                "REQUIRES_SIM_INTERFACE",
                "REQUIRES_LEVEL_SHIFTING",
                "REQUIRES_TERMINATION",
                "REQUIRES_PROTECTION",
                "REQUIRES_EXTERNAL_MEMORY",
                "REQUIRES_REFERENCE_VOLTAGE",
            ]
            .contains(&parameter.input.parameter.as_str())
                && (matches!(parameter.input.value, Value::Boolean { value: true })
                    || matches!(&parameter.input.value,Value::Enum{value} if value=="REQUIRED"))
            {
                requirements.push((format!("DATASHEET:{}",parameter.id),None,format!("Reviewed manufacturer requirement {}: {}; identify its actual external or integrated implementation without auto-selecting an IC",parameter.input.parameter,parameter.input.excerpt)));
            }
        }
        for (kind, block, description) in requirements {
            let requirement_key = format!("INTEGRATION:{}:{kind}", s.id);
            let manual = c
                .dependencies
                .iter()
                .filter(|d| {
                    !d.deleted
                        && d.input.selection_id == s.id
                        && d.upstream_stamp == related_stamp(c.upstream_stamp, s)
                })
                .rev()
                .find(|d| d.input.requirement_key.as_deref() == Some(requirement_key.as_str()));
            let mut status = manual
                .map(|d| d.input.status)
                .unwrap_or(IntegrationStatus::NotVerified);
            if matches!(
                status,
                IntegrationStatus::Satisfied | IntegrationStatus::NotApplicable
            ) && !manual.is_some_and(|d| {
                let quoted = !d.input.evidence_ids.is_empty()
                    && d.input.evidence_ids.iter().all(|id| {
                        c.parameters.iter().any(|p| {
                            p.evidence.id == *id
                                && p.review_status == Review::Reviewed
                                && p.evidence.review_status
                                    == crate::research::EvidenceReview::Approved
                                && (!d.input.integrated || p.component_id == s.input.component_id)
                        })
                    });
                let integrated = d.input.integrated
                    && d.input
                        .related_selection_id
                        .as_ref()
                        .is_none_or(|id| id == &s.id)
                    && d.input.related_block_id.as_ref().is_none_or(|block| {
                        c.allocations.iter().any(|a| {
                            !a.deleted
                                && a.input.selection_id == s.id
                                && a.input.block_id == *block
                                && a.input.status == AllocationStatus::Implemented
                                && a.upstream_stamp == related_stamp(c.upstream_stamp, s)
                        })
                    });
                let allocated = !d.input.integrated
                    && d.input.allocation_id.as_ref().is_some_and(|id| {
                        c.allocations.iter().any(|a| {
                            !a.deleted
                                && a.id == *id
                                && a.input.status == AllocationStatus::Implemented
                                && d.input
                                    .related_block_id
                                    .as_ref()
                                    .is_none_or(|block| a.input.block_id == *block)
                                && selections.iter().any(|peer| {
                                    peer.id == a.input.selection_id
                                        && a.upstream_stamp == related_stamp(c.upstream_stamp, peer)
                                })
                        })
                    });
                quoted && (integrated || allocated)
            }) {
                status = IntegrationStatus::NotVerified;
            }
            let key = format!("INTEGRATION:{}:{kind}", s.id);
            v.integration.push(IntegrationCheck {
                key: key.clone(),
                selection_id: s.id.clone(),
                dependency_type: kind,
                description: description.clone(),
                related_block_id: block.clone(),
                status,
                evidence_ids: manual
                    .map(|d| d.input.evidence_ids.clone())
                    .unwrap_or_else(|| {
                        c.parameters
                            .iter()
                            .filter(|p| {
                                requirement_key
                                    == format!("INTEGRATION:{}:DATASHEET:{}", s.id, p.id)
                            })
                            .map(|p| p.evidence.id.clone())
                            .collect()
                    }),
            });
            if !matches!(
                status,
                IntegrationStatus::Satisfied | IntegrationStatus::NotApplicable
            ) {
                issue(
                    &mut v,
                    key,
                    "INTEGRATION_DEPENDENCY",
                    Severity::High,
                    description,
                    Some(s),
                    block.into_iter().collect(),
                    vec![],
                    true,
                    true,
                );
            }
        }
    }
    for d in c
        .dependencies
        .iter()
        .filter(|d| !d.deleted && selections.iter().any(|s| s.id == d.input.selection_id))
    {
        if d.input.requirement_key.is_none()
            && !matches!(
                d.input.status,
                IntegrationStatus::Satisfied | IntegrationStatus::NotApplicable
            )
        {
            issue(
                &mut v,
                format!("MANUAL_DEPENDENCY:{}", d.id),
                "INTEGRATION_DEPENDENCY",
                Severity::High,
                d.input.description.clone(),
                selections
                    .iter()
                    .copied()
                    .find(|s| s.id == d.input.selection_id),
                d.input.related_block_id.clone().into_iter().collect(),
                vec![],
                true,
                true,
            );
        }
    }
    for a in c.alternatives.iter().filter(|a| {
        !a.deleted
            && a.input.status == AlternativeStatus::ApprovedAlternative
            && selections.iter().any(|s| s.id == a.input.selection_id)
    }) {
        if matches!(
            a.input.classification,
            Substitution::NotCompatible | Substitution::NotVerified
        ) {
            issue(
                &mut v,
                format!("SUBSTITUTION:{}", a.id),
                "INCOMPATIBLE_COMPONENT",
                Severity::High,
                "Alternative substitution compatibility remains unresolved or incompatible".into(),
                None,
                vec![],
                vec![],
                true,
                a.input.classification != Substitution::NotCompatible,
            );
        }
        if a.upstream_stamp != c.upstream_stamp {
            issue(
                &mut v,
                format!("ALTERNATIVE:{}", a.id),
                "MISSING_EVIDENCE",
                Severity::High,
                "Approved alternative is stale and requires substitution review".into(),
                None,
                vec![],
                vec![],
                true,
                false,
            );
        }
    }
    for i in &mut v.issues {
        if let Some(e) = c.exceptions.iter().rev().find(|e| {
            !e.deleted && e.input.issue_key == i.key && e.upstream_stamp == c.technical_stamp
        }) && i.waivable
        {
            i.exception_id = Some(e.id.clone());
            i.status = IssueStatus::AcceptedRisk;
        } else if let Some(r) = c.reviews.iter().rev().find(|r| {
            !r.deleted && r.input.issue_key == i.key && r.upstream_stamp == c.technical_stamp
        }) {
            i.status = r.input.status;
        }
    }
    for row in &mut v.completeness {
        if let Some(exception) = c.exceptions.iter().rev().find(|e| {
            !e.deleted
                && e.upstream_stamp == c.technical_stamp
                && e.input.issue_key == format!("BLOCK:{}", row.block_id)
                && e.input.exception_type == "BLOCK_NOT_APPLICABLE"
        }) {
            if row.status == "NOT_IMPLEMENTED" {
                v.summary.not_implemented = v.summary.not_implemented.saturating_sub(1);
            }
            if row.status == "PARTIALLY_IMPLEMENTED" {
                v.summary.partial = v.summary.partial.saturating_sub(1);
            }
            if row.status == "NOT_VERIFIED" {
                v.summary.not_verified = v.summary.not_verified.saturating_sub(1);
            }
            row.status = "NOT_APPLICABLE".into();
            row.rationale = format!(
                "Explicit controlled block disposition {}: {}",
                exception.id, exception.input.technical_justification
            );
        }
    }
    v.summary.critical_issues = v
        .issues
        .iter()
        .filter(|i| i.severity == Severity::Critical && i.exception_id.is_none())
        .count();
    v.can_approve = c.ready
        && !selections.is_empty()
        && !v
            .issues
            .iter()
            .any(|i| i.blocking && i.exception_id.is_none());
    v
}
fn assess_power(c: &Context<'_>, s: &Selection, allocations: &[&Allocation]) -> PowerImpact {
    let mut out = PowerImpact {
        selection_id: s.id.clone(),
        power_baseline_id: c.power.map(|b| b.id.clone()),
        rail_ids: vec![],
        load_ids: vec![],
        status: PowerStatus::NotVerified,
        observed_differences: vec![],
        proposed_updates: vec![],
        evidence_ids: vec![],
    };
    let Some(b) = c.power else {
        out.observed_differences
            .push("Current approved power baseline unavailable".into());
        return out;
    };
    let mut unknown = false;
    let mut changed = false;
    let mut conflict = false;
    for r in &b.records {
        if let Entity::Load(load) = &r.entity
            && allocations
                .iter()
                .any(|a| a.input.block_id == load.functional_block_id)
        {
            if c.selections
                .iter()
                .filter(|other| {
                    active(other)
                        && c.allocations.iter().any(|a| {
                            !a.deleted
                                && a.input.selection_id == other.id
                                && a.input.block_id == load.functional_block_id
                        })
                })
                .count()
                > 1
            {
                unknown = true;
                out.observed_differences.push(format!("{} is shared by multiple selected components; split reviewed load/domain assumptions before asserting no change",r.id));
            }
            out.load_ids.push(r.id.clone());
            if !out.rail_ids.contains(&load.rail_id) {
                out.rail_ids.push(load.rail_id.clone());
            }
            let relevant = c.evaluations.iter().rev().find(|e| {
                e.component_id == s.input.component_id
                    && e.functional_block_id == load.functional_block_id
                    && e.status == "CURRENT"
            });
            if relevant.is_none_or(|e| {
                !e.results
                    .iter()
                    .any(|r| r.parameter == "SUPPLY_VOLTAGE" && r.status == Status::Pass)
            }) {
                unknown = true;
            }
            if relevant.is_some_and(|e| {
                e.results
                    .iter()
                    .any(|r| r.parameter == "SUPPLY_VOLTAGE" && r.status == Status::Fail)
            }) {
                conflict = true;
                out.observed_differences.push(format!(
                    "{} supply voltage conflicts with {}",
                    r.id, load.rail_id
                ));
            }
            let profiles = b
                .records
                .iter()
                .filter_map(|p| {
                    if let Entity::Profile(profile) = &p.entity {
                        (profile.load_id == r.id).then_some(profile)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            if profiles.is_empty() {
                unknown = true;
            }
            for profile in profiles {
                let mode = b.records.iter().find_map(|m| {
                    if let Entity::Mode(mode) = &m.entity {
                        (m.id == profile.mode_id).then_some(mode.name.as_str())
                    } else {
                        None
                    }
                });
                for (key, assumed) in [
                    ("CURRENT_TYPICAL", &profile.typical),
                    ("CURRENT_MAXIMUM", &profile.maximum),
                    ("CURRENT_PEAK", &profile.peak),
                    ("CURRENT_STARTUP", &profile.inrush),
                ] {
                    let claims =
                        c.parameters
                            .iter()
                            .filter(|p| {
                                p.component_id == s.input.component_id
                                    && p.review_status == Review::Reviewed
                                    && p.evidence.review_status
                                        == crate::research::EvidenceReview::Approved
                                    && matches!(
                                    p.source_authority,
                                    crate::research::TrustTier::Tier1Manufacturer
                                        | crate::research::TrustTier::Tier2AuthorizedDistributor
                                ) && p.input.parameter == key
                                    && if key == "CURRENT_TYPICAL" {
                                        matches!(
                                            p.input.conditions.basis,
                                            Basis::RecommendedOperating
                                                | Basis::GuaranteedLimit
                                                | Basis::TypicalCharacteristic
                                        )
                                    } else {
                                        matches!(
                                            p.input.conditions.basis,
                                            Basis::RecommendedOperating | Basis::GuaranteedLimit
                                        )
                                    }
                                    && p.input.unit.dimension() == components::Unit::A.dimension()
                                    && p.input.conditions.operating_mode.as_deref() == mode
                                    && p.input.conditions.supply_domain.as_deref()
                                        == Some(load.name.as_str())
                            })
                            .collect::<Vec<_>>();
                    if claims.len() != 1 {
                        unknown = true;
                        continue;
                    }
                    let p = claims[0];
                    let value = match &p.input.value {
                        Value::Numeric {
                            typical, maximum, ..
                        } => {
                            if key == "CURRENT_TYPICAL" {
                                *typical
                            } else {
                                *maximum
                            }
                        }
                        _ => None,
                    };
                    let Some((actual, assumed)) = value
                        .map(|v| v * p.input.unit.factor() * f64::from(s.input.quantity))
                        .zip(assumed.si(power::Dimension::Current))
                    else {
                        unknown = true;
                        continue;
                    };
                    out.evidence_ids.push(p.evidence.id.clone());
                    if (actual - assumed).abs() > 1e-9 {
                        changed = true;
                        out.observed_differences.push(format!("{} mode {} {key}: baseline {assumed} A; selected quantity {} gives {actual} A",r.id,profile.mode_id,s.input.quantity));
                        out.proposed_updates.push(format!(
                            "Review {} {key}; no approved power input changed",
                            r.id
                        ));
                    }
                }
            }
        }
    }
    if out.load_ids.is_empty() {
        unknown = true;
        out.observed_differences
            .push("No unambiguous selected-component to approved power-load mapping".into());
    }
    if unknown {
        out.observed_differences.push(
            "Mode/domain/voltage/current/startup or quantity applicability remains NOT VERIFIED"
                .into(),
        );
    }
    out.status = if conflict {
        PowerStatus::Conflict
    } else if changed {
        PowerStatus::ReviewRequired
    } else if unknown {
        PowerStatus::NotVerified
    } else {
        PowerStatus::NoChange
    };
    out
}
