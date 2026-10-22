use super::*;
use pcb_domain::requirements::Confidence;
use pcb_domain::{
    components::{self, engine},
    research::{ClaimType, DocumentChunk, EvidenceReview, ExtractionMethod, SupportLevel},
};
use sqlx::Row;
pub fn missing() -> ApiError {
    ApiError(
        axum::http::StatusCode::NOT_FOUND,
        "COMPONENT_NOT_FOUND",
        "Component research record not found in this project".into(),
    )
}
pub fn bad(s: impl Into<String>) -> ApiError {
    ApiError::bad_request(s)
}
pub fn now() -> String {
    crate::power::service::now()
}
pub async fn fingerprint(c: &mut sqlx::SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    let upstream = crate::power::service::stamp(c, p).await?;
    let baseline:Option<String>=sqlx::query_scalar("SELECT id FROM power_baselines WHERE project_id=? AND fingerprint=? AND status='CURRENT' ORDER BY rowid DESC LIMIT 1").bind(p.to_string()).bind(&upstream).fetch_optional(&mut *c).await?;
    store::fingerprint(c, p, &upstream, baseline.as_deref().unwrap_or("-")).await
}
pub async fn guard(
    c: &mut sqlx::SqliteConnection,
    p: Uuid,
    expected: &str,
) -> Result<(), ApiError> {
    if fingerprint(c, p).await? != expected {
        return Err(ApiError(
            axum::http::StatusCode::CONFLICT,
            "COMPONENT_INPUTS_STALE",
            "Engineering inputs changed; refresh and review current component data".into(),
        ));
    }
    Ok(())
}
pub async fn workspace(s: &AppState, p: Uuid) -> Result<Workspace, ApiError> {
    let power = crate::power::service::workspace(&s.store, p).await?;
    let functional = power
        .functional
        .baselines
        .iter()
        .find(|b| b.status == "CURRENT");
    let pb = power.baselines.iter().find(|b| b.status == "CURRENT");
    let ready = power.prerequisite_met && functional.is_some() && pb.is_some();
    let fp = fingerprint(&mut *s.store.pool.acquire().await?, p).await?;
    let mut evaluations = store::all::<Evaluation>(&s.store, p, "component_evaluations").await?;
    for e in &mut evaluations {
        if e.fingerprint != fp || !ready {
            e.status = "STALE".into();
        }
    }
    let mut recommendations =
        store::all::<Recommendation>(&s.store, p, "component_recommendations").await?;
    for r in &mut recommendations {
        if r.fingerprint != fp || !ready {
            r.status = "STALE".into();
        }
    }
    let mut baselines = store::all::<CandidateBaseline>(&s.store, p, "component_baselines").await?;
    for b in &mut baselines {
        if b.fingerprint != fp || !ready {
            b.status = "STALE".into();
        }
    }
    let mut sessions =
        store::all::<ResearchSession>(&s.store, p, "component_research_sessions").await?;
    let rows = sqlx::query("SELECT id,status FROM component_research_sessions WHERE project_id=?")
        .bind(p.to_string())
        .fetch_all(&s.store.pool)
        .await?;
    for session in &mut sessions {
        if let Some(r) = rows.iter().find(|r| r.get::<String, _>("id") == session.id) {
            let status: String = r.get("status");
            if status != session.status {
                session.status = status;
                session.errors.push(
                    "Research interrupted or cancelled; completed candidates retained".into(),
                );
            }
        }
    }
    Ok(Workspace{prerequisite_met:ready,prerequisite_message:if ready{"Current approved engineering baselines loaded"}else{"Current selected architecture, approved functional baseline and approved power baseline are required. Historical candidates remain inspectable"}.into(),fingerprint:fp,functional_baseline_id:functional.map(|b|b.id.clone()),power_baseline_id:pb.map(|b|b.id.clone()),blocks:functional.or_else(||power.functional.baselines.last()).map(|b|b.blocks.clone()).unwrap_or_default(),interfaces:functional.or_else(||power.functional.baselines.last()).map(|b|b.interfaces.clone()).unwrap_or_default(),requirements:power.functional.approved_requirements,components:store::all(&s.store,p,"electronic_components").await?,candidates:store::all(&s.store,p,"component_candidates").await?,sources:store::all(&s.store,p,"component_sources").await?,parameters:store::all(&s.store,p,"component_parameters").await?,identity_evidence:store::all(&s.store,p,"component_evidence").await?,plans:store::all(&s.store,p,"component_search_plans").await?,sessions,evaluations,recommendations,baselines,proposed_power_updates:store::all(&s.store,p,"component_power_updates").await?,distributor_offers:store::all(&s.store,p,"component_distributor_offers").await?,ranking_settings:store::all(&s.store,p,"component_ranking_settings").await?,search_provider:s.research.search.name().into(),distributor_provider:"NOT_CONFIGURED".into()})
}
pub fn ready(w: &Workspace) -> Result<(), ApiError> {
    if !w.prerequisite_met {
        return Err(bad(&w.prerequisite_message));
    }
    Ok(())
}
pub fn block<'a>(w: &'a Workspace, id: &str) -> Result<&'a FunctionalBlock, ApiError> {
    ready(w)?;
    w.blocks
        .iter()
        .find(|b| b.id == id)
        .ok_or_else(|| bad("Use a block from the current approved functional baseline"))
}
pub fn part<'a>(w: &'a Workspace, id: &str) -> Result<&'a Component, ApiError> {
    w.components.iter().find(|v| v.id == id).ok_or_else(missing)
}
pub async fn chunks(
    db: &ProjectStore,
    p: Uuid,
    source: &str,
) -> Result<Vec<DocumentChunk>, ApiError> {
    if !sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM component_sources WHERE project_id=? AND id=?)",
    )
    .bind(p.to_string())
    .bind(source)
    .fetch_one(&db.pool)
    .await?
    {
        return Err(missing());
    }
    let rows=sqlx::query("SELECT snapshot FROM component_source_chunks WHERE project_id=? AND source_id=? ORDER BY chunk_index").bind(p.to_string()).bind(source).fetch_all(&db.pool).await?;
    rows.iter()
        .map(|r| store::decode(&r.get::<String, _>("snapshot")))
        .collect()
}
pub async fn upsert(
    s: &AppState,
    p: Uuid,
    block_id: &str,
    mut input: ComponentInput,
) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    block(&w, block_id)?;
    input.manufacturer = input.manufacturer.trim().into();
    input.manufacturer_part_number = input.manufacturer_part_number.trim().into();
    input.validate().map_err(|e| bad(e.0))?;
    for url in [&input.product_url, &input.datasheet_url]
        .into_iter()
        .flatten()
    {
        crate::research::policy::canonicalize(url).map_err(bad)?;
    }
    let manufacturer = components::normalized_manufacturer(&input.manufacturer);
    let mpn = components::normalized_mpn(&input.manufacturer_part_number).map_err(|e| bad(e.0))?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    let existing = w
        .components
        .iter()
        .find(|c| c.normalized_manufacturer == manufacturer && c.normalized_mpn == mpn);
    let id = if let Some(c) = existing {
        c.id.clone()
    } else {
        let id = store::next(&mut tx, p, "COMP").await?;
        let c = Component {
            id: id.clone(),
            project_id: p.to_string(),
            input,
            normalized_manufacturer: manufacturer.clone(),
            normalized_mpn: mpn.clone(),
            identity_status: Identity::Discovered,
            lifecycle: Lifecycle::Unknown,
            source_ids: vec![],
            identity_evidence_ids: vec![],
            revision: 1,
            created_at: now(),
            updated_at: now(),
        };
        sqlx::query("INSERT INTO electronic_components VALUES (?,?,?,?,?,?)")
            .bind(p.to_string())
            .bind(&id)
            .bind(manufacturer)
            .bind(mpn)
            .bind(store::encode(&c))
            .bind(1i64)
            .execute(&mut *tx)
            .await?;
        id
    };
    if !w
        .candidates
        .iter()
        .any(|c| c.component_id == id && c.functional_block_id == block_id)
    {
        let cid = store::next(&mut tx, p, "CAND").await?;
        let candidate = Candidate {
            id: cid.clone(),
            component_id: id.clone(),
            functional_block_id: block_id.into(),
            status: Review::PendingReview,
            rationale: "Candidate research only; not a final selection".into(),
            revision: 1,
            created_at: now(),
        };
        sqlx::query("INSERT INTO component_candidates VALUES (?,?,?,?,?,?)")
            .bind(p.to_string())
            .bind(&cid)
            .bind(&id)
            .bind(block_id)
            .bind(store::encode(&candidate))
            .bind(1i64)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(id)
}
pub async fn save_parameter(
    s: &AppState,
    p: Uuid,
    component: &str,
    input: ParameterSave,
    edit: Option<&str>,
    method: &str,
) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    ready(&w)?;
    let c = part(&w, component)?;
    let source = w
        .sources
        .iter()
        .find(|v| v.id == input.input.source_id && c.source_ids.contains(&v.id))
        .ok_or_else(|| bad("Use a fetched source linked to this exact component"))?;
    let chunks = chunks(&s.store, p, &source.id).await?;
    components::grounded(&input.input, &chunks).map_err(|e| bad(e.0))?;
    let old = edit
        .map(|id| {
            w.parameters
                .iter()
                .find(|v| v.id == id && v.component_id == component)
                .ok_or_else(missing)
        })
        .transpose()?;
    if old.is_some_and(|v| Some(v.revision) != input.expected_revision) {
        return Err(bad("Parameter revision changed"));
    }
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    let id = if let Some(old) = old {
        old.id.clone()
    } else {
        store::next(&mut tx, p, "CPAR").await?
    };
    let evidence_id = if let Some(old) = old {
        old.evidence.id.clone()
    } else {
        store::next(&mut tx, p, "CEVID").await?
    };
    let evidence = EngineeringEvidence {
        id: evidence_id.clone(),
        project_id: p,
        source_id: source.id.clone(),
        requirement_links: vec![],
        claim: format!(
            "{} {}: {}",
            c.input.manufacturer, c.input.manufacturer_part_number, input.input.parameter
        ),
        claim_type: ClaimType::Capability,
        support_level: SupportLevel::Supports,
        extracted_value: None,
        unit: Some(input.input.unit.symbol().into()),
        evidence_text: input.input.excerpt.clone(),
        locator: input.input.locator.clone(),
        extraction_method: if method == "AI_EXTRACTED" {
            ExtractionMethod::AiExtracted
        } else {
            ExtractionMethod::EngineerAdded
        },
        confidence: Confidence::Low,
        review_status: EvidenceReview::PendingReview,
        source_hash: source.content_hash.clone().ok_or_else(missing)?,
        source_chunk_index: input.input.chunk_index,
        revision: old.map_or(1, |v| v.evidence.revision + 1),
        created_at: now(),
        updated_at: now(),
    };
    let param = Parameter {
        id: id.clone(),
        component_id: component.into(),
        input: input.input.clone(),
        evidence,
        source_authority: source.trust_tier,
        review_status: Review::PendingReview,
        revision: old.map_or(1, |v| v.revision + 1),
        original: old.map(|v| v.original.clone()).unwrap_or(input.input),
        extraction_method: method.into(),
    };
    sqlx::query("INSERT INTO component_evidence VALUES (?,?,?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET snapshot=excluded.snapshot,revision=excluded.revision").bind(p.to_string()).bind(&evidence_id).bind(&source.id).bind(store::encode(&param.evidence)).bind(param.evidence.revision).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO component_parameters VALUES (?,?,?,?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET snapshot=excluded.snapshot,revision=excluded.revision").bind(p.to_string()).bind(&id).bind(component).bind(&evidence_id).bind(store::encode(&param)).bind(param.revision).execute(&mut *tx).await?;
    store::audit(
        &mut tx,
        p,
        &id,
        "PARAMETER",
        param.revision,
        &param.input.rationale,
        &param,
    )
    .await?;
    tx.commit().await?;
    Ok(id)
}
pub async fn review_parameter(
    s: &AppState,
    p: Uuid,
    id: &str,
    input: ReviewInput,
) -> Result<(), ApiError> {
    let w = workspace(s, p).await?;
    ready(&w)?;
    let mut param = w
        .parameters
        .iter()
        .find(|v| v.id == id && v.revision == input.expected_revision)
        .cloned()
        .ok_or_else(missing)?;
    pcb_domain::comparison::check_text(&input.rationale, 2000).map_err(|e| bad(e.0))?;
    if input.status == Review::Reviewed {
        let source = w
            .sources
            .iter()
            .find(|v| {
                v.id == param.input.source_id
                    && v.content_hash.as_deref() == Some(param.evidence.source_hash.as_str())
            })
            .ok_or_else(|| bad("Source content changed; re-extract and review this parameter"))?;
        if !matches!(
            source.trust_tier,
            pcb_domain::research::TrustTier::Tier1Manufacturer
                | pcb_domain::research::TrustTier::Tier2AuthorizedDistributor
        ) {
            return Err(bad(
                "Community or untrusted material cannot establish component electrical specifications",
            ));
        }
        components::grounded(&param.input, &chunks(&s.store, p, &source.id).await?)
            .map_err(|e| bad(e.0))?;
    }
    param.review_status = input.status;
    param.revision += 1;
    param.evidence.review_status = if input.status == Review::Reviewed {
        EvidenceReview::Approved
    } else {
        EvidenceReview::PendingReview
    };
    param.evidence.revision += 1;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    sqlx::query(
        "UPDATE component_parameters SET snapshot=?,revision=? WHERE project_id=? AND id=?",
    )
    .bind(store::encode(&param))
    .bind(param.revision)
    .bind(p.to_string())
    .bind(id)
    .execute(&mut *tx)
    .await?;
    sqlx::query("UPDATE component_evidence SET snapshot=?,revision=? WHERE project_id=? AND id=?")
        .bind(store::encode(&param.evidence))
        .bind(param.evidence.revision)
        .bind(p.to_string())
        .bind(&param.evidence.id)
        .execute(&mut *tx)
        .await?;
    if param.input.parameter == "LIFECYCLE" {
        if param.source_authority != pcb_domain::research::TrustTier::Tier1Manufacturer {
            return Err(bad(
                "Lifecycle must come from manufacturer evidence, not distributor stock",
            ));
        }
        let Value::Enum { value } = &param.input.value else {
            return Err(bad(
                "Lifecycle requires a recognized manufacturer status enum",
            ));
        };
        let lifecycle: Lifecycle =
            serde_json::from_value(json!(value)).map_err(|_| bad("Unknown lifecycle status"))?;
        let mut component = part(&w, &param.component_id)?.clone();
        component.lifecycle = if input.status == Review::Reviewed {
            lifecycle
        } else {
            Lifecycle::Unknown
        };
        component.revision += 1;
        sqlx::query(
            "UPDATE electronic_components SET snapshot=?,revision=? WHERE project_id=? AND id=?",
        )
        .bind(store::encode(&component))
        .bind(component.revision)
        .bind(p.to_string())
        .bind(&component.id)
        .execute(&mut *tx)
        .await?;
    }
    store::audit(
        &mut tx,
        p,
        id,
        "PARAMETER",
        param.revision,
        &input.rationale,
        &param,
    )
    .await?;
    if input.status == Review::Reviewed
        && matches!(
            param.input.parameter.as_str(),
            "CURRENT_MAXIMUM"
                | "CURRENT_PEAK"
                | "CURRENT_TYPICAL"
                | "QUIESCENT_CURRENT"
                | "EFFICIENCY"
                | "SUPPLY_VOLTAGE"
        )
    {
        for candidate in w
            .candidates
            .iter()
            .filter(|v| v.component_id == param.component_id)
        {
            let pid = store::next(&mut tx, p, "PUPDATE").await?;
            let proposal=PowerUpdateProposal{id:pid.clone(),component_id:param.component_id.clone(),functional_block_id:candidate.functional_block_id.clone(),parameter_id:id.into(),power_baseline_id:w.power_baseline_id.clone().unwrap(),evidence_id:param.evidence.id.clone(),status:"PENDING_REVIEW".into(),rationale:"New candidate evidence may justify a future controlled power update; approved power records were not changed".into()};
            sqlx::query("INSERT INTO component_power_updates VALUES (?,?,?,?,?)")
                .bind(p.to_string())
                .bind(&pid)
                .bind(&param.component_id)
                .bind(id)
                .bind(store::encode(&proposal))
                .execute(&mut *tx)
                .await?;
        }
    }
    tx.commit().await?;
    Ok(())
}
pub async fn review_candidate(
    s: &AppState,
    p: Uuid,
    id: &str,
    input: ReviewInput,
) -> Result<(), ApiError> {
    let w = workspace(s, p).await?;
    ready(&w)?;
    let mut candidate = w
        .candidates
        .iter()
        .find(|v| v.id == id && v.revision == input.expected_revision)
        .cloned()
        .ok_or_else(missing)?;
    pcb_domain::comparison::check_text(&input.rationale, 2000).map_err(|e| bad(e.0))?;
    candidate.status = input.status;
    candidate.rationale = input.rationale;
    candidate.revision += 1;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    sqlx::query(
        "UPDATE component_candidates SET snapshot=?,revision=? WHERE project_id=? AND id=?",
    )
    .bind(store::encode(&candidate))
    .bind(candidate.revision)
    .bind(p.to_string())
    .bind(id)
    .execute(&mut *tx)
    .await?;
    store::audit(
        &mut tx,
        p,
        id,
        "CANDIDATE",
        candidate.revision,
        &candidate.rationale,
        &candidate,
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
pub async fn evaluate(
    s: &AppState,
    p: Uuid,
    id: &str,
    block_id: &str,
) -> Result<Evaluation, ApiError> {
    let w = workspace(s, p).await?;
    block(&w, block_id)?;
    let component = part(&w, id)?;
    let candidate = w
        .candidates
        .iter()
        .find(|v| v.component_id == id && v.functional_block_id == block_id)
        .ok_or_else(missing)?;
    if candidate.status == Review::Rejected {
        return Err(bad(
            "Rejected candidates are excluded from normal evaluation",
        ));
    }
    let plan = w
        .plans
        .iter()
        .rev()
        .find(|v| {
            v.functional_block_id == block_id
                && Some(v.functional_baseline_id.as_str()) == w.functional_baseline_id.as_deref()
                && Some(v.power_baseline_id.as_str()) == w.power_baseline_id.as_deref()
        })
        .ok_or_else(|| bad("Generate current search criteria first"))?;
    let mut result = engine::evaluate(
        component,
        block_id,
        &plan.constraints,
        &w.parameters
            .iter()
            .filter(|v| v.component_id == id)
            .cloned()
            .collect::<Vec<_>>(),
    );
    result.fingerprint = w.fingerprint.clone();
    result.evaluated_at = now();
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    result.id = store::next(&mut tx, p, "CEVAL").await?;
    sqlx::query("INSERT INTO component_evaluations VALUES (?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&result.id)
        .bind(id)
        .bind(block_id)
        .bind(&result.fingerprint)
        .bind(store::encode(&result))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(result)
}
pub async fn comparison(s: &AppState, p: Uuid) -> Result<Vec<Ranked>, ApiError> {
    let w = workspace(s, p).await?;
    let mut ranked = vec![];
    for block in &w.blocks {
        let mut seen = std::collections::HashSet::new();
        let evaluations = w
            .evaluations
            .iter()
            .rev()
            .filter(|e| {
                e.functional_block_id == block.id
                    && e.status == "CURRENT"
                    && seen.insert(&e.component_id)
                    && w.candidates.iter().any(|c| {
                        c.component_id == e.component_id
                            && c.functional_block_id == block.id
                            && c.status != Review::Rejected
                    })
            })
            .cloned()
            .collect::<Vec<_>>();
        let weights = w
            .ranking_settings
            .iter()
            .find(|s| s.block_id == block.id)
            .map(|s| s.weights.clone())
            .unwrap_or_else(|| {
                vec![
                    Weight {
                        parameter: "SUPPLY_VOLTAGE".into(),
                        weight: 1.,
                    },
                    Weight {
                        parameter: "CURRENT_PEAK".into(),
                        weight: 1.,
                    },
                    Weight {
                        parameter: "OPERATING_TEMPERATURE".into(),
                        weight: 1.,
                    },
                ]
            });
        ranked.extend(engine::rank(&evaluations, &weights).map_err(|e| bad(e.0))?);
    }
    Ok(ranked)
}
pub async fn ranking(s: &AppState, p: Uuid, input: RankingSettings) -> Result<(), ApiError> {
    let w = workspace(s, p).await?;
    block(&w, &input.block_id)?;
    engine::rank(&[], &input.weights).map_err(|e| bad(e.0))?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    sqlx::query("INSERT INTO component_ranking_settings VALUES (?,?,?,1) ON CONFLICT(project_id,block_id) DO UPDATE SET snapshot=excluded.snapshot,revision=revision+1").bind(p.to_string()).bind(&input.block_id).bind(store::encode(&input)).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}
pub async fn baseline(s: &AppState, p: Uuid, input: BaselineInput) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    ready(&w)?;
    if input.expected_fingerprint != w.fingerprint {
        return Err(bad("Candidate review inputs changed"));
    }
    pcb_domain::comparison::check_text(&input.rationale, 4000).map_err(|e| bad(e.0))?;
    let candidates = w
        .candidates
        .iter()
        .filter(|c| c.status != Review::PendingReview)
        .cloned()
        .collect::<Vec<_>>();
    if candidates.is_empty() {
        return Err(bad(
            "Review at least one candidate before recording a candidate baseline",
        ));
    }
    let rankings = comparison(s, p).await?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, p, &w.fingerprint).await?;
    let id = store::next(&mut tx, p, "CBASE").await?;
    let b=CandidateBaseline{id:id.clone(),fingerprint:w.fingerprint.clone(),status:"CURRENT".into(),functional_baseline_id:w.functional_baseline_id.unwrap(),power_baseline_id:w.power_baseline_id.unwrap(),components:w.components,parameters:w.parameters,sources:w.sources,identity_evidence:w.identity_evidence,candidates,evaluations:w.evaluations.into_iter().filter(|v|v.status=="CURRENT").collect(),rankings,unresolved_issues:vec!["Reviewed candidates are not final component selections; unresolved compatibility remains visible".into()],rationale:input.rationale,created_at:now()};
    sqlx::query("INSERT INTO component_baselines VALUES (?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(&b.fingerprint)
        .bind(store::encode(&b))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
