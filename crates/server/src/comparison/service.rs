use super::*;
use crate::store::ProjectStore;
use pcb_domain::requirements::{EngineeringRequirement, ReviewStatus};
use pcb_domain::research::ResearchWorkspace;
pub struct Context {
    pub requirements: Vec<EngineeringRequirement>,
    pub research: ResearchWorkspace,
    pub workspace: ComparisonWorkspace,
}
pub struct ArchitectureService;
impl ArchitectureService {
    pub async fn context(store: &ProjectStore, p: Uuid) -> Result<Context, ApiError> {
        for _ in 0..3 {
            let before = store.comparison_stamp(p).await?;
            let requirements = store.requirement_workspace(p).await?.requirements;
            let research = store.research_workspace(p).await?;
            let workspace = store.comparison_workspace(p).await?;
            if before == workspace.fingerprint {
                return Ok(Context {
                    requirements,
                    research,
                    workspace,
                });
            }
        }
        Err(ApiError(
            StatusCode::CONFLICT,
            "PROJECT_BUSY",
            "Project changed while reading; reload before assessing".into(),
        ))
    }
    pub fn validate(input: &ArchitectureInput, c: &Context) -> Result<(), ApiError> {
        input.validate().map_err(bad)?;
        if input
            .reference_ids
            .iter()
            .any(|id| !reference_valid(id, &c.research))
        {
            return Err(ApiError::bad_request(
                "Use current engineer-approved manufacturer references from this project",
            ));
        }
        let mut refs = std::collections::HashSet::new();
        if input.reference_ids.iter().any(|id| !refs.insert(id)) {
            return Err(ApiError::bad_request("Duplicate reference architecture"));
        }
        for cap in &input.capabilities {
            if cap.requirement_ids.iter().any(|id| {
                !c.requirements
                    .iter()
                    .any(|r| r.id == *id && r.review_status == ReviewStatus::Approved)
            }) {
                return Err(ApiError::bad_request(
                    "Capabilities must reference approved project requirements",
                ));
            }
            for id in &cap.evidence_ids {
                let e = valid_evidence(id, &c.requirements, &c.research).ok_or_else(|| {
                    ApiError::bad_request(
                        "Evidence must be current, approved and authoritative in this project",
                    )
                })?;
                if !e
                    .requirement_links
                    .iter()
                    .any(|l| cap.requirement_ids.contains(&l.requirement_id))
                {
                    return Err(ApiError::bad_request(
                        "Capability evidence must link to a mapped requirement",
                    ));
                }
            }
        }
        Ok(())
    }
    pub async fn create(
        store: &ProjectStore,
        p: Uuid,
        input: ArchitectureInput,
        origin: SystemOrigin,
    ) -> Result<String, ApiError> {
        let c = Self::context(store, p).await?;
        Self::validate(&input, &c)?;
        store
            .save_system(p, &input, origin, None, &c.workspace.fingerprint)
            .await
    }
    pub fn from_references(
        ids: &[String],
        name: String,
        c: &Context,
    ) -> Result<ArchitectureInput, ApiError> {
        if ids.is_empty() || ids.len() > 8 || ids.iter().any(|id| !reference_valid(id, &c.research))
        {
            return Err(ApiError::bad_request(
                "Select 1–8 approved reference architectures",
            ));
        }
        let refs = c
            .research
            .architectures
            .iter()
            .filter(|a| ids.contains(&a.id))
            .collect::<Vec<_>>();
        let mut capabilities = vec![];
        for r in c
            .requirements
            .iter()
            .filter(|r| r.review_status == ReviewStatus::Approved)
        {
            let evidence_ids = refs
                .iter()
                .flat_map(|a| &a.evidence_ids)
                .filter(|id| {
                    valid_evidence(id, &c.requirements, &c.research).is_some_and(|e| {
                        e.requirement_links.iter().any(|l| l.requirement_id == r.id)
                    })
                })
                .cloned()
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            if evidence_ids.is_empty() {
                continue;
            }
            let kind = match store::token(r.content.category).as_str() {
                "CELLULAR" => CapabilityKind::Cellular,
                "GNSS" => CapabilityKind::Gnss,
                "BLE" => CapabilityKind::Ble,
                "POWER" => CapabilityKind::Power,
                "CHARGING" => CapabilityKind::Charging,
                "BATTERY" => CapabilityKind::Battery,
                "WIFI" => CapabilityKind::Wifi,
                "PROCESSING" => CapabilityKind::Processing,
                "RF" => CapabilityKind::Rf,
                _ => CapabilityKind::Other,
            };
            capabilities.push(CapabilityInput{kind,name:r.content.title.clone(),description:"Reference pattern mapped through approved requirement-linked evidence; integration is not verified".into(),requirement_ids:vec![r.id.clone()],evidence_ids,assumptions:vec![],limitations:vec![]});
        }
        Ok(ArchitectureInput {
            name,
            description: format!(
                "Proposed system derived from {}. Original manufacturer references are preserved separately.",
                ids.join(", ")
            ),
            architecture_type: if ids.len() > 1 {
                SystemType::CompositeReference
            } else {
                SystemType::ManufacturerReference
            },
            reference_ids: ids.to_vec(),
            capabilities,
            assumptions: vec![
                "Interface, power-domain and RF compatibility require investigation; NOT_VERIFIED"
                    .into(),
            ],
            limitations: vec![
                "Reference evidence does not establish complete system compliance".into(),
            ],
        })
    }
    pub fn assessments(c: &Context) -> Vec<ArchitectureEvaluation> {
        let criteria = default_criteria();
        c.workspace
            .architectures
            .iter()
            .map(|a| Self::assess(a, c, &criteria, &[]))
            .collect()
    }
    pub fn assess(
        a: &SystemArchitecture,
        c: &Context,
        criteria: &[Criterion],
        ratings: &[Rating],
    ) -> ArchitectureEvaluation {
        let mut clean = a.clone();
        if a.reference_ids
            .iter()
            .any(|id| !reference_valid(id, &c.research))
        {
            for cap in &mut clean.capabilities {
                cap.input.evidence_ids.clear();
            }
            clean
                .limitations
                .push("A contributing reference is no longer approved/current".into());
        }
        let mut ratings = ratings.to_vec();
        for rating in &mut ratings {
            if rating
                .input
                .evidence_ids
                .iter()
                .any(|id| valid_evidence(id, &c.requirements, &c.research).is_none())
            {
                rating.input.value = None;
            }
        }
        evaluate(
            &clean,
            &c.requirements,
            &c.research,
            criteria,
            &ratings,
            &c.workspace.risks,
        )
    }
}
pub fn bad(e: pcb_domain::DomainError) -> ApiError {
    ApiError::bad_request(e.to_string())
}
pub fn default_criteria() -> Vec<Criterion> {
    [("COVERAGE","Requirement coverage",CriterionCategory::RequirementCoverage,30.,EvaluationMethod::Deterministic),("POWER","Power efficiency",CriterionCategory::Power,20.,EvaluationMethod::EngineerRated),("RISK","Engineering risk",CriterionCategory::EngineeringRisk,20.,EvaluationMethod::EngineerRated),("COST","Cost",CriterionCategory::Cost,15.,EvaluationMethod::EngineerRated),("COMPLEXITY","Implementation simplicity",CriterionCategory::Processing,10.,EvaluationMethod::EngineerRated),("SUPPLY","Supply support",CriterionCategory::SupplyChain,5.,EvaluationMethod::EngineerRated)].into_iter().map(|(id,name,category,weight,method)|Criterion{id:id.into(),name:name.into(),category,description:"Independent assessment required; engineer rating 0–5 expresses preference, not measured technical values".into(),weight,direction:Direction::HigherIsBetter,evaluation_method:method,enabled:true,normalization:if method==EvaluationMethod::Deterministic{Normalization::MinMax}else{Normalization::EngineerRated},minimum:Some(0.),maximum:Some(100.),target:None,unit:None}).collect()
}
pub struct ComparisonService;
impl ComparisonService {
    pub async fn create(
        store: &ProjectStore,
        p: Uuid,
        name: &str,
        ids: &[String],
    ) -> Result<String, ApiError> {
        check_text(name, 160).map_err(bad)?;
        let c = ArchitectureService::context(store, p).await?;
        let unique = ids.iter().collect::<std::collections::HashSet<_>>();
        if !(2..=4).contains(&ids.len())
            || unique.len() != ids.len()
            || ids.iter().any(|id| {
                !c.workspace.architectures.iter().any(|a| {
                    a.id == *id
                        && !matches!(a.status, SystemStatus::Rejected | SystemStatus::Superseded)
                })
            })
        {
            return Err(ApiError::bad_request(
                "Choose 2–4 distinct active project architectures",
            ));
        }
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &c.workspace.fingerprint).await?;
        let id = store::next(&mut tx, p, "CMP").await?;
        sqlx::query("INSERT INTO comparison_sessions(project_id,id,name) VALUES (?,?,?)")
            .bind(p.to_string())
            .bind(&id)
            .bind(name)
            .execute(&mut *tx)
            .await?;
        for a in ids {
            sqlx::query("INSERT INTO comparison_members VALUES (?,?,?)")
                .bind(p.to_string())
                .bind(&id)
                .bind(a)
                .execute(&mut *tx)
                .await?;
        }
        insert_criteria(&mut tx, p, &id, &default_criteria()).await?;
        tx.commit().await?;
        Ok(id)
    }
    pub async fn criteria(
        store: &ProjectStore,
        p: Uuid,
        id: &str,
        revision: i64,
        criteria: &[Criterion],
    ) -> Result<(), ApiError> {
        validate_criteria(criteria).map_err(bad)?;
        let c = ArchitectureService::context(store, p).await?;
        let cmp = c
            .workspace
            .comparisons
            .iter()
            .find(|c| c.id == id)
            .ok_or_else(store::missing)?;
        if cmp.revision != revision {
            return Err(ApiError::bad_request("Comparison revision changed"));
        }
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &c.workspace.fingerprint).await?;
        for table in [
            "rating_evidence",
            "comparison_ratings",
            "comparison_criteria",
        ] {
            sqlx::query(&format!(
                "DELETE FROM {table} WHERE project_id=? AND comparison_id=?"
            ))
            .bind(p.to_string())
            .bind(id)
            .execute(&mut *tx)
            .await?;
        }
        insert_criteria(&mut tx, p, id, criteria).await?;
        // Weight-only edits preserve independently entered ratings. Changed definitions invalidate only their current inputs.
        for rating in &cmp.ratings {
            let old = cmp
                .criteria
                .iter()
                .find(|c| c.id == rating.input.criterion_id);
            let new = criteria.iter().find(|c| c.id == rating.input.criterion_id);
            if let (Some(old), Some(new)) = (old, new) {
                let mut old = old.clone();
                old.weight = new.weight;
                old.enabled = new.enabled;
                if store::encode(&old) != store::encode(new) {
                    continue;
                }
                sqlx::query("INSERT INTO comparison_ratings VALUES (?,?,?,?,?,?,?,?)")
                    .bind(p.to_string())
                    .bind(id)
                    .bind(&rating.input.architecture_id)
                    .bind(&rating.input.criterion_id)
                    .bind(rating.input.value)
                    .bind(&rating.input.rationale)
                    .bind(&rating.actor)
                    .bind(&rating.timestamp)
                    .execute(&mut *tx)
                    .await?;
                for eid in &rating.input.evidence_ids {
                    sqlx::query("INSERT INTO rating_evidence VALUES (?,?,?,?,?)")
                        .bind(p.to_string())
                        .bind(id)
                        .bind(&rating.input.architecture_id)
                        .bind(&rating.input.criterion_id)
                        .bind(eid)
                        .execute(&mut *tx)
                        .await?;
                }
            }
        }

        sqlx::query("UPDATE comparison_sessions SET revision=revision+1,status='DRAFT' WHERE project_id=? AND id=?").bind(p.to_string()).bind(id).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn rating(
        store: &ProjectStore,
        p: Uuid,
        id: &str,
        input: &RatingInput,
    ) -> Result<(), ApiError> {
        check_text(&input.rationale, 2000).map_err(bad)?;
        if input.evidence_ids.len() > 32 || input.value.is_some_and(|v| !v.is_finite()) {
            return Err(ApiError::bad_request("Invalid rating"));
        }
        let c = ArchitectureService::context(store, p).await?;
        let cmp = c
            .workspace
            .comparisons
            .iter()
            .find(|c| c.id == id)
            .ok_or_else(store::missing)?;
        let criterion = cmp
            .criteria
            .iter()
            .find(|k| k.id == input.criterion_id)
            .ok_or_else(store::missing)?;
        if !cmp.architecture_ids.contains(&input.architecture_id)
            || matches!(
                criterion.evaluation_method,
                EvaluationMethod::Deterministic | EvaluationMethod::AiAssisted
            )
        {
            return Err(ApiError::bad_request(
                "This criterion cannot receive an engineer measurement/rating",
            ));
        }
        if input
            .value
            .is_some_and(|v| normalize(criterion, v).is_none())
        {
            return Err(ApiError::bad_request(
                "Rating is outside normalization bounds",
            ));
        }
        for eid in &input.evidence_ids {
            let e = valid_evidence(eid, &c.requirements, &c.research)
                .ok_or_else(|| ApiError::bad_request("Rating evidence is not approved/current"))?;
            let a = c
                .workspace
                .architectures
                .iter()
                .find(|a| a.id == input.architecture_id)
                .unwrap();
            if !a
                .capabilities
                .iter()
                .any(|cap| cap.input.evidence_ids.contains(eid))
            {
                return Err(ApiError::bad_request(
                    "Measurement evidence must belong to this architecture",
                ));
            }
            if criterion.evaluation_method == EvaluationMethod::EvidenceBased
                && input.value.is_some()
                && (e.extracted_value
                    != input
                        .value
                        .map(pcb_domain::requirements::EngineeringValue::Number)
                    || e.unit != criterion.unit)
            {
                return Err(ApiError::bad_request(
                    "Measured value and unit must exactly match stored evidence; no implicit conversions",
                ));
            }
        }
        if criterion.evaluation_method == EvaluationMethod::EvidenceBased
            && input.value.is_some()
            && input.evidence_ids.is_empty()
        {
            return Err(ApiError::bad_request(
                "Evidence-based measurement requires supporting evidence",
            ));
        }
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &c.workspace.fingerprint).await?;
        sqlx::query("DELETE FROM rating_evidence WHERE project_id=? AND comparison_id=? AND architecture_id=? AND criterion_id=?").bind(p.to_string()).bind(id).bind(&input.architecture_id).bind(&input.criterion_id).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO comparison_ratings(project_id,comparison_id,architecture_id,criterion_id,value,rationale,actor) VALUES (?,?,?,?,?,?,'LOCAL_ENGINEER') ON CONFLICT(project_id,comparison_id,architecture_id,criterion_id) DO UPDATE SET value=excluded.value,rationale=excluded.rationale,timestamp=strftime('%Y-%m-%dT%H:%M:%fZ','now')").bind(p.to_string()).bind(id).bind(&input.architecture_id).bind(&input.criterion_id).bind(input.value).bind(&input.rationale).execute(&mut *tx).await?;
        for eid in &input.evidence_ids {
            sqlx::query("INSERT OR IGNORE INTO rating_evidence VALUES (?,?,?,?,?)")
                .bind(p.to_string())
                .bind(id)
                .bind(&input.architecture_id)
                .bind(&input.criterion_id)
                .bind(eid)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(())
    }
    pub async fn evaluate(store: &ProjectStore, p: Uuid, id: &str) -> Result<String, ApiError> {
        let c = ArchitectureService::context(store, p).await?;
        let cmp = c
            .workspace
            .comparisons
            .iter()
            .find(|c| c.id == id)
            .ok_or_else(store::missing)?;
        validate_criteria(&cmp.criteria).map_err(bad)?;
        let mut results = vec![];
        for id in &cmp.architecture_ids {
            let a = c
                .workspace
                .architectures
                .iter()
                .find(|a| {
                    a.id == *id
                        && !matches!(a.status, SystemStatus::Rejected | SystemStatus::Superseded)
                })
                .ok_or_else(|| {
                    ApiError::bad_request("Comparison includes a rejected/superseded architecture")
                })?;
            results.push(ArchitectureService::assess(
                a,
                &c,
                &cmp.criteria,
                &cmp.ratings,
            ));
        }
        let architectures = c
            .workspace
            .architectures
            .iter()
            .filter(|a| cmp.architecture_ids.contains(&a.id))
            .cloned()
            .collect::<Vec<_>>();
        let evidence_ids = architectures
            .iter()
            .flat_map(|a| a.capabilities.iter().flat_map(|c| &c.input.evidence_ids))
            .chain(cmp.ratings.iter().flat_map(|r| &r.input.evidence_ids))
            .collect::<std::collections::HashSet<_>>();
        let evidence = c
            .research
            .evidence
            .iter()
            .filter(|e| evidence_ids.contains(&e.id))
            .cloned()
            .collect::<Vec<_>>();
        let source_ids = evidence
            .iter()
            .map(|e| &e.source_id)
            .collect::<std::collections::HashSet<_>>();
        let inputs = EvaluationInputs {
            requirements: c.requirements.clone(),
            architectures: architectures.clone(),
            criteria: cmp.criteria.clone(),
            ratings: cmp.ratings.clone(),
            sources: c
                .research
                .sources
                .iter()
                .filter(|s| source_ids.contains(&s.id))
                .cloned()
                .collect(),
            evidence,
            references: c
                .research
                .architectures
                .iter()
                .filter(|r| {
                    architectures
                        .iter()
                        .any(|a| a.reference_ids.contains(&r.id))
                })
                .cloned()
                .collect(),
            risks: c
                .workspace
                .risks
                .iter()
                .filter(|r| cmp.architecture_ids.contains(&r.architecture_id))
                .cloned()
                .collect(),
            severity_bands: c.workspace.severity_bands.clone(),
        };
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &c.workspace.fingerprint).await?;
        let run = store::next(&mut tx, p, "EVAL").await?;
        sqlx::query("INSERT INTO comparison_evaluations(project_id,comparison_id,id,fingerprint,inputs) VALUES (?,?,?,?,?)").bind(p.to_string()).bind(id).bind(&run).bind(&c.workspace.fingerprint).bind(store::encode(&inputs)).execute(&mut *tx).await?;
        for r in &results {
            sqlx::query("INSERT INTO comparison_results VALUES (?,?,?,?)")
                .bind(p.to_string())
                .bind(&run)
                .bind(&r.architecture_id)
                .bind(store::encode(r))
                .execute(&mut *tx)
                .await?;
            for cell in &r.coverage {
                sqlx::query("INSERT INTO architecture_coverage VALUES (?,?,?,?,?,?,?,?)")
                    .bind(p.to_string())
                    .bind(&run)
                    .bind(&r.architecture_id)
                    .bind(&cell.requirement_id)
                    .bind(store::token(cell.status))
                    .bind(&cell.explanation)
                    .bind(store::encode(&cell.missing_information))
                    .bind(&cell.assessment_method)
                    .execute(&mut *tx)
                    .await?;
            }
            for s in &r.scores {
                sqlx::query("INSERT INTO comparison_scores VALUES (?,?,?,?,?,?,?,?)")
                    .bind(p.to_string())
                    .bind(&run)
                    .bind(&r.architecture_id)
                    .bind(&s.criterion_id)
                    .bind(s.normalized)
                    .bind(s.raw_value)
                    .bind(s.contribution)
                    .bind(&s.method)
                    .execute(&mut *tx)
                    .await?;
            }
        }
        sqlx::query(
            "UPDATE comparison_sessions SET status='READY_FOR_REVIEW' WHERE project_id=? AND id=?",
        )
        .bind(p.to_string())
        .bind(id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(run)
    }
}
async fn insert_criteria(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    p: Uuid,
    id: &str,
    criteria: &[Criterion],
) -> Result<(), ApiError> {
    for c in criteria {
        sqlx::query("INSERT INTO comparison_criteria VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")
            .bind(p.to_string())
            .bind(id)
            .bind(&c.id)
            .bind(&c.name)
            .bind(store::token(c.category))
            .bind(&c.description)
            .bind(c.weight)
            .bind(store::token(c.direction))
            .bind(store::token(c.evaluation_method))
            .bind(c.enabled)
            .bind(store::token(c.normalization))
            .bind(c.minimum)
            .bind(c.maximum)
            .bind(c.target)
            .bind(&c.unit)
            .execute(&mut **tx)
            .await?;
    }
    Ok(())
}

pub struct ArchitectureRiskService;
impl ArchitectureRiskService {
    pub async fn save(
        store: &ProjectStore,
        p: Uuid,
        architecture: &str,
        input: &RiskInput,
        edit: Option<(&str, i64)>,
        origin: RiskOrigin,
    ) -> Result<String, ApiError> {
        input.validate().map_err(bad)?;
        let c = ArchitectureService::context(store, p).await?;
        let a = c
            .workspace
            .architectures
            .iter()
            .find(|a| a.id == architecture)
            .ok_or_else(store::missing)?;
        for id in &input.evidence_ids {
            if valid_evidence(id, &c.requirements, &c.research).is_none()
                || !a
                    .capabilities
                    .iter()
                    .any(|cap| cap.input.evidence_ids.contains(id))
            {
                return Err(ApiError::bad_request(
                    "Risk evidence must be current and linked to this architecture",
                ));
            }
        }
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &c.workspace.fingerprint).await?;
        let id = if let Some((id, revision)) = edit {
            let n=sqlx::query("UPDATE architecture_risks SET category=?,description=?,likelihood=?,impact=?,mitigation=?,status='PENDING_REVIEW',revision=revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND architecture_id=? AND id=? AND revision=?").bind(store::token(input.category)).bind(&input.description).bind(input.likelihood).bind(input.impact).bind(&input.mitigation).bind(p.to_string()).bind(architecture).bind(id).bind(revision).execute(&mut *tx).await?.rows_affected();
            if n != 1 {
                return Err(ApiError::bad_request("Risk revision changed"));
            }
            sqlx::query("DELETE FROM risk_evidence WHERE project_id=? AND risk_id=?")
                .bind(p.to_string())
                .bind(id)
                .execute(&mut *tx)
                .await?;
            id.to_owned()
        } else {
            let id = store::next(&mut tx, p, "RISK").await?;
            sqlx::query("INSERT INTO architecture_risks(project_id,architecture_id,id,category,description,likelihood,impact,mitigation,origin) VALUES (?,?,?,?,?,?,?,?,?)").bind(p.to_string()).bind(architecture).bind(&id).bind(store::token(input.category)).bind(&input.description).bind(input.likelihood).bind(input.impact).bind(&input.mitigation).bind(store::token(origin)).execute(&mut *tx).await?;
            id
        };
        for e in &input.evidence_ids {
            sqlx::query("INSERT OR IGNORE INTO risk_evidence VALUES (?,?,?)")
                .bind(p.to_string())
                .bind(&id)
                .bind(e)
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(id)
    }
    pub async fn review(
        store: &ProjectStore,
        p: Uuid,
        architecture: &str,
        id: &str,
        revision: i64,
        status: RiskStatus,
    ) -> Result<(), ApiError> {
        let n=sqlx::query("UPDATE architecture_risks SET status=?,revision=revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND architecture_id=? AND id=? AND revision=?").bind(store::token(status)).bind(p.to_string()).bind(architecture).bind(id).bind(revision).execute(&store.pool).await?.rows_affected();
        if n != 1 {
            return Err(store::missing());
        }
        Ok(())
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionInput {
    pub comparison_id: String,
    pub evaluation_id: String,
    pub expected_fingerprint: String,
    pub rationale: String,
    pub acknowledged: bool,
    pub known_risks: Vec<String>,
    pub unverified_requirements: Vec<String>,
}
pub struct ArchitectureSelectionService;
impl ArchitectureSelectionService {
    pub async fn select(
        store: &ProjectStore,
        p: Uuid,
        id: &str,
        input: &SelectionInput,
    ) -> Result<String, ApiError> {
        check_text(&input.rationale, 4000).map_err(bad)?;
        if input.known_risks.len() > 100 || input.unverified_requirements.len() > 100 {
            return Err(ApiError::bad_request("Selection annotations exceed bounds"));
        }
        for s in input
            .known_risks
            .iter()
            .chain(&input.unverified_requirements)
        {
            check_text(s, 2000).map_err(bad)?;
        }
        let c = ArchitectureService::context(store, p).await?;
        if c.workspace.fingerprint != input.expected_fingerprint {
            return Err(ApiError::bad_request(
                "Selection inputs are stale; reevaluate first",
            ));
        }
        let cmp = c
            .workspace
            .comparisons
            .iter()
            .find(|s| s.id == input.comparison_id)
            .ok_or_else(store::missing)?;
        let run = cmp
            .evaluations
            .last()
            .filter(|e| e.id == input.evaluation_id && e.status == "CURRENT")
            .ok_or_else(|| ApiError::bad_request("Select from the latest current evaluation"))?;
        let result = run
            .results
            .iter()
            .find(|r| r.architecture_id == id)
            .ok_or_else(store::missing)?;
        let a = c
            .workspace
            .architectures
            .iter()
            .find(|a| {
                a.id == id && !matches!(a.status, SystemStatus::Rejected | SystemStatus::Superseded)
            })
            .ok_or_else(store::missing)?;
        let open_risks = c
            .workspace
            .risks
            .iter()
            .filter(|r| {
                r.architecture_id == id
                    && !matches!(r.status, RiskStatus::Dismissed | RiskStatus::Mitigated)
            })
            .collect::<Vec<_>>();
        let uncertain = result.eligibility != Eligibility::Eligible
            || !result.unresolved.is_empty()
            || result.score_completeness < 100.
            || !open_risks.is_empty();
        if uncertain && !input.acknowledged {
            return Err(ApiError::bad_request(
                "Explicit acknowledgment is required for mandatory failures, conflicts, incomplete scoring, unknowns or open risks",
            ));
        }
        for gap in result
            .coverage
            .iter()
            .filter(|c| c.mandatory && c.missing_capability)
        {
            if !input.unverified_requirements.contains(&gap.requirement_id) {
                return Err(ApiError::bad_request(format!(
                    "Explicitly acknowledge missing mandatory capability {} before selecting",
                    gap.requirement_id
                )));
            }
        }
        let mut known_risks = input.known_risks.clone();
        known_risks.extend(open_risks.iter().map(|r| {
            format!(
                "{}: {} ({:?}, {:?})",
                r.id, r.input.description, r.origin, r.status
            )
        }));
        let mut unverified = input.unverified_requirements.clone();
        unverified.extend(result.coverage.iter().map(|c| {
            format!(
                "{}: {:?}; system technical verification NOT_PERFORMED",
                c.requirement_id, c.status
            )
        }));
        unverified.extend(result.unresolved.clone());
        // Reconfirmation of an unchanged architecture carries the editable graph
        // forward. Frozen baselines remain immutable and require renewed review.
        let previous = c.workspace.selections.last();
        let carry = if previous
            .is_some_and(|s| s.architecture_id == id && s.architecture_revision == a.revision)
        {
            Some(crate::functional::service::FunctionalBlockService::workspace(store, p).await?)
        } else {
            None
        };
        let mut tx = store.pool.begin().await?;
        store::guard(&mut tx, p, &input.expected_fingerprint).await?;
        if let Some(w) = &carry {
            crate::functional::store::guard(&mut tx, p, &w.fingerprint).await?;
        }
        let latest: Option<String> = sqlx::query_scalar("SELECT id FROM comparison_evaluations WHERE project_id=? AND comparison_id=? ORDER BY rowid DESC LIMIT 1")
            .bind(p.to_string()).bind(&cmp.id).fetch_optional(&mut *tx).await?;
        if latest.as_deref() != Some(run.id.as_str()) {
            return Err(ApiError::bad_request(
                "Evaluation changed; refresh before selecting",
            ));
        }
        let sid = store::next(&mut tx, p, "SEL").await?;
        sqlx::query("UPDATE architecture_selections SET status='SUPERSEDED' WHERE project_id=? AND status='CURRENT'").bind(p.to_string()).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO architecture_selections(project_id,id,architecture_id,architecture_revision,comparison_id,evaluation_id,fingerprint,rationale,actor,acknowledged,known_risks,unverified_requirements,baseline) VALUES (?,?,?,?,?,?,?,?,'LOCAL_ENGINEER',?,?,?,?)").bind(p.to_string()).bind(&sid).bind(id).bind(a.revision).bind(&cmp.id).bind(&run.id).bind(&input.expected_fingerprint).bind(&input.rationale).bind(input.acknowledged).bind(store::encode(&known_risks)).bind(store::encode(&unverified)).bind(store::encode(a)).execute(&mut *tx).await?;
        if let (Some(w), Some(old)) = (&carry, previous) {
            use crate::functional::store as fs;
            for b in &w.blocks {
                fs::archive(&mut tx, p, &b.id, b.revision, "BLOCK", b).await?;
            }
            for b in &w.allocations {
                fs::archive(&mut tx, p, &b.id, b.revision, "ALLOC", b).await?;
            }
            for b in &w.dependencies {
                fs::archive(&mut tx, p, &b.id, b.revision, "DEP", b).await?;
            }
            for b in &w.interfaces {
                fs::archive(&mut tx, p, &b.id, b.revision, "IF", b).await?;
            }
            for table in [
                "functional_blocks",
                "functional_allocations",
                "functional_dependencies",
                "functional_interfaces",
            ] {
                sqlx::query(&format!("UPDATE {table} SET selection_id=?, revision=revision+1, status=CASE WHEN status='APPROVED' THEN 'PENDING_REVIEW' ELSE status END WHERE project_id=? AND selection_id=?"))
                    .bind(&sid).bind(p.to_string()).bind(&old.id).execute(&mut *tx).await?;
            }
            for issue in &w.issues {
                let fp = fs::issue_fingerprint(issue, w);
                sqlx::query("INSERT INTO functional_issue_review_history(project_id,issue_id,selection_id,snapshot) SELECT project_id,id,selection_id,json_object('status',status,'rationale',rationale,'issue_fingerprint',issue_fingerprint,'revision',revision) FROM functional_issue_reviews WHERE project_id=? AND id=? AND selection_id=? AND issue_fingerprint=?")
                    .bind(p.to_string()).bind(&issue.id).bind(&old.id).bind(&fp).execute(&mut *tx).await?;
                sqlx::query("UPDATE functional_issue_reviews SET selection_id=?,revision=revision+1 WHERE project_id=? AND id=? AND selection_id=? AND issue_fingerprint=?")
                    .bind(&sid).bind(p.to_string()).bind(&issue.id).bind(&old.id).bind(fp).execute(&mut *tx).await?;
            }
            sqlx::query("UPDATE functional_decompositions SET selection_id=? WHERE project_id=? AND selection_id=?")
                .bind(&sid).bind(p.to_string()).bind(&old.id).execute(&mut *tx).await?;
        }
        for r in c
            .requirements
            .iter()
            .filter(|r| r.review_status == ReviewStatus::Approved)
        {
            sqlx::query("INSERT INTO selection_requirements VALUES (?,?,?,?)")
                .bind(p.to_string())
                .bind(&sid)
                .bind(&r.id)
                .bind(r.content_revision)
                .execute(&mut *tx)
                .await?;
        }
        let ids = a
            .capabilities
            .iter()
            .flat_map(|cap| &cap.input.evidence_ids)
            .collect::<std::collections::BTreeSet<_>>();
        for id in ids {
            let e = c
                .research
                .evidence
                .iter()
                .find(|e| e.id == *id)
                .ok_or_else(store::missing)?;
            sqlx::query("INSERT INTO selection_evidence VALUES (?,?,?,?)")
                .bind(p.to_string())
                .bind(&sid)
                .bind(id)
                .bind(e.revision)
                .execute(&mut *tx)
                .await?;
        }
        sqlx::query(
            "UPDATE comparison_sessions SET status='COMPLETED' WHERE project_id=? AND id=?",
        )
        .bind(p.to_string())
        .bind(&cmp.id)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(sid)
    }
}

impl ArchitectureService {
    pub async fn edit(
        store: &ProjectStore,
        p: Uuid,
        id: &str,
        input: &ArchitectureInput,
        revision: i64,
        status: SystemStatus,
    ) -> Result<(), ApiError> {
        if !matches!(
            status,
            SystemStatus::Draft
                | SystemStatus::ReadyForComparison
                | SystemStatus::UnderReview
                | SystemStatus::Rejected
                | SystemStatus::Superseded
        ) {
            return Err(ApiError::bad_request(
                "Selection status requires the explicit human selection endpoint",
            ));
        }
        let c = Self::context(store, p).await?;
        Self::validate(input, &c)?;
        let a = c
            .workspace
            .architectures
            .iter()
            .find(|a| a.id == id)
            .ok_or_else(store::missing)?;
        store
            .save_system(
                p,
                input,
                a.origin,
                Some((id, revision, status)),
                &c.workspace.fingerprint,
            )
            .await?;
        Ok(())
    }
    pub async fn review_assumption(
        store: &ProjectStore,
        p: Uuid,
        id: &str,
        aid: &str,
        status: AssumptionStatus,
    ) -> Result<(), ApiError> {
        let changed=sqlx::query("UPDATE system_notes SET status=? WHERE project_id=? AND architecture_id=? AND id=? AND kind='ASSUMPTION'").bind(store::token(status)).bind(p.to_string()).bind(id).bind(aid).execute(&store.pool).await?.rows_affected();
        if changed != 1 {
            return Err(store::missing());
        }
        Ok(())
    }
}
impl ArchitectureRiskService {
    pub async fn bands(store: &ProjectStore, p: Uuid, b: &SeverityBands) -> Result<(), ApiError> {
        b.validate().map_err(bad)?;
        if store.get(p).await?.is_none() {
            return Err(store::missing());
        }
        sqlx::query("INSERT INTO risk_settings VALUES (?,?,?,?,1) ON CONFLICT(project_id) DO UPDATE SET medium=excluded.medium,high=excluded.high,critical=excluded.critical,revision=revision+1").bind(p.to_string()).bind(b.medium).bind(b.high).bind(b.critical).execute(&store.pool).await?;
        Ok(())
    }
    pub async fn import_ai(
        store: &ProjectStore,
        p: Uuid,
        cmp_id: &str,
        rid: &str,
        architecture: &str,
        index: usize,
    ) -> Result<String, ApiError> {
        let c = ArchitectureService::context(store, p).await?;
        let cmp = c
            .workspace
            .comparisons
            .iter()
            .find(|c| c.id == cmp_id && c.architecture_ids.iter().any(|id| id == architecture))
            .ok_or_else(store::missing)?;
        let r = cmp
            .recommendations
            .iter()
            .find(|r| r.id == rid)
            .ok_or_else(store::missing)?;
        let description = r.input.risks.get(index).ok_or_else(store::missing)?.clone();
        let a = c
            .workspace
            .architectures
            .iter()
            .find(|a| a.id == architecture)
            .ok_or_else(store::missing)?;
        let ids = r
            .input
            .evidence_ids
            .iter()
            .filter(|id| {
                a.capabilities
                    .iter()
                    .any(|c| c.input.evidence_ids.contains(id))
            })
            .cloned()
            .collect();
        let input=RiskInput{category:RiskCategory::Integration,description,likelihood:None,impact:None,mitigation:"Investigate AI suggestion; likelihood and impact remain UNKNOWN until independently assessed".into(),evidence_ids:ids};
        Self::save(
            store,
            p,
            architecture,
            &input,
            None,
            RiskOrigin::AiIdentified,
        )
        .await
    }
}
impl ArchitectureService {
    pub async fn transition(
        store: &ProjectStore,
        p: Uuid,
        id: &str,
        revision: i64,
        status: SystemStatus,
    ) -> Result<(), ApiError> {
        if !matches!(
            status,
            SystemStatus::Draft
                | SystemStatus::ReadyForComparison
                | SystemStatus::UnderReview
                | SystemStatus::Rejected
                | SystemStatus::Superseded
        ) {
            return Err(ApiError::bad_request(
                "Selection is only permitted through the human selection endpoint",
            ));
        }
        let n=sqlx::query("UPDATE system_architectures SET status=?,revision=revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND id=? AND revision=?").bind(store::token(status)).bind(p.to_string()).bind(id).bind(revision).execute(&store.pool).await?.rows_affected();
        if n != 1 {
            return Err(ApiError::bad_request(
                "Architecture not found or revision changed",
            ));
        }
        Ok(())
    }
}
