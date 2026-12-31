use super::*;
use ai_providers::{AiProvider, StructuredRequest};
use std::sync::Arc;
async fn provider(s: &AppState) -> Result<(Arc<dyn AiProvider>, String, String), ApiError> {
    let active = s.ai.read().await;
    let a = active.as_ref().ok_or_else(|| {
        ApiError::bad_request(
            "Configure a structured-output AI provider before requesting suggestions",
        )
    })?;
    Ok((
        a.provider.clone(),
        store::token(a.config.provider),
        a.config.model.clone(),
    ))
}
fn invalid() -> ApiError {
    ApiError(
        StatusCode::BAD_GATEWAY,
        "INVALID_ARCHITECTURE_ANALYSIS",
        "AI output failed schema or project evidence validation. Nothing was saved".into(),
    )
}
async fn structured(ai: &dyn AiProvider, prompt: Value, schema: &str) -> Result<Value, ApiError> {
    let text = prompt.to_string();
    if text.len() > 96_000 {
        return Err(ApiError::bad_request(
            "Architecture AI context exceeds the 96 KiB budget; reduce candidate scope",
        ));
    }
    let schema: Value = serde_json::from_str(schema).expect("checked schema");
    let response = tokio::time::timeout(
        ai_providers::STRUCTURED_TIMEOUT,
        ai.structured(StructuredRequest {
            system_prompt: include_str!("../prompts/architecture-v1.txt"),
            prompt: &text,
            schema: &schema,
        }),
    )
    .await
    .map_err(|_| {
        ApiError(
            StatusCode::GATEWAY_TIMEOUT,
            "ARCHITECTURE_AI_TIMEOUT",
            "Architecture analysis timed out".into(),
        )
    })??;
    let value: Value = serde_json::from_str(&response.text).map_err(|_| invalid())?;
    if !crate::requirements::schema::valid(&value, &schema) {
        return Err(invalid());
    }
    Ok(value)
}
fn input_context(c: &Context) -> Value {
    json!({"approved_requirements":c.requirements.iter().filter(|r|r.review_status==pcb_domain::requirements::ReviewStatus::Approved).map(|r|json!({"id":r.id,"content":r.content})).collect::<Vec<_>>(),"approved_evidence":c.research.evidence.iter().filter(|e|valid_evidence(&e.id,&c.requirements,&c.research).is_some()).collect::<Vec<_>>(),"approved_reference_architectures":c.research.architectures.iter().filter(|a|reference_valid(&a.id,&c.research)).collect::<Vec<_>>()})
}
pub async fn generate(s: &AppState, p: Uuid) -> Result<String, ApiError> {
    let _permit = s.analysis_slots.clone().try_acquire_owned().map_err(|_| {
        ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "AI_BUSY",
            "An analysis is already running".into(),
        )
    })?;
    let (ai, _, _) = provider(s).await?;
    let c = ArchitectureService::context(&s.store, p).await?;
    if !c
        .requirements
        .iter()
        .any(|r| r.review_status == pcb_domain::requirements::ReviewStatus::Approved)
    {
        return Err(ApiError::bad_request(
            "Approve requirements before generating candidates",
        ));
    }
    let mut feedback = None;
    loop {
        match propose(s, p, ai.as_ref(), &c, feedback.as_deref()).await {
            Err(e) if feedback.is_none() && e.1 == "INVALID_ARCHITECTURE_ANALYSIS" => {
                feedback = Some(e.2);
            }
            result => return result,
        }
    }
}
async fn propose(
    s: &AppState,
    p: Uuid,
    ai: &dyn AiProvider,
    c: &Context,
    feedback: Option<&str>,
) -> Result<String, ApiError> {
    let output=structured(ai,json!({"task":"Suggest one unverified architecture candidate using the supplied evidence, capabilities only; no component selection. When existing_candidates is not empty, propose a clearly different approach with a different name","existing_candidates":c.workspace.architectures.iter().filter(|a|!matches!(a.status,SystemStatus::Rejected|SystemStatus::Superseded)).map(|a|json!({"name":a.name,"description":a.description})).collect::<Vec<_>>(),"previous_answer_was_refused_because":feedback,"context":input_context(c)}),include_str!("../../../domain/schema/system-architecture-v1.json")).await?;
    let mut input: ArchitectureInput = serde_json::from_value(output).map_err(|_| invalid())?;
    if !matches!(
        input.architecture_type,
        SystemType::CustomProposed | SystemType::CompositeReference
    ) {
        return Err(invalid());
    }
    input.assumptions.push(
        "AI-proposed system integration and all unsourced capabilities remain NOT_VERIFIED".into(),
    );
    ArchitectureService::validate(&input, c).map_err(|e| {
        ApiError(
            StatusCode::BAD_GATEWAY,
            "INVALID_ARCHITECTURE_ANALYSIS",
            format!("The AI answer was refused: {}. Nothing was saved", e.2),
        )
    })?;
    s.store
        .save_system(
            p,
            &input,
            SystemOrigin::AiProposed,
            None,
            &c.workspace.fingerprint,
        )
        .await
}
pub async fn analyze(s: &AppState, p: Uuid, id: &str) -> Result<String, ApiError> {
    let _permit = s.analysis_slots.clone().try_acquire_owned().map_err(|_| {
        ApiError(
            StatusCode::TOO_MANY_REQUESTS,
            "AI_BUSY",
            "An analysis is already running".into(),
        )
    })?;
    let (ai, name, model) = provider(s).await?;
    let c = ArchitectureService::context(&s.store, p).await?;
    let cmp = c
        .workspace
        .comparisons
        .iter()
        .find(|c| c.id == id)
        .ok_or_else(store::missing)?;
    let run = cmp
        .evaluations
        .last()
        .filter(|r| r.status == "CURRENT")
        .ok_or_else(|| {
            ApiError::bad_request("Evaluate the current comparison before requesting AI analysis")
        })?;
    let candidates = c
        .workspace
        .architectures
        .iter()
        .filter(|a| cmp.architecture_ids.contains(&a.id))
        .collect::<Vec<_>>();
    let output=structured(ai.as_ref(),json!({"task":"Analyze strengths, weaknesses, integration risks, uncertainty and follow-up. Do not alter deterministic results or weights. Return insufficient evidence when needed.","context":input_context(&c),"candidates":candidates,"comparison":cmp.criteria,"deterministic_evaluation":run}),include_str!("../../../domain/schema/architecture-recommendation-v1.json")).await?;
    let result: RecommendationInput = serde_json::from_value(output).map_err(|_| invalid())?;
    validate_recommendation(&result, cmp, run, &c)?;
    let mut tx = s.store.pool.begin().await?;
    store::guard(&mut tx, p, &c.workspace.fingerprint).await?;
    let rid = store::next(&mut tx, p, "REC").await?;
    sqlx::query("INSERT INTO architecture_recommendations(project_id,comparison_id,evaluation_id,id,provider,model,result) VALUES (?,?,?,?,?,?,?)").bind(p.to_string()).bind(id).bind(&run.id).bind(&rid).bind(name).bind(model).bind(store::encode(&result)).execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(rid)
}
pub fn validate_recommendation(
    r: &RecommendationInput,
    cmp: &ComparisonSession,
    run: &EvaluationRun,
    c: &Context,
) -> Result<(), ApiError> {
    if !["CANDIDATES", "INSUFFICIENT_EVIDENCE"].contains(&r.outcome.as_str())
        || !["LOW", "MEDIUM", "HIGH"].contains(&r.confidence.as_str())
        || r.recommended_architecture_ids.len() > 4
        || r.evidence_ids.len() > 64
        || r.risks.len() > 24
        || r.strengths.len() > 24
        || r.weaknesses.len() > 24
        || r.unresolved_questions.len() > 32
    {
        return Err(invalid());
    }
    check_text(&r.rationale, 4000).map_err(|_| invalid())?;
    for t in r
        .strengths
        .iter()
        .chain(&r.weaknesses)
        .chain(&r.risks)
        .chain(&r.unresolved_questions)
    {
        check_text(t, 1500).map_err(|_| invalid())?;
    }
    if (r.outcome == "INSUFFICIENT_EVIDENCE" && !r.recommended_architecture_ids.is_empty())
        || (r.outcome == "CANDIDATES"
            && (r.recommended_architecture_ids.is_empty() || r.evidence_ids.is_empty()))
    {
        return Err(invalid());
    }
    let allids = cmp
        .architecture_ids
        .iter()
        .filter_map(|id| c.workspace.architectures.iter().find(|a| a.id == *id))
        .flat_map(|a| a.capabilities.iter().flat_map(|c| &c.input.evidence_ids))
        .collect::<std::collections::HashSet<_>>();
    if r.evidence_ids.iter().any(|id| {
        valid_evidence(id, &c.requirements, &c.research).is_none() || !allids.contains(id)
    }) {
        return Err(invalid());
    }
    if r.recommended_architecture_ids.iter().any(|id| {
        !cmp.architecture_ids.contains(id)
            || !run
                .results
                .iter()
                .any(|a| a.architecture_id == *id && a.eligibility != Eligibility::Ineligible)
    }) {
        return Err(invalid());
    }
    for id in &r.recommended_architecture_ids {
        let a = c
            .workspace
            .architectures
            .iter()
            .find(|a| a.id == *id)
            .ok_or_else(invalid)?;
        if !a.capabilities.iter().any(|cap| {
            cap.input
                .evidence_ids
                .iter()
                .any(|id| r.evidence_ids.contains(id))
        }) {
            return Err(invalid());
        }
    }
    Ok(())
}

pub async fn review(
    store: &crate::store::ProjectStore,
    p: Uuid,
    id: &str,
    rid: &str,
    status: &str,
) -> Result<(), ApiError> {
    if !["REVIEWED", "REJECTED", "PENDING_REVIEW"].contains(&status) {
        return Err(ApiError::bad_request("Invalid recommendation review"));
    }
    let n=sqlx::query("UPDATE architecture_recommendations SET review_status=? WHERE project_id=? AND comparison_id=? AND id=?").bind(status).bind(p.to_string()).bind(id).bind(rid).execute(&store.pool).await?.rows_affected();
    if n != 1 {
        return Err(store::missing());
    }
    Ok(())
}
