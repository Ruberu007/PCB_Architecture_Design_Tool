//! Component research and review. No final selection endpoint exists in Milestone 7.
pub mod distributors;
mod planning;
mod research;
pub mod service;
mod store;
use crate::{AppState, error::ApiError, parse_body, store::ProjectStore};
use axum::{
    Json, Router,
    extract::{Path, State, rejection::JsonRejection},
    routing::{get, post},
};
use pcb_domain::{
    components::*,
    functional::{FunctionalBlock, Interface},
    requirements::EngineeringRequirement,
    research::{EngineeringEvidence, EngineeringSource},
};
use serde::{Deserialize, Serialize};
use serde_json::{Value as JsonValue, json};
use uuid::Uuid;
#[derive(Serialize)]
pub struct Workspace {
    pub prerequisite_met: bool,
    pub prerequisite_message: String,
    pub fingerprint: String,
    pub functional_baseline_id: Option<String>,
    pub power_baseline_id: Option<String>,
    pub blocks: Vec<FunctionalBlock>,
    pub interfaces: Vec<Interface>,
    pub requirements: Vec<EngineeringRequirement>,
    pub components: Vec<Component>,
    pub candidates: Vec<Candidate>,
    pub sources: Vec<EngineeringSource>,
    pub parameters: Vec<Parameter>,
    pub identity_evidence: Vec<EngineeringEvidence>,
    pub plans: Vec<SearchPlan>,
    pub sessions: Vec<ResearchSession>,
    pub evaluations: Vec<Evaluation>,
    pub recommendations: Vec<Recommendation>,
    pub baselines: Vec<CandidateBaseline>,
    pub proposed_power_updates: Vec<PowerUpdateProposal>,
    pub distributor_offers: Vec<DistributorOffer>,
    pub ranking_settings: Vec<RankingSettings>,
    pub search_provider: String,
    pub distributor_provider: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankingSettings {
    pub block_id: String,
    pub weights: Vec<Weight>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanInput {
    pub functional_block_id: String,
    pub preferred_manufacturers: Vec<String>,
    pub excluded_manufacturers: Vec<String>,
    pub maximum_candidates: usize,
    pub extra_constraints: Vec<Constraint>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImportInput {
    pub functional_block_id: String,
    pub component: ComponentInput,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchInput {
    pub plan_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewInput {
    pub expected_revision: i64,
    pub status: Review,
    pub rationale: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterSave {
    pub input: ParameterInput,
    pub expected_revision: Option<i64>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockInput {
    pub functional_block_id: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BaselineInput {
    pub expected_fingerprint: String,
    pub rationale: String,
}
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/projects/{p}/component-workspace", get(workspace))
        .route("/api/projects/{p}/component-search-plans", post(plan))
        .route("/api/projects/{p}/component-research", post(start))
        .route("/api/projects/{p}/component-research/{id}", get(session))
        .route(
            "/api/projects/{p}/component-research/{id}/cancel",
            post(cancel),
        )
        .route("/api/projects/{p}/components/import", post(import))
        .route("/api/projects/{p}/components", get(parts))
        .route("/api/projects/{p}/components/{id}", get(part))
        .route(
            "/api/projects/{p}/components/{id}/parameters",
            get(parameters).post(parameter_save),
        )
        .route(
            "/api/projects/{p}/components/{id}/parameters/{parameter_id}",
            axum::routing::patch(parameter_edit),
        )
        .route(
            "/api/projects/{p}/component-parameters/{id}/review",
            post(parameter_review),
        )
        .route("/api/projects/{p}/components/{id}/evidence", get(evidence))
        .route(
            "/api/projects/{p}/component-sources/{id}/chunks",
            get(chunks),
        )
        .route(
            "/api/projects/{p}/components/{id}/compatibility",
            get(compatibility),
        )
        .route("/api/projects/{p}/components/{id}/evaluate", post(evaluate))
        .route("/api/projects/{p}/component-candidates", get(candidates))
        .route(
            "/api/projects/{p}/component-candidates/{id}/review",
            post(review),
        )
        .route("/api/projects/{p}/component-comparison", get(comparison))
        .route(
            "/api/projects/{p}/component-ranking",
            axum::routing::put(ranking),
        )
        .route(
            "/api/projects/{p}/component-recommendations",
            get(recommendations),
        )
        .route(
            "/api/projects/{p}/component-recommendations/generate",
            post(recommend),
        )
        .route(
            "/api/projects/{p}/component-candidate-baselines",
            post(baseline),
        )
}
async fn workspace(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Workspace>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?))
}
async fn plan(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<PlanInput>, JsonRejection>,
) -> Result<Json<SearchPlan>, ApiError> {
    Ok(Json(planning::create(&s, p, parse_body(b)?).await?))
}
async fn import(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<ImportInput>, JsonRejection>,
) -> Result<Json<JsonValue>, ApiError> {
    Ok(Json(
        json!({"id":research::manual(&s,p,parse_body(b)?).await?}),
    ))
}
async fn start(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<ResearchInput>, JsonRejection>,
) -> Result<Json<JsonValue>, ApiError> {
    Ok(Json(
        json!({"id":research::start(&s,p,&parse_body(b)?.plan_id).await?}),
    ))
}
async fn session(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<ResearchSession>, ApiError> {
    Ok(Json(
        service::workspace(&s, p)
            .await?
            .sessions
            .into_iter()
            .find(|v| v.id == id)
            .ok_or_else(service::missing)?,
    ))
}
async fn cancel(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<JsonValue>, ApiError> {
    research::cancel(&s, p, &id).await?;
    Ok(Json(json!({"cancelled":true})))
}
async fn parts(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Component>>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.components))
}
async fn part(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Component>, ApiError> {
    Ok(Json(
        service::workspace(&s, p)
            .await?
            .components
            .into_iter()
            .find(|v| v.id == id)
            .ok_or_else(service::missing)?,
    ))
}
async fn parameters(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Vec<Parameter>>, ApiError> {
    let w = service::workspace(&s, p).await?;
    service::part(&w, &id)?;
    Ok(Json(
        w.parameters
            .into_iter()
            .filter(|v| v.component_id == id)
            .collect(),
    ))
}
async fn parameter_save(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<ParameterSave>, JsonRejection>,
) -> Result<Json<JsonValue>, ApiError> {
    Ok(Json(
        json!({"id":service::save_parameter(&s,p,&id,parse_body(b)?,None,"ENGINEER_ENTERED").await?}),
    ))
}
async fn parameter_edit(
    State(s): State<AppState>,
    Path((p, id, param)): Path<(Uuid, String, String)>,
    b: Result<Json<ParameterSave>, JsonRejection>,
) -> Result<Json<JsonValue>, ApiError> {
    Ok(Json(
        json!({"id":service::save_parameter(&s,p,&id,parse_body(b)?,Some(&param),"ENGINEER_ENTERED").await?}),
    ))
}
async fn parameter_review(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<ReviewInput>, JsonRejection>,
) -> Result<Json<JsonValue>, ApiError> {
    service::review_parameter(&s, p, &id, parse_body(b)?).await?;
    Ok(Json(json!({"reviewed":true})))
}
async fn evidence(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Vec<EngineeringEvidence>>, ApiError> {
    let w = service::workspace(&s, p).await?;
    let c = service::part(&w, &id)?;
    Ok(Json(
        w.identity_evidence
            .iter()
            .filter(|e| c.identity_evidence_ids.contains(&e.id))
            .cloned()
            .chain(
                w.parameters
                    .iter()
                    .filter(|v| v.component_id == id)
                    .map(|v| v.evidence.clone()),
            )
            .collect(),
    ))
}
async fn chunks(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Vec<pcb_domain::research::DocumentChunk>>, ApiError> {
    Ok(Json(service::chunks(&s.store, p, &id).await?))
}
async fn compatibility(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
) -> Result<Json<Vec<Evaluation>>, ApiError> {
    let w = service::workspace(&s, p).await?;
    service::part(&w, &id)?;
    Ok(Json(
        w.evaluations
            .into_iter()
            .filter(|v| v.component_id == id)
            .collect(),
    ))
}
async fn evaluate(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<BlockInput>, JsonRejection>,
) -> Result<Json<Evaluation>, ApiError> {
    Ok(Json(
        service::evaluate(&s, p, &id, &parse_body(b)?.functional_block_id).await?,
    ))
}
async fn candidates(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Candidate>>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.candidates))
}
async fn review(
    State(s): State<AppState>,
    Path((p, id)): Path<(Uuid, String)>,
    b: Result<Json<ReviewInput>, JsonRejection>,
) -> Result<Json<JsonValue>, ApiError> {
    service::review_candidate(&s, p, &id, parse_body(b)?).await?;
    Ok(Json(json!({"reviewed":true})))
}
async fn comparison(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Ranked>>, ApiError> {
    Ok(Json(service::comparison(&s, p).await?))
}
async fn ranking(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<RankingSettings>, JsonRejection>,
) -> Result<Json<JsonValue>, ApiError> {
    service::ranking(&s, p, parse_body(b)?).await?;
    Ok(Json(json!({"updated":true})))
}
async fn recommendations(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
) -> Result<Json<Vec<Recommendation>>, ApiError> {
    Ok(Json(service::workspace(&s, p).await?.recommendations))
}
async fn recommend(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<BlockInput>, JsonRejection>,
) -> Result<Json<JsonValue>, ApiError> {
    Ok(Json(
        json!({"id":research::recommend(&s,p,&parse_body(b)?.functional_block_id).await?}),
    ))
}
async fn baseline(
    State(s): State<AppState>,
    Path(p): Path<Uuid>,
    b: Result<Json<BaselineInput>, JsonRejection>,
) -> Result<Json<JsonValue>, ApiError> {
    Ok(Json(
        json!({"id":service::baseline(&s,p,parse_body(b)?).await?}),
    ))
}
