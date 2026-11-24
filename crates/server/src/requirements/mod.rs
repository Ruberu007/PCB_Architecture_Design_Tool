//! Extraction orchestration and HTTP boundary. No vendor client or engineering verification.
pub(crate) mod schema;
use crate::{AppState, error::ApiError, parse_body};
use ai_providers::{AiProvider, ProviderError, StructuredRequest};
use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
};
use pcb_domain::requirements::*;
use serde::Deserialize;
use std::time::Instant;
use uuid::Uuid;

pub const PROMPT_VERSION: &str = "requirements-v4-typed-contract";
pub const SYSTEM_PROMPT: &str = include_str!("../prompts/requirements-v1.txt");
pub const EXTRACTION_SCHEMA: &str =
    include_str!("../../../domain/schema/requirements-extraction-v1.json");

pub struct RequirementExtractionService;
impl RequirementExtractionService {
    pub async fn extract(
        provider: &dyn AiProvider,
        text: &str,
    ) -> Result<RequirementExtractionResult, ApiError> {
        bounded(text, 30_000, true).map_err(|e| ApiError::bad_request(e.to_string()))?;
        let schema: serde_json::Value =
            serde_json::from_str(EXTRACTION_SCHEMA).expect("checked extraction schema");
        let response = provider
            .structured(StructuredRequest {
                system_prompt: SYSTEM_PROMPT,
                prompt: text,
                schema: &schema,
            })
            .await
            .map_err(|error| match error {
                ProviderError::InvalidResponse => invalid_output("Provider response was empty, malformed, oversized, or echoed a credential. Check the selected API protocol and structured-output support."),
                ProviderError::InvalidStructuredJson => invalid_output("Provider output was not valid JSON. Select strict JSON schema if supported; JSON-object mode alone does not enforce the extraction schema."),
                ProviderError::IncompleteResponse => invalid_output("Provider response was incomplete or reached its output limit. Try a smaller input or review the provider's generation limits."),
                ProviderError::RefusedResponse => invalid_output("Provider declined to generate structured output. Review the input; no partial requirements were accepted."),
                other => ApiError::from(other),
            })?;
        let value: serde_json::Value = serde_json::from_str(&response.text).map_err(|_| {
            invalid_output(
                "Provider output was not valid JSON. Select strict JSON schema if supported.",
            )
        })?;
        if let Some(failure) = schema::failure(&value, &schema) {
            return Err(invalid_output(&failure));
        }
        let result: RequirementExtractionResult = serde_json::from_value(value).map_err(|_| {
            invalid_output("JSON fields do not match the requirements extraction format.")
        })?;
        result.validate(text).map_err(|error| {
            let record = result.requirements.iter().enumerate().find(|(index, r)| {
                r.validate_extracted(text, *index, result.requirements.len())
                    .is_err()
            });
            match record {
                Some((index, _)) => {
                    invalid_output(&format!("Requirement {}: {}", index + 1, error))
                }
                None => invalid_output(&error.to_string()),
            }
        })?;
        Ok(result)
    }
}
fn invalid_output(reason: &str) -> ApiError {
    ApiError(
        StatusCode::BAD_GATEWAY,
        "INVALID_EXTRACTION",
        format!(
            "Structured requirement extraction was rejected. {reason} Nothing was saved. Review the input and structured-output settings before retrying."
        ),
    )
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AnalyzeInput {
    pub text: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualInput {
    pub content: RequirementContent,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditInput {
    pub content: RequirementContent,
    pub expected_revision: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RevisionInput {
    pub expected_revision: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewInput {
    pub status: ReviewStatus,
    pub expected_revision: i64,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IssueInput {
    pub status: IssueStatus,
    pub answer: Option<String>,
}
fn project_id(value: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(value).map_err(|_| ApiError::bad_request("Invalid project ID"))
}
async fn existing(state: &AppState, id: &str) -> Result<Uuid, ApiError> {
    let id = project_id(id)?;
    if state.store.get(id).await?.is_none() {
        return Err(ApiError(
            StatusCode::NOT_FOUND,
            "PROJECT_NOT_FOUND",
            "Project not found".into(),
        ));
    }
    Ok(id)
}
pub async fn list(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<RequirementWorkspace>, ApiError> {
    let project = existing(&state, &id).await?;
    Ok(Json(state.store.requirement_workspace(project).await?))
}
pub async fn analyze(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Result<Json<AnalyzeInput>, JsonRejection>,
) -> Result<Json<RequirementWorkspace>, ApiError> {
    let project = existing(&state, &id).await?;
    let input = parse_body(body)?;
    bounded(&input.text, 30_000, true).map_err(|e| ApiError::bad_request(e.to_string()))?;
    let _analysis = state.requirement_analysis_lock.lock().await;
    let (provider, kind, model, configuration) = {
        let active = state.ai.read().await;
        let active = active.as_ref().ok_or(ApiError(
            StatusCode::CONFLICT,
            "PROVIDER_NOT_CONFIGURED",
            "Configure an AI provider before analyzing requirements".into(),
        ))?;
        (
            active.provider.clone(),
            active.config.provider,
            active.config.model.clone(),
            serde_json::to_string(&active.config).expect("public provider configuration"),
        )
    };
    let provider_name = serde_json::to_value(kind)
        .expect("provider")
        .as_str()
        .expect("provider name")
        .to_owned();
    let key = crate::store::ProjectStore::analysis_key(
        &input.text,
        &provider_name,
        &model,
        &configuration,
    );
    if state.store.reusable_analysis(project, &key).await? {
        tracing::info!(project_id=%project,prompt_version=PROMPT_VERSION,"Requirement analysis reused; provider not called");
        return Ok(Json(state.store.requirement_workspace(project).await?));
    }
    let start = Instant::now();
    tracing::info!(project_id=%project,provider=?kind,model=%model,prompt_version=PROMPT_VERSION,"Requirement analysis requested");
    let result = RequirementExtractionService::extract(provider.as_ref(), &input.text).await;
    match result {
        Ok(result) => {
            let count = result.requirements.len();
            let missing = result.missing_information.len();
            let ambiguous = result.ambiguities.len();
            let provider = serde_json::to_value(kind)
                .expect("provider enum")
                .as_str()
                .expect("provider string")
                .to_owned();
            state
                .store
                .persist_analysis_key(project, &input.text, &provider, &model, result, &key)
                .await?;
            tracing::info!(project_id=%project,requirement_count=count,missing_count=missing,ambiguity_count=ambiguous,duration_ms=start.elapsed().as_millis() as u64,"Requirement analysis created with record-level reuse; existing decisions preserved");
            Ok(Json(state.store.requirement_workspace(project).await?))
        }
        Err(error) => {
            tracing::warn!(project_id=%project,error_code=error.1,failure_reason=%error.2,duration_ms=start.elapsed().as_millis() as u64,"Requirement analysis failed");
            Err(error)
        }
    }
}
pub async fn create(
    State(state): State<AppState>,
    Path(id): Path<String>,
    body: Result<Json<ManualInput>, JsonRejection>,
) -> Result<(StatusCode, Json<RequirementWorkspace>), ApiError> {
    let project = existing(&state, &id).await?;
    state
        .store
        .create_requirement(project, parse_body(body)?.content)
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(state.store.requirement_workspace(project).await?),
    ))
}
pub async fn edit(
    State(state): State<AppState>,
    Path((id, rid)): Path<(String, String)>,
    body: Result<Json<EditInput>, JsonRejection>,
) -> Result<Json<RequirementWorkspace>, ApiError> {
    let project = existing(&state, &id).await?;
    let input = parse_body(body)?;
    state
        .store
        .edit_requirement(project, &rid, input.expected_revision, input.content)
        .await?;
    Ok(Json(state.store.requirement_workspace(project).await?))
}
pub async fn delete(
    State(state): State<AppState>,
    Path((id, rid)): Path<(String, String)>,
    body: Result<Json<RevisionInput>, JsonRejection>,
) -> Result<Json<RequirementWorkspace>, ApiError> {
    let project = existing(&state, &id).await?;
    state
        .store
        .delete_requirement(project, &rid, parse_body(body)?.expected_revision)
        .await?;
    Ok(Json(state.store.requirement_workspace(project).await?))
}
async fn review_action(
    state: AppState,
    id: String,
    rid: String,
    input: RevisionInput,
    status: ReviewStatus,
) -> Result<Json<RequirementWorkspace>, ApiError> {
    let project = existing(&state, &id).await?;
    state
        .store
        .review_requirement(project, &rid, input.expected_revision, status)
        .await?;
    Ok(Json(state.store.requirement_workspace(project).await?))
}
pub async fn approve(
    State(state): State<AppState>,
    Path((id, rid)): Path<(String, String)>,
    body: Result<Json<RevisionInput>, JsonRejection>,
) -> Result<Json<RequirementWorkspace>, ApiError> {
    review_action(state, id, rid, parse_body(body)?, ReviewStatus::Approved).await
}
pub async fn reject(
    State(state): State<AppState>,
    Path((id, rid)): Path<(String, String)>,
    body: Result<Json<RevisionInput>, JsonRejection>,
) -> Result<Json<RequirementWorkspace>, ApiError> {
    review_action(state, id, rid, parse_body(body)?, ReviewStatus::Rejected).await
}
pub async fn review(
    State(state): State<AppState>,
    Path((id, rid)): Path<(String, String)>,
    body: Result<Json<ReviewInput>, JsonRejection>,
) -> Result<Json<RequirementWorkspace>, ApiError> {
    let input = parse_body(body)?;
    review_action(
        state,
        id,
        rid,
        RevisionInput {
            expected_revision: input.expected_revision,
        },
        input.status,
    )
    .await
}
pub async fn issue(
    State(state): State<AppState>,
    Path((id, iid)): Path<(String, String)>,
    body: Result<Json<IssueInput>, JsonRejection>,
) -> Result<Json<RequirementWorkspace>, ApiError> {
    let project = existing(&state, &id).await?;
    let input = parse_body(body)?;
    state
        .store
        .update_issue(project, &iid, input.status, input.answer)
        .await?;
    Ok(Json(state.store.requirement_workspace(project).await?))
}
pub async fn accept(
    State(state): State<AppState>,
    Path((id, iid)): Path<(String, String)>,
    body: Result<Json<ManualInput>, JsonRejection>,
) -> Result<Json<RequirementWorkspace>, ApiError> {
    let project = existing(&state, &id).await?;
    state
        .store
        .accept_assumption(project, &iid, parse_body(body)?.content)
        .await?;
    Ok(Json(state.store.requirement_workspace(project).await?))
}
pub async fn baseline(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<EngineeringRequirement>>, ApiError> {
    let project = existing(&state, &id).await?;
    let workspace = state.store.requirement_workspace(project).await?;
    Ok(Json(
        workspace
            .requirements
            .into_iter()
            .filter(|r| r.review_status == ReviewStatus::Approved)
            .collect(),
    ))
}
