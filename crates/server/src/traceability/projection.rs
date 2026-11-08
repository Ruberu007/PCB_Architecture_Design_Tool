//! Read-only adapters over authoritative M2–M10 records. No engineering recalculation.
use super::*;
use pcb_domain::{functional, selection, traceability as t};
use std::collections::BTreeMap;
struct Builder {
    p: String,
    nodes: BTreeMap<String, Node>,
    edges: BTreeMap<String, Edge>,
    scope_error: bool,
}
impl Builder {
    #[allow(clippy::too_many_arguments)] // Fixed artifact identity, lifecycle and provenance envelope.
    fn add<T: Serialize>(
        &mut self,
        kind: ArtifactType,
        id: &str,
        title: &str,
        version: impl ToString,
        status: &str,
        base: Option<&str>,
        data: &T,
    ) {
        let data = json!(data);
        if data
            .get("project_id")
            .and_then(Value::as_str)
            .is_some_and(|project| project != self.p)
        {
            self.scope_error = true;
        }
        let key = t::node_id(kind, id);
        self.nodes.insert(
            key.clone(),
            Node {
                id: key,
                project_id: self.p.clone(),
                artifact_type: kind,
                artifact_id: id.into(),
                artifact_version: version.to_string(),
                title: title.into(),
                summary: title.into(),
                lifecycle_status: status.into(),
                source_baseline_id: base.map(str::to_owned),
                data,
            },
        );
    }
    #[allow(clippy::too_many_arguments)] // Explicit typed endpoint pairs and authoritative provenance.
    fn edge(
        &mut self,
        a: ArtifactType,
        aid: &str,
        r: Relationship,
        b: ArtifactType,
        bid: &str,
        record: &str,
        evidence: &[String],
        rationale: &str,
        stale: bool,
    ) {
        let source = t::node_id(a, aid);
        let target = t::node_id(b, bid);
        let key = format!("{source}|{}|{target}", t::token(&r));
        if let Some(e) = self.edges.get_mut(&key) {
            if !e.source_record_ids.contains(&record.to_string()) {
                e.source_record_ids.push(record.into());
            }
            for id in evidence {
                if !e.evidence_ids.contains(id) {
                    e.evidence_ids.push(id.clone())
                }
            }
            if stale {
                e.review_status = ReviewStatus::Stale;
            }
            return;
        }
        let id = format!("TRACE-{}", &digest(&key)[..24]);
        let sv = self
            .nodes
            .get(&source)
            .map(|n| n.artifact_version.clone())
            .unwrap_or_default();
        let tv = self
            .nodes
            .get(&target)
            .map(|n| n.artifact_version.clone())
            .unwrap_or_default();
        self.edges.insert(
            key,
            Edge {
                id,
                project_id: self.p.clone(),
                source_node_id: source,
                target_node_id: target,
                source_version: sv,
                target_version: tv,
                relationship_type: r,
                origin: Origin::ExistingDomainRelationship,
                review_status: if stale {
                    ReviewStatus::Stale
                } else {
                    ReviewStatus::SystemDerived
                },
                source_record_ids: vec![record.into()],
                evidence_ids: evidence.to_vec(),
                rationale: rationale.into(),
                created_at: String::new(),
                updated_at: String::new(),
            },
        );
    }
    fn evidence(
        &mut self,
        kind: ArtifactType,
        id: &str,
        eids: &[String],
        record: &str,
        stale: bool,
    ) {
        for e in eids {
            self.edge(kind,id,Relationship::SupportedByEvidence,ArtifactType::EngineeringEvidence,e,record,std::slice::from_ref(e),"Existing claim-to-evidence association; association is not proof that the claim satisfies a system requirement",stale);
        }
    }
}
fn identity_selection_status(active: bool, historical: bool, rejected: bool) -> &'static str {
    if active {
        "CURRENTLY_SELECTED"
    } else if historical {
        "PREVIOUSLY_SELECTED"
    } else if rejected {
        "REJECTED"
    } else {
        "NEVER_SELECTED"
    }
}
fn state(s: bool) -> &'static str {
    if s { "CURRENT" } else { "STALE" }
}
fn kind_power(k: &str) -> ArtifactType {
    match k {
        "SOURCE" => ArtifactType::PowerSource,
        "RAIL" => ArtifactType::PowerRail,
        "STAGE" => ArtifactType::PowerConversionStage,
        "LOAD" => ArtifactType::PowerLoad,
        _ => ArtifactType::Other,
    }
}
pub async fn build(s: &AppState, p: Uuid, fp: &str) -> Result<Graph, ApiError> {
    use ArtifactType as N;
    use Relationship as R;
    let i = crate::verification::service::inputs(s, p).await?;
    let vw = crate::verification::service::workspace(s, p).await?;
    let cw = crate::completeness::service::workspace(s, p).await?;
    let arch = s.store.comparison_workspace(p).await?;
    let pw = crate::power::service::workspace(&s.store, p).await?;
    let research = crate::research::scope::workspace(&s.store, p).await?;
    let selection_workspace = crate::selection::service::workspace(s, p).await?;
    let component = i.component.as_ref();
    let functional = i.functional.as_ref();
    let power = i.power.as_ref();
    let vb = vw.baselines.last();
    let hb = cw.baselines.last();
    let ready = i.ready
        && vb.is_some_and(|b| b.approval_status.starts_with("APPROVED"))
        && hb.is_some_and(|b| {
            b.approval_status.starts_with("APPROVED")
                && vb.is_some_and(|v| {
                    b.run.verification_baseline_id == v.id
                        && b.run.verification_baseline_version == v.version
                })
        });
    let status = if ready {
        "CURRENT"
    } else if component.is_some() && !i.ready
        || vb.is_some_and(|b| b.approval_status == "STALE")
        || hb.is_some_and(|b| b.approval_status == "STALE")
    {
        "STALE"
    } else {
        "REVIEW_REQUIRED"
    };
    let mut b = Builder {
        p: p.to_string(),
        nodes: BTreeMap::new(),
        edges: BTreeMap::new(),
        scope_error: false,
    };
    for req in &i.requirements {
        b.add(
            N::Requirement,
            &req.id,
            &req.content.title,
            req.content_revision,
            "CURRENT",
            None,
            req,
        );
    }
    let selection = arch.selections.last();
    if let Some(a) = selection {
        b.add(
            N::SystemArchitecture,
            &a.baseline.id,
            &a.baseline.name,
            a.architecture_revision,
            state(a.status == "CURRENT" || a.status == "SELECTED"),
            Some(&a.id),
            &a.baseline,
        );
        b.add(
            N::EngineeringDecision,
            &a.id,
            "Architecture selection decision",
            1,
            state(a.status == "CURRENT" || a.status == "SELECTED"),
            Some(&a.id),
            a,
        );
    }
    for a in &research.architectures {
        b.add(
            N::ReferenceArchitecture,
            &a.id,
            &a.name,
            a.revision,
            if t::token(&a.status) == "ENGINEER_APPROVED" {
                "CURRENT"
            } else {
                "REVIEW_REQUIRED"
            },
            None,
            a,
        );
    }
    let mut sources = research.sources.clone();
    sources.extend(cw.sources.clone());
    sources.extend(i.manual.iter().map(|m| m.source.clone()));
    for source in &sources {
        b.add(
            N::ManufacturerSource,
            &source.id,
            &source.title,
            source.revision,
            if matches!(
                t::token(&source.status).as_str(),
                "STALE" | "REJECTED" | "UNAVAILABLE" | "ERROR"
            ) {
                "STALE"
            } else {
                "CURRENT"
            },
            None,
            source,
        );
    }
    let mut evidence = research.evidence.clone();
    if let Some(c) = component {
        evidence.extend(c.identity_evidence.clone());
    }
    evidence.extend(cw.evidence.clone());
    evidence.extend(i.manual.iter().map(|m| m.evidence.clone()));
    for e in &evidence {
        let valid_source = b
            .nodes
            .get(&t::node_id(N::ManufacturerSource, &e.source_id))
            .is_some_and(|n| {
                n.lifecycle_status == "CURRENT"
                    && n.data.get("content_hash").and_then(Value::as_str)
                        == Some(e.source_hash.as_str())
            });
        let life = if !valid_source {
            "STALE"
        } else if t::token(&e.review_status) == "APPROVED" {
            "CURRENT"
        } else {
            "REVIEW_REQUIRED"
        };
        b.add(
            N::EngineeringEvidence,
            &e.id,
            &e.claim,
            e.revision,
            life,
            None,
            e,
        );
    }
    if let Some(f) = functional {
        for block in &f.blocks {
            b.add(
                N::FunctionalBlock,
                &block.id,
                &block.input.name,
                block.revision,
                state(f.status == "CURRENT" && block.status == functional::Review::Approved),
                Some(&f.id),
                block,
            );
        }
        for d in &f.dependencies {
            b.add(
                N::FunctionalDependency,
                &d.id,
                &d.input.reason,
                d.revision,
                state(f.status == "CURRENT" && d.status == functional::Review::Approved),
                Some(&f.id),
                d,
            );
        }
        for interface in &f.interfaces {
            b.add(
                N::InterBlockInterface,
                &interface.id,
                &interface.input.description,
                interface.revision,
                state(f.status == "CURRENT" && interface.status == functional::Review::Approved),
                Some(&f.id),
                interface,
            );
        }
    }
    if let Some(c) = component {
        for part in &c.components {
            let active = c.selections.iter().any(|sel| {
                !sel.deleted
                    && sel.input.component_id == part.id
                    && sel.input.status == selection::SelectionStatus::Selected
            });
            let historical = selection_workspace.selections.iter().any(|sel| {
                sel.input.component_id == part.id
                    && (sel.deleted || sel.input.status == selection::SelectionStatus::Superseded)
            });
            let rejected = selection_workspace.candidates.candidates.iter().any(|v| {
                v.component_id == part.id && v.status == pcb_domain::components::Review::Rejected
            }) || selection_workspace.selections.iter().any(|sel| {
                sel.input.component_id == part.id
                    && sel.input.status == selection::SelectionStatus::Rejected
            });
            let mut identity = serde_json::to_value(part).expect("component identity");
            identity["selection_context"] = json!({"status":identity_selection_status(active,historical,rejected),"previously_selected":historical,"rejected_in_history":rejected,"stale":!i.ready,"currently_selected":active,"authoritative_component_baseline_id":c.id,"baseline_version":c.version,"baseline_status":c.approval_status,"identity_status":part.identity_status});
            b.add(
                N::ComponentIdentity,
                &part.id,
                &format!(
                    "{} {}",
                    part.input.manufacturer, part.input.manufacturer_part_number
                ),
                part.revision,
                state(part.identity_status == pcb_domain::components::Identity::IdentityConfirmed),
                Some(&c.id),
                &identity,
            );
        }
        for sel in &c.selections {
            let title = c
                .components
                .iter()
                .find(|x| x.id == sel.input.component_id)
                .map(|x| {
                    format!(
                        "{} {} ×{}",
                        x.input.manufacturer, x.input.manufacturer_part_number, sel.input.quantity
                    )
                })
                .unwrap_or_else(|| sel.id.clone());
            b.add(
                N::ComponentSelection,
                &sel.id,
                &title,
                sel.revision,
                state(
                    i.ready
                        && !sel.deleted
                        && sel.input.status == selection::SelectionStatus::Selected,
                ),
                Some(&c.id),
                sel,
            );
        }
        for a in c.allocations.iter().filter(|a| !a.deleted) {
            b.add(
                N::ComponentAllocation,
                &a.id,
                &a.input.capability_description,
                a.revision,
                state(i.ready),
                Some(&c.id),
                a,
            );
        }
        for d in &c.decisions {
            b.add(
                N::EngineeringDecision,
                &d.id,
                &d.input.rationale,
                d.revision,
                state(i.ready && !d.deleted),
                Some(&c.id),
                d,
            );
        }
        for d in &c.dependencies {
            b.add(
                N::Other,
                &d.id,
                &d.input.description,
                d.revision,
                state(i.ready && !d.deleted),
                Some(&c.id),
                d,
            );
        }
        for e in &c.exceptions {
            b.add(
                N::EngineeringDecision,
                &e.id,
                &e.input.technical_justification,
                e.revision,
                state(i.ready && !e.deleted),
                Some(&c.id),
                e,
            );
        }
        for param in &i.parameters {
            b.add(
                N::Other,
                &param.id,
                &param.input.parameter,
                param.revision,
                state(param.review_status == pcb_domain::components::Review::Reviewed),
                Some(&c.id),
                param,
            );
        }
    }
    if let Some(pb) = power {
        if let Some(architecture) = pw.architectures.iter().find(|a| a.id == pb.architecture_id) {
            b.add(
                N::Other,
                &architecture.id,
                &architecture.name,
                architecture.revision,
                state(pb.status == "CURRENT"),
                Some(&pb.id),
                architecture,
            );
        }
        for record in &pb.records {
            b.add(
                kind_power(record.entity.kind()),
                &record.id,
                record.entity.name(),
                record.revision,
                state(pb.status == "CURRENT"),
                Some(&pb.id),
                &record.entity,
            );
        }
        b.add(
            N::Other,
            &format!("CALC:{}", pb.id),
            "Approved M6 power calculation",
            &pb.fingerprint,
            state(pb.status == "CURRENT"),
            Some(&pb.id),
            &pb.calculation,
        );
    }
    for plan in &vw.plans {
        b.add(
            N::VerificationPlan,
            &plan.id,
            &plan.input.acceptance_criteria,
            plan.revision,
            if plan.input.status == pcb_domain::verification::PlanStatus::Reviewed {
                "CURRENT"
            } else {
                "REVIEW_REQUIRED"
            },
            vb.map(|v| v.id.as_str()),
            plan,
        );
    }
    for result in &vw.results {
        b.add(
            N::VerificationResult,
            &result.id,
            &result.summary,
            &result.dependency_fingerprint,
            state(result.execution_state == "COMPLETED"),
            vb.map(|v| v.id.as_str()),
            result,
        );
        for check in &result.checks {
            b.add(
                N::VerificationCheck,
                &check.id,
                &check.explanation,
                &result.dependency_fingerprint,
                state(result.execution_state == "COMPLETED"),
                vb.map(|v| v.id.as_str()),
                check,
            );
        }
    }
    for calc in &vw.calculations {
        b.add(
            N::VerificationCalculation,
            &calc.id,
            &calc.formula,
            &calc.calculation_version,
            state(
                vw.results.iter().any(|r| {
                    r.execution_state == "COMPLETED" && r.calculation_ids.contains(&calc.id)
                }),
            ),
            vb.map(|v| v.id.as_str()),
            calc,
        );
    }
    for issue in &vw.issues {
        b.add(
            N::VerificationIssue,
            &issue.id,
            &issue.description,
            &vw.fingerprint,
            state(
                vw.results
                    .iter()
                    .any(|r| r.id == issue.verification_id && r.execution_state == "COMPLETED"),
            ),
            vb.map(|v| v.id.as_str()),
            issue,
        );
    }
    for review in &vw.reviews {
        b.add(
            N::EngineeringDecision,
            &review.id,
            &review.input.rationale,
            review.revision,
            state(review.fingerprint == vw.fingerprint),
            vb.map(|v| v.id.as_str()),
            review,
        );
    }
    for finding in &cw.findings {
        b.add(
            N::CompletenessFinding,
            &finding.id,
            &finding.title,
            &cw.fingerprint,
            &finding.state,
            hb.map(|v| v.id.as_str()),
            finding,
        );
    }
    for plan in &cw.resolutions {
        b.add(
            N::CompletenessResolutionPlan,
            &plan.id,
            &plan.input.proposed_action,
            &plan.fingerprint,
            state(plan.fingerprint == cw.fingerprint),
            hb.map(|v| v.id.as_str()),
            plan,
        );
    }
    for review in &cw.reviews {
        b.add(
            N::EngineeringDecision,
            &review.id,
            &review.input.rationale,
            &review.fingerprint,
            state(review.fingerprint == cw.fingerprint),
            hb.map(|v| v.id.as_str()),
            review,
        );
    }
    for review in &vw.reviews {
        if let Some(id) = &review.input.verification_id
            && !b.nodes.contains_key(&t::node_id(N::VerificationResult, id))
            && let Some(result) = vw
                .runs
                .iter()
                .flat_map(|r| r.results.iter())
                .find(|r| r.id == *id)
        {
            b.add(
                N::VerificationResult,
                &result.id,
                &result.summary,
                &result.dependency_fingerprint,
                "STALE",
                None,
                result,
            );
        }
    }
    for plan in &cw.resolutions {
        if !b
            .nodes
            .contains_key(&t::node_id(N::CompletenessFinding, &plan.finding_id))
            && let Some(finding) = cw
                .runs
                .iter()
                .rev()
                .flat_map(|r| r.analysis.findings.iter())
                .find(|f| f.id == plan.finding_id)
        {
            b.add(
                N::CompletenessFinding,
                &finding.id,
                &finding.title,
                &plan.fingerprint,
                "STALE",
                None,
                finding,
            );
        }
    }
    // Build canonical relationships after collecting nodes, so source versions are exact.
    if let Some(a) = selection {
        for (id, revision) in &a.requirement_revisions {
            let stale = i
                .requirements
                .iter()
                .find(|r| r.id == *id)
                .is_none_or(|r| r.content_revision != *revision);
            b.edge(
                N::Requirement,
                id,
                R::AllocatedTo,
                N::SystemArchitecture,
                &a.architecture_id,
                &a.id,
                &[],
                "Approved M4 requirement revision in selected architecture",
                stale,
            );
        }
        b.edge(
            N::SystemArchitecture,
            &a.architecture_id,
            R::ApprovedByDecision,
            N::EngineeringDecision,
            &a.id,
            &a.id,
            &[],
            &a.rationale,
            false,
        );
        for id in &a.baseline.reference_ids {
            b.edge(
                N::SystemArchitecture,
                &a.architecture_id,
                R::DerivedFrom,
                N::ReferenceArchitecture,
                id,
                &a.id,
                &[],
                "Selected architecture reference; does not establish implementation compliance",
                false,
            );
        }
    }
    for a in &research.architectures {
        b.evidence(
            N::ReferenceArchitecture,
            &a.id,
            &a.evidence_ids,
            &a.id,
            false,
        );
        for id in &a.source_ids {
            b.edge(
                N::ReferenceArchitecture,
                &a.id,
                R::ReferencesSource,
                N::ManufacturerSource,
                id,
                &a.id,
                &[],
                "Existing research source reference",
                false,
            );
        }
    }
    for e in &evidence {
        b.edge(
            N::EngineeringEvidence,
            &e.id,
            R::ReferencesSource,
            N::ManufacturerSource,
            &e.source_id,
            &e.id,
            std::slice::from_ref(&e.id),
            "Exact evidence excerpt, locator and source hash",
            false,
        );
        for link in &e.requirement_links {
            let stale = i
                .requirements
                .iter()
                .find(|r| r.id == link.requirement_id)
                .is_none_or(|r| r.content_revision != link.content_revision);
            b.evidence(
                N::Requirement,
                &link.requirement_id,
                std::slice::from_ref(&e.id),
                &e.id,
                stale,
            );
        }
    }
    if let Some(f) = functional {
        for block in &f.blocks {
            for req in &block.input.requirement_ids {
                b.edge(
                    N::Requirement,
                    req,
                    R::AllocatedTo,
                    N::FunctionalBlock,
                    &block.id,
                    &block.id,
                    &block.input.evidence_ids,
                    &block.input.reason,
                    false,
                );
            }
            b.edge(
                N::FunctionalBlock,
                &block.id,
                R::DerivedFrom,
                N::SystemArchitecture,
                &f.architecture_id,
                &f.id,
                &[],
                "Frozen functional architecture context",
                false,
            );
            b.evidence(
                N::FunctionalBlock,
                &block.id,
                &block.input.evidence_ids,
                &block.id,
                false,
            );
        }
        for allocation in &f.allocations {
            b.edge(
                N::Requirement,
                &allocation.input.requirement_id,
                R::AllocatedTo,
                N::FunctionalBlock,
                &allocation.input.block_id,
                &allocation.id,
                &allocation.input.evidence_ids,
                &allocation.input.reason,
                false,
            );
        }
        for dep in &f.dependencies {
            b.edge(
                N::FunctionalBlock,
                &dep.input.source_block_id,
                R::DependsOn,
                N::FunctionalDependency,
                &dep.id,
                &dep.id,
                &dep.input.evidence_ids,
                &dep.input.reason,
                false,
            );
            b.edge(
                N::FunctionalDependency,
                &dep.id,
                R::DependsOn,
                N::FunctionalBlock,
                &dep.input.target_block_id,
                &dep.id,
                &dep.input.evidence_ids,
                &dep.input.reason,
                false,
            );
            b.evidence(
                N::FunctionalDependency,
                &dep.id,
                &dep.input.evidence_ids,
                &dep.id,
                false,
            );
        }
        for interface in &f.interfaces {
            b.edge(
                N::FunctionalBlock,
                &interface.input.source_block_id,
                R::InterfacesWith,
                N::InterBlockInterface,
                &interface.id,
                &interface.id,
                &interface.input.evidence_ids,
                "Existing interface source endpoint and signaling direction",
                false,
            );
            b.edge(
                N::InterBlockInterface,
                &interface.id,
                R::InterfacesWith,
                N::FunctionalBlock,
                &interface.input.target_block_id,
                &interface.id,
                &interface.input.evidence_ids,
                "Existing interface destination endpoint; inspect stored direction",
                false,
            );
            b.evidence(
                N::InterBlockInterface,
                &interface.id,
                &interface.input.evidence_ids,
                &interface.id,
                false,
            );
        }
    }
    if let Some(c) = component {
        for sel in c
            .selections
            .iter()
            .filter(|q| !q.deleted && q.input.status == selection::SelectionStatus::Selected)
        {
            b.edge(
                N::ComponentSelection,
                &sel.id,
                R::DependsOn,
                N::ComponentIdentity,
                &sel.input.component_id,
                &sel.id,
                &sel.input.evidence_ids,
                "Selected exact component identity; quantity counts physical instances once",
                false,
            );
            b.evidence(
                N::ComponentSelection,
                &sel.id,
                &sel.input.evidence_ids,
                &sel.id,
                false,
            );
        }
        for part in &c.components {
            for id in &part.source_ids {
                b.edge(
                    N::ComponentIdentity,
                    &part.id,
                    R::ReferencesSource,
                    N::ManufacturerSource,
                    id,
                    &part.id,
                    &[],
                    "Exact manufacturer identity source",
                    false,
                );
            }
            b.evidence(
                N::ComponentIdentity,
                &part.id,
                &part.identity_evidence_ids,
                &part.id,
                false,
            );
        }
        for allocation in c.allocations.iter().filter(|a| !a.deleted) {
            b.edge(
                N::FunctionalBlock,
                &allocation.input.block_id,
                R::ImplementedBy,
                N::ComponentSelection,
                &allocation.input.selection_id,
                &allocation.id,
                &allocation.input.evidence_ids,
                &allocation.input.rationale,
                false,
            );
            b.edge(
                N::ComponentAllocation,
                &allocation.id,
                R::Affects,
                N::FunctionalBlock,
                &allocation.input.block_id,
                &allocation.id,
                &allocation.input.evidence_ids,
                "Allocation source block",
                false,
            );
            b.edge(N::ComponentAllocation,&allocation.id,R::Affects,N::ComponentSelection,&allocation.input.selection_id,&allocation.id,&allocation.input.evidence_ids,"Allocation selected implementation; implementation status is preserved in the source record",false);
        }
        for dep in c.dependencies.iter().filter(|d| !d.deleted) {
            b.edge(
                N::ComponentSelection,
                &dep.input.selection_id,
                R::DependsOn,
                N::Other,
                &dep.id,
                &dep.id,
                &dep.input.evidence_ids,
                &dep.input.rationale,
                false,
            );
            if let Some(id) = &dep.input.related_selection_id {
                b.edge(
                    N::Other,
                    &dep.id,
                    R::ImplementedBy,
                    N::ComponentSelection,
                    id,
                    &dep.id,
                    &dep.input.evidence_ids,
                    &dep.input.rationale,
                    false,
                );
            }
            if let Some(id) = &dep.input.related_block_id {
                b.edge(
                    N::Other,
                    &dep.id,
                    R::DependsOn,
                    N::FunctionalBlock,
                    id,
                    &dep.id,
                    &dep.input.evidence_ids,
                    &dep.input.rationale,
                    false,
                );
            }
            b.evidence(N::Other, &dep.id, &dep.input.evidence_ids, &dep.id, false);
        }
        for d in &c.decisions {
            if matches!(
                d.input.decision_type,
                selection::DecisionType::SelectComponent
                    | selection::DecisionType::ChangeComponent
                    | selection::DecisionType::ApproveAlternative
                    | selection::DecisionType::AcceptRisk
            ) {
                b.edge(
                    N::ComponentSelection,
                    &d.input.selection_id,
                    R::ApprovedByDecision,
                    N::EngineeringDecision,
                    &d.id,
                    &d.id,
                    &d.input.evidence_ids,
                    &d.input.rationale,
                    d.deleted,
                );
            } else {
                b.edge(
                    N::EngineeringDecision,
                    &d.id,
                    R::Affects,
                    N::ComponentSelection,
                    &d.input.selection_id,
                    &d.id,
                    &d.input.evidence_ids,
                    &d.input.rationale,
                    d.deleted,
                );
            }
            b.evidence(
                N::EngineeringDecision,
                &d.id,
                &d.input.evidence_ids,
                &d.id,
                d.deleted,
            );
        }
        for param in &i.parameters {
            b.edge(N::ComponentIdentity,&param.component_id,R::DependsOn,N::Other,&param.id,&param.id,std::slice::from_ref(&param.evidence.id),"Technical parameter belongs to exact identity; claim conditions remain in its source record",false);
            b.evidence(
                N::Other,
                &param.id,
                std::slice::from_ref(&param.evidence.id),
                &param.id,
                false,
            );
            for sel in c.selections.iter().filter(|sel| {
                sel.input.component_id == param.component_id
                    && sel.input.status == selection::SelectionStatus::Selected
                    && !sel.deleted
            }) {
                b.evidence(
                    N::ComponentSelection,
                    &sel.id,
                    std::slice::from_ref(&param.evidence.id),
                    &param.id,
                    false,
                );
            }
        }
    }
    if let Some(pb) = power {
        for record in &pb.records {
            let val = json!(&record.entity);
            let input = &val["input"];
            let kind = kind_power(record.entity.kind());
            if let Some(ids) = input.get("evidence_ids").and_then(Value::as_array) {
                let eids = ids
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect::<Vec<_>>();
                b.evidence(kind, &record.id, &eids, &record.id, false);
            }
            match &record.entity {
                pcb_domain::power::Entity::Stage(stage) => {
                    b.edge(
                        N::PowerRail,
                        &stage.output_rail_id,
                        R::PoweredBy,
                        N::PowerConversionStage,
                        &record.id,
                        &record.id,
                        &stage.evidence_ids,
                        "Existing conversion output path",
                        false,
                    );
                    let k = pb
                        .records
                        .iter()
                        .find(|r| r.id == stage.input_node_id)
                        .map(|r| kind_power(r.entity.kind()))
                        .unwrap_or(N::PowerSource);
                    b.edge(
                        N::PowerConversionStage,
                        &record.id,
                        R::PoweredBy,
                        k,
                        &stage.input_node_id,
                        &record.id,
                        &stage.evidence_ids,
                        "Existing conversion input path",
                        false,
                    );
                }
                pcb_domain::power::Entity::Load(load) => {
                    b.edge(
                        N::PowerLoad,
                        &record.id,
                        R::PoweredBy,
                        N::PowerRail,
                        &load.rail_id,
                        &record.id,
                        &load.evidence_ids,
                        "Approved supply rail assignment",
                        false,
                    );
                    b.edge(
                        N::FunctionalBlock,
                        &load.functional_block_id,
                        R::PoweredBy,
                        N::PowerLoad,
                        &record.id,
                        &record.id,
                        &load.evidence_ids,
                        "M6 functional load mapping",
                        false,
                    );
                    if let Some(c) = component {
                        for a in c
                            .allocations
                            .iter()
                            .filter(|a| !a.deleted && a.input.block_id == load.functional_block_id)
                        {
                            b.edge(N::ComponentSelection,&a.input.selection_id,R::PoweredBy,N::PowerLoad,&record.id,&record.id,&load.evidence_ids,"M8 allocation to existing M6 functional load; no recalculated current claim",false);
                        }
                    }
                }
                pcb_domain::power::Entity::Profile(profile) => {
                    b.edge(
                        N::PowerLoad,
                        &profile.load_id,
                        R::DependsOn,
                        N::Other,
                        &record.id,
                        &record.id,
                        &profile.evidence_ids,
                        "Existing M6 load profile and operating-mode data",
                        false,
                    );
                }
                _ => {}
            }
            b.edge(
                N::Other,
                &pb.architecture_id,
                R::Affects,
                kind,
                &record.id,
                &pb.id,
                &[],
                "Existing approved power-architecture record membership",
                false,
            );
            b.edge(
                kind,
                &record.id,
                R::EvaluatedBy,
                N::Other,
                &format!("CALC:{}", pb.id),
                &pb.id,
                &[],
                "Existing M6 budget calculation, not recalculated in traceability",
                false,
            );
        }
    }
    for plan in &vw.plans {
        b.edge(
            N::Requirement,
            &plan.input.requirement_id,
            R::VerifiedBy,
            N::VerificationPlan,
            &plan.id,
            &plan.id,
            &[],
            "Verification planning association; plan review and outcome are independent",
            false,
        );
    }
    for result in &vw.results {
        b.evidence(
            N::VerificationResult,
            &result.id,
            &result.evidence_ids,
            &result.id,
            false,
        );
        for check in &result.checks {
            if matches!(
                check.spec.check_type,
                pcb_domain::verification::CheckType::PowerBudget
                    | pcb_domain::verification::CheckType::BatteryRuntime
            ) && let Some(pb) = power
            {
                b.edge(N::Other,&format!("CALC:{}",pb.id),R::EvaluatedBy,N::VerificationCheck,&check.id,&check.id,&check.evidence_ids,"M9 power/runtime check consumes the approved M6 calculation in this baseline context",false);
            }
            b.edge(
                N::VerificationPlan,
                &check.plan_id,
                R::ResultedIn,
                N::VerificationCheck,
                &check.id,
                &check.id,
                &check.evidence_ids,
                "Existing executed M9 check",
                false,
            );
            for req in &check.spec.requirement_ids {
                b.edge(
                    N::Requirement,
                    req,
                    R::VerifiedBy,
                    N::VerificationCheck,
                    &check.id,
                    &check.id,
                    &check.evidence_ids,
                    "Existing M9 checked requirement; FAIL and UNKNOWN remain unchanged",
                    false,
                );
            }
            b.edge(
                N::VerificationCheck,
                &check.id,
                R::ResultedIn,
                N::VerificationResult,
                &result.id,
                &check.id,
                &check.evidence_ids,
                "Authoritative M9 outcome",
                false,
            );
            b.evidence(
                N::VerificationCheck,
                &check.id,
                &check.evidence_ids,
                &check.id,
                false,
            );
            for id in check
                .spec
                .selection_ids
                .iter()
                .chain(check.spec.peer_selection_id.iter())
            {
                b.edge(
                    N::ComponentSelection,
                    id,
                    R::EvaluatedBy,
                    N::VerificationCheck,
                    &check.id,
                    &check.id,
                    &check.evidence_ids,
                    "Exact mapped M9 component check",
                    false,
                );
            }
            if let Some(id) = &check.spec.implementation_id {
                let kinds = b
                    .nodes
                    .values()
                    .filter(|n| n.artifact_id == *id)
                    .map(|n| n.artifact_type)
                    .collect::<Vec<_>>();
                if kinds.len() == 1 {
                    b.edge(
                        kinds[0],
                        id,
                        R::EvaluatedBy,
                        N::VerificationCheck,
                        &check.id,
                        &check.id,
                        &check.evidence_ids,
                        "Existing scoped M9 implementation mapping",
                        false,
                    );
                }
            }
            for id in &check.calculation_ids {
                b.edge(
                    N::VerificationCheck,
                    &check.id,
                    R::EvaluatedBy,
                    N::VerificationCalculation,
                    id,
                    &check.id,
                    &check.evidence_ids,
                    "Reproducible M9 calculation reference",
                    false,
                );
            }
        }
    }
    for issue in &vw.issues {
        b.edge(
            N::VerificationResult,
            &issue.verification_id,
            R::ResultedIn,
            N::VerificationIssue,
            &issue.id,
            &issue.id,
            &issue.evidence_ids,
            &issue.description,
            false,
        );
    }
    for review in &vw.reviews {
        if let Some(id) = &review.input.verification_id {
            if matches!(
                review.input.action,
                pcb_domain::verification::ReviewAction::Reviewed
                    | pcb_domain::verification::ReviewAction::Exception
                    | pcb_domain::verification::ReviewAction::AcceptRisk
                    | pcb_domain::verification::ReviewAction::AcknowledgeWarning
            ) {
                b.edge(
                    N::VerificationResult,
                    id,
                    R::ApprovedByDecision,
                    N::EngineeringDecision,
                    &review.id,
                    &review.id,
                    &[],
                    &review.input.rationale,
                    review.fingerprint != vw.fingerprint,
                );
            } else {
                b.edge(
                    N::EngineeringDecision,
                    &review.id,
                    R::Affects,
                    N::VerificationResult,
                    id,
                    &review.id,
                    &[],
                    &review.input.rationale,
                    review.fingerprint != vw.fingerprint,
                );
            }
        }
    }
    for finding in &cw.findings {
        for id in &finding.requirement_ids {
            b.edge(
                N::Requirement,
                id,
                R::HasFinding,
                N::CompletenessFinding,
                &finding.id,
                &finding.id,
                &finding.evidence_ids,
                &finding.description,
                false,
            );
        }
        for (kind, ids) in [
            (N::FunctionalBlock, &finding.block_ids),
            (N::ComponentSelection, &finding.selection_ids),
            (N::InterBlockInterface, &finding.interface_ids),
            (N::PowerRail, &finding.power_rail_ids),
        ] {
            for id in ids {
                b.edge(
                    N::CompletenessFinding,
                    &finding.id,
                    R::Affects,
                    kind,
                    id,
                    &finding.id,
                    &finding.evidence_ids,
                    &finding.description,
                    false,
                );
            }
        }
        b.evidence(
            N::CompletenessFinding,
            &finding.id,
            &finding.evidence_ids,
            &finding.id,
            false,
        );
    }
    for plan in &cw.resolutions {
        b.edge(
            N::CompletenessFinding,
            &plan.finding_id,
            R::ResolvedBy,
            N::CompletenessResolutionPlan,
            &plan.id,
            &plan.id,
            &[],
            "Resolution proposal reference; does not assert that the finding is resolved",
            plan.fingerprint != cw.fingerprint,
        );
    }
    for review in &cw.reviews {
        if !review.input.comment_only
            && matches!(
                review.input.decision,
                pcb_domain::completeness::ReviewStatus::ConfirmedByEngineer
                    | pcb_domain::completeness::ReviewStatus::RejectedByEngineer
            )
        {
            b.edge(
                N::CompletenessFinding,
                &review.finding_id,
                R::ApprovedByDecision,
                N::EngineeringDecision,
                &review.id,
                &review.id,
                &review.input.evidence_ids,
                &review.input.rationale,
                review.fingerprint != cw.fingerprint,
            );
        } else {
            b.edge(
                N::EngineeringDecision,
                &review.id,
                R::Affects,
                N::CompletenessFinding,
                &review.finding_id,
                &review.id,
                &review.input.evidence_ids,
                &review.input.rationale,
                review.fingerprint != cw.fingerprint,
            );
        }
    }
    for manual in &i.manual {
        b.add(
            N::Other,
            &manual.id,
            &manual.input.description,
            manual.revision,
            if manual.review_status == pcb_domain::verification::ReviewStatus::Reviewed {
                "CURRENT"
            } else {
                "REVIEW_REQUIRED"
            },
            vb.map(|v| v.id.as_str()),
            &json!({"traceability_implementation":true,"record":manual}),
        );
        b.evidence(
            N::Other,
            &manual.id,
            std::slice::from_ref(&manual.evidence.id),
            &manual.id,
            false,
        );
    }
    for link in &i.links {
        let target = match link.input.implementation_type {
            pcb_domain::verification::ImplementationType::ComponentSelection => {
                Some(N::ComponentSelection)
            }
            pcb_domain::verification::ImplementationType::FunctionalBlock => {
                Some(N::FunctionalBlock)
            }
            pcb_domain::verification::ImplementationType::Interface => Some(N::InterBlockInterface),
            pcb_domain::verification::ImplementationType::PowerRail => Some(N::PowerRail),
            pcb_domain::verification::ImplementationType::TestRecord => Some(N::Other),
            _ => None,
        };
        if let Some(kind) = target {
            if kind == N::FunctionalBlock {
                b.edge(
                    N::Requirement,
                    &link.input.requirement_id,
                    R::AllocatedTo,
                    kind,
                    &link.input.implementation_id,
                    &link.id,
                    &link.input.evidence_ids,
                    &link.input.rationale,
                    false,
                );
            } else if kind == N::Other {
                b.edge(
                    N::Requirement,
                    &link.input.requirement_id,
                    R::ImplementedBy,
                    N::Other,
                    &link.input.implementation_id,
                    &link.id,
                    &link.input.evidence_ids,
                    &link.input.rationale,
                    false,
                );
            } else if kind == N::ComponentSelection {
                let k = format!("IMPLEMENTATION:{}", link.id);
                b.add(
                    N::Other,
                    &k,
                    &link.input.relationship,
                    link.revision,
                    "CURRENT",
                    vb.map(|v| v.id.as_str()),
                    &json!({"traceability_implementation":true,"link":link}),
                );
                b.edge(
                    N::Requirement,
                    &link.input.requirement_id,
                    R::ImplementedBy,
                    N::Other,
                    &k,
                    &link.id,
                    &link.input.evidence_ids,
                    &link.input.rationale,
                    false,
                );
                b.edge(
                    N::Other,
                    &k,
                    R::ImplementedBy,
                    kind,
                    &link.input.implementation_id,
                    &link.id,
                    &link.input.evidence_ids,
                    &link.input.rationale,
                    false,
                );
            }
        }
    }
    if b.scope_error {
        return Err(bad(
            "Artifact snapshot project does not match the requested project",
        ));
    }
    if b.nodes.len() > 20000 || b.edges.len() > 60000 {
        return Err(bad("Traceability projection exceeds bounded graph size"));
    }
    let baseline_context = json!({"requirements":i.refs,"architecture":selection.map(|a|json!({"id":a.id,"revision":a.architecture_revision,"status":a.status})),"component":component.map(|c|json!({"id":c.id,"version":c.version,"approval_status":c.approval_status})),"verification":vb.map(|v|json!({"id":v.id,"version":v.version,"approval_status":v.approval_status})),"completeness":hb.map(|v|json!({"id":v.id,"version":v.version,"approval_status":v.approval_status,"metrics":cw.metrics})),"consistent":ready});
    Ok(Graph {
        project_id: p.to_string(),
        baseline_context,
        nodes: b.nodes.into_values().collect(),
        edges: b.edges.into_values().collect(),
        graph_version: VERSION.into(),
        fingerprint: fp.into(),
        status: status.into(),
        generated_at: now(),
        reused_node_ids: vec![],
    })
}

#[cfg(test)]
mod selection_status_tests {
    use super::*;
    #[test]
    fn identity_states_preserve_authoritative_selection_and_history_distinctions() {
        assert_eq!(
            identity_selection_status(true, false, false),
            "CURRENTLY_SELECTED"
        );
        assert_eq!(
            identity_selection_status(false, true, false),
            "PREVIOUSLY_SELECTED"
        );
        assert_eq!(identity_selection_status(false, false, true), "REJECTED");
        assert_eq!(
            identity_selection_status(false, false, false),
            "NEVER_SELECTED"
        );
        assert_eq!(
            identity_selection_status(true, true, true),
            "CURRENTLY_SELECTED"
        );
    }
}
