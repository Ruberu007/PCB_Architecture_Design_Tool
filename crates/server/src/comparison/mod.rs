//! Thin HTTP boundary. Domain/service code owns evaluation, scoring and human decisions.
pub mod ai;
pub mod service;
pub(crate) mod store;
use crate::{AppState, error::ApiError, parse_body};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
    routing::{get, post, put},
};
use pcb_domain::comparison::*;
use serde::Deserialize;
use serde_json::{Value, json};
use service::*;
use sha2::Digest;
use uuid::Uuid;
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{p}/comparison-workspace", get(workspace))
        .route(
            "/api/projects/{p}/system-architectures",
            get(list).post(create),
        )
        .route(
            "/api/projects/{p}/system-architectures/from-references",
            post(from_references),
        )
        .route(
            "/api/projects/{p}/system-architectures/generate",
            post(generate),
        )
        .route(
            "/api/projects/{p}/system-architectures/selected",
            get(selected),
        )
        .route(
            "/api/projects/{p}/system-architectures/{id}",
            get(detail).patch(edit),
        )
        .route(
            "/api/projects/{p}/system-architectures/{id}/status",
            axum::routing::patch(transition),
        )
        .route(
            "/api/projects/{p}/system-architectures/{id}/coverage",
            get(coverage),
        )
        .route(
            "/api/projects/{p}/system-architectures/{id}/risks",
            get(risks).post(add_risk),
        )
        .route(
            "/api/projects/{p}/system-architectures/{id}/risks/{rid}",
            axum::routing::patch(edit_risk),
        )
        .route(
            "/api/projects/{p}/system-architectures/{id}/risks/{rid}/review",
            post(review_risk),
        )
        .route(
            "/api/projects/{p}/system-architectures/{id}/assumptions/{aid}",
            axum::routing::patch(assumption),
        )
        .route(
            "/api/projects/{p}/system-architectures/{id}/select",
            post(select),
        )
        .route("/api/projects/{p}/comparison-risk-bands", put(bands))
        .route(
            "/api/projects/{p}/comparisons",
            get(comparisons).post(create_comparison),
        )
        .route("/api/projects/{p}/comparisons/{id}", get(comparison_detail))
        .route("/api/projects/{p}/comparisons/{id}/criteria", put(criteria))
        .route("/api/projects/{p}/comparisons/{id}/ratings", put(rating))
        .route(
            "/api/projects/{p}/comparisons/{id}/evaluate",
            post(evaluate_comparison),
        )
        .route(
            "/api/projects/{p}/comparisons/{id}/ai-analysis",
            post(analysis),
        )
        .route(
            "/api/projects/{p}/comparisons/{id}/recommendations/{rid}/risks",
            post(import_ai_risk),
        )
        .route(
            "/api/projects/{p}/comparisons/{id}/recommendations/{rid}/review",
            post(review_recommendation),
        )
}
async fn workspace(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Value>, ApiError> {
    let c = ArchitectureService::context(&s.store, p).await?;
    Ok(Json(
        json!({"workspace":c.workspace,"assessments":ArchitectureService::assessments(&c)}),
    ))
}
async fn list(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<SystemArchitecture>>, ApiError> {
    Ok(Json(s.store.comparison_workspace(p).await?.architectures))
}
async fn detail(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<SystemArchitecture>, ApiError> {
    Ok(Json(
        s.store
            .comparison_workspace(p)
            .await?
            .architectures
            .into_iter()
            .find(|a| a.id == id)
            .ok_or_else(store::missing)?,
    ))
}
async fn create(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<ArchitectureInput>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let id = ArchitectureService::create(
        &s.store,
        p,
        parse_body(body)?,
        SystemOrigin::EngineerCreated,
    )
    .await?;
    Ok((StatusCode::CREATED, Json(json!({"id":id}))))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Edit {
    input: ArchitectureInput,
    expected_revision: i64,
    status: SystemStatus,
}
async fn edit(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<Edit>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    ArchitectureService::edit(&s.store, p, &id, &b.input, b.expected_revision, b.status).await?;
    Ok(Json(json!({"saved":true})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReferenceInput {
    name: String,
    reference_ids: Vec<String>,
}
async fn from_references(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<ReferenceInput>, JsonRejection>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let b = parse_body(body)?;
    let c = ArchitectureService::context(&s.store, p).await?;
    let input = ArchitectureService::from_references(&b.reference_ids, b.name, &c)?;
    ArchitectureService::validate(&input, &c)?;
    let id = s
        .store
        .save_system(
            p,
            &input,
            SystemOrigin::EngineerCreated,
            None,
            &c.workspace.fingerprint,
        )
        .await?;
    Ok((StatusCode::CREATED, Json(json!({"id":id}))))
}
async fn coverage(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<ArchitectureEvaluation>, ApiError> {
    let c = ArchitectureService::context(&s.store, p).await?;
    let a = c
        .workspace
        .architectures
        .iter()
        .find(|a| a.id == id)
        .ok_or_else(store::missing)?;
    Ok(Json(ArchitectureService::assess(
        a,
        &c,
        &default_criteria(),
        &[],
    )))
}
async fn risks(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Vec<ArchitectureRisk>>, ApiError> {
    let w = s.store.comparison_workspace(p).await?;
    if !w.architectures.iter().any(|a| a.id == id) {
        return Err(store::missing());
    }
    Ok(Json(
        w.risks
            .into_iter()
            .filter(|r| r.architecture_id == id)
            .collect(),
    ))
}
async fn add_risk(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<RiskInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let id = ArchitectureRiskService::save(
        &s.store,
        p,
        &id,
        &parse_body(body)?,
        None,
        RiskOrigin::EngineerAdded,
    )
    .await?;
    Ok(Json(json!({"id":id})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RiskEdit {
    input: RiskInput,
    expected_revision: i64,
}
async fn edit_risk(
    State(s): State<AppState>,
    Path((p, id, rid)): Path<(Uuid, String, String)>,
    body: Result<Json<RiskEdit>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    ArchitectureRiskService::save(
        &s.store,
        p,
        &id,
        &b.input,
        Some((&rid, b.expected_revision)),
        RiskOrigin::EngineerAdded,
    )
    .await?;
    Ok(Json(json!({"saved":true})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RiskReview {
    expected_revision: i64,
    status: RiskStatus,
}
async fn review_risk(
    State(s): State<AppState>,
    Path((p, id, rid)): Path<(Uuid, String, String)>,
    body: Result<Json<RiskReview>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    ArchitectureRiskService::review(&s.store, p, &id, &rid, b.expected_revision, b.status).await?;
    Ok(Json(json!({"saved":true})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AssumptionReview {
    status: AssumptionStatus,
}
async fn assumption(
    State(s): State<AppState>,
    Path((p, id, aid)): Path<(Uuid, String, String)>,
    body: Result<Json<AssumptionReview>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    ArchitectureService::review_assumption(&s.store, p, &id, &aid, b.status).await?;
    Ok(Json(
        json!({"saved":true,"verification_status":"NOT_VERIFIED"}),
    ))
}
async fn bands(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<SeverityBands>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    ArchitectureRiskService::bands(&s.store, p, &b).await?;
    Ok(Json(json!({"saved":true})))
}
async fn comparisons(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<ComparisonSession>>, ApiError> {
    Ok(Json(s.store.comparison_workspace(p).await?.comparisons))
}
async fn comparison_detail(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<ComparisonSession>, ApiError> {
    Ok(Json(
        s.store
            .comparison_workspace(p)
            .await?
            .comparisons
            .into_iter()
            .find(|c| c.id == id)
            .ok_or_else(store::missing)?,
    ))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CompareInput {
    name: String,
    architecture_ids: Vec<String>,
}
async fn create_comparison(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    body: Result<Json<CompareInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    let id = ComparisonService::create(&s.store, p, &b.name, &b.architecture_ids).await?;
    Ok(Json(json!({"id":id})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CriteriaInput {
    expected_revision: i64,
    criteria: Vec<Criterion>,
}
async fn criteria(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<CriteriaInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    ComparisonService::criteria(&s.store, p, &id, b.expected_revision, &b.criteria).await?;
    Ok(Json(json!({"saved":true})))
}
async fn rating(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<RatingInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    ComparisonService::rating(&s.store, p, &id, &parse_body(body)?).await?;
    Ok(Json(json!({"saved":true})))
}
async fn evaluate_comparison(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Value>, ApiError> {
    let id = ComparisonService::evaluate(&s.store, p, &id).await?;
    Ok(Json(json!({"evaluation_id":id})))
}
async fn select(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<SelectionInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let id = ArchitectureSelectionService::select(&s.store, p, &id, &parse_body(body)?).await?;
    Ok(Json(json!({"selection_id":id})))
}
async fn selected(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Option<Selection>>, ApiError> {
    Ok(Json(
        s.store
            .comparison_workspace(p)
            .await?
            .selections
            .into_iter()
            .rev()
            .find(|s| s.status == "CURRENT"),
    ))
}
async fn generate(State(s): State<AppState>, Path(p): Path<Uuid>) -> Result<Json<Value>, ApiError> {
    let id = ai::generate(&s, p).await?;
    Ok(Json(json!({"id":id})))
}
async fn analysis(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Value>, ApiError> {
    let id = ai::analyze(&s, p, &id).await?;
    Ok(Json(json!({"id":id})))
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RecommendationReview {
    status: String,
}
async fn review_recommendation(
    State(s): State<AppState>,
    Path((p, id, rid)): Path<(Uuid, String, String)>,
    body: Result<Json<RecommendationReview>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    ai::review(&s.store, p, &id, &rid, &b.status).await?;
    Ok(Json(json!({"saved":true})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AiRiskInput {
    architecture_id: String,
    risk_index: usize,
}
async fn import_ai_risk(
    State(s): State<AppState>,
    Path((p, id, rid)): Path<(Uuid, String, String)>,
    body: Result<Json<AiRiskInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    let risk = ArchitectureRiskService::import_ai(
        &s.store,
        p,
        &id,
        &rid,
        &b.architecture_id,
        b.risk_index,
    )
    .await?;
    Ok(Json(json!({"id":risk})))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TransitionInput {
    expected_revision: i64,
    status: SystemStatus,
}
async fn transition(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    body: Result<Json<TransitionInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    let b = parse_body(body)?;
    ArchitectureService::transition(&s.store, p, &id, b.expected_revision, b.status).await?;
    Ok(Json(json!({"saved":true})))
}
