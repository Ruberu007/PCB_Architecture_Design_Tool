//! Human component selection, distinct from research and electrical verification.
mod ai;
pub mod service;
pub(crate) mod store;
use crate::{AppState, error::ApiError, parse_body, store::ProjectStore};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::{get, post},
};
use pcb_domain::selection::*;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;
fn bad(v: impl Into<String>) -> ApiError {
    ApiError::bad_request(v)
}
fn now() -> String {
    crate::power::service::now()
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mutation {
    pub input: Value,
    pub expected_revision: Option<i64>,
    pub expected_fingerprint: String,
    pub actor: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Approval {
    pub expected_fingerprint: String,
    pub rationale: String,
    pub actor: String,
    pub acknowledged: bool,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AiInput {
    pub selection_id: String,
}
#[derive(Serialize)]
pub struct Workspace {
    pub prerequisite_met: bool,
    pub prerequisite_message: String,
    pub fingerprint: String,
    pub upstream_stamp: String,
    pub technical_stamp: String,
    pub candidates: crate::components::Workspace,
    pub candidate_baseline_id: Option<String>,
    pub architecture_id: Option<String>,
    pub selections: Vec<Selection>,
    pub instances: Vec<ComponentInstance>,
    pub allocations: Vec<Allocation>,
    pub decisions: Vec<Decision>,
    pub alternatives: Vec<Alternative>,
    pub dependencies: Vec<Dependency>,
    pub exceptions: Vec<Exception>,
    pub issue_reviews: Vec<IssueReview>,
    pub validation: Validation,
    pub saved_validations: Vec<Validation>,
    pub baselines: Vec<Baseline>,
    pub ai_reviews: Vec<AiReview>,
}
pub fn routes() -> Router<AppState> {
    let r = Router::new()
        .route(
            "/api/projects/{p}/component-selection/workspace",
            get(workspace),
        )
        .route(
            "/api/projects/{p}/component-selection/records/{kind}",
            post(create),
        )
        .route(
            "/api/projects/{p}/component-selection/records/{kind}/{id}",
            axum::routing::patch(edit).delete(remove),
        )
        .route(
            "/api/projects/{p}/component-selection/replace/{id}",
            post(replace),
        )
        .route(
            "/api/projects/{p}/component-selection/validate",
            post(validate),
        )
        .route(
            "/api/projects/{p}/component-selection/approve",
            post(approve),
        )
        .route(
            "/api/projects/{p}/component-selection/baseline",
            get(baseline),
        )
        .route(
            "/api/projects/{p}/component-selection/history",
            get(history),
        )
        .route("/api/projects/{p}/component-selection/issues", get(issues))
        .route(
            "/api/projects/{p}/component-selection/completeness",
            get(completeness),
        )
        .route(
            "/api/projects/{p}/component-selection/power-impact",
            get(power),
        )
        .route(
            "/api/projects/{p}/component-selection/review-ai",
            post(review_ai),
        );
    r.route("/api/projects/{p}/component-selections", get(selections))
}
async fn workspace(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Workspace>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?))
}
async fn create(
    State(s): State<AppState>,
    Path((p, kind)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::mutate(&s,p,&kind,None,parse_body(b)?,false).await?}),
    ))
}
async fn edit(
    State(s): State<AppState>,
    Path((p, kind, id)): Path<(Uuid, String, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::mutate(&s,p,&kind,Some(&id),parse_body(b)?,false).await?}),
    ))
}
async fn remove(
    State(s): State<AppState>,
    Path((p, kind, id)): Path<(Uuid, String, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::mutate(&s,p,&kind,Some(&id),parse_body(b)?,true).await?}),
    ))
}
async fn replace(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<Mutation>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::replace(&s,p,&id,parse_body(b)?).await?}),
    ))
}
async fn validate(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Validation>, ApiError> {
    Ok(Json(service::validate(&s, p).await?))
}
async fn approve(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<Approval>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":service::approve(&s,p,parse_body(b)?).await?}),
    ))
}
async fn baseline(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Option<Baseline>>, ApiError> {
    Ok(Json(
        service::workspace(&s, p)
            .await?
            .baselines
            .into_iter()
            .last(),
    ))
}
async fn selections(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Selection>>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.selections))
}
async fn issues(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Issue>>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.validation.issues))
}
async fn completeness(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Completeness>>, ApiError> {
    Ok(Json(
        service::workspace(&s, p).await?.validation.completeness,
    ))
}
async fn power(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<PowerImpact>>, ApiError> {
    Ok(Json(
        service::workspace(&s, p).await?.validation.power_impacts,
    ))
}
async fn history(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Value>>, ApiError> {
    Ok(Json(service::history(&s, p).await?))
}
async fn review_ai(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<AiInput>, JsonRejection>,
) -> Result<Json<Value>, ApiError> {
    Ok(Json(
        json!({"id":ai::review(&s,p,&parse_body(b)?.selection_id).await?}),
    ))
}
