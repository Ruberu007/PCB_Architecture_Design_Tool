use super::*;
use ai_providers::StructuredRequest;
pub async fn generate(s: &AppState, p: Uuid) -> Result<String, ApiError> {
    let _permit = s.analysis_slots.clone().try_acquire_owned().map_err(|_| {
        ApiError(
            axum::http::StatusCode::TOO_MANY_REQUESTS,
            "AI_BUSY",
            "An analysis is already running".into(),
        )
    })?;
    let (provider, name, model) = {
        let active = s.ai.read().await;
        let a = active.as_ref().ok_or_else(|| {
            ApiError::bad_request("Configure an AI provider with structured-output support")
        })?;
        (
            a.provider.clone(),
            store::token(a.config.provider),
            a.config.model.clone(),
        )
    };
    let w = FunctionalBlockService::workspace(&s.store, p).await?;
    let selected = FunctionalBlockService::current(&w)?;
    let schema: Value = serde_json::from_str(include_str!(
        "../../../domain/schema/functional-decomposition-v1.json"
    ))
    .expect("checked schema");
    let mut feedback: Option<String> = None;
    loop {
        let prompt=json!({"task":"Decompose the selected architecture into justified functional concepts, not components. Use temporary unique keys for proposed blocks; references may use these keys or existing BLOCK IDs. Use only supplied approved requirements and evidence. All electrical interface parameter values must be null. Do not approve, select parts or change selected architecture.","selected_architecture":selected.baseline,"approved_requirements":w.approved_requirements,"approved_evidence":w.evidence,"existing_blocks":w.blocks,"existing_dependencies":w.dependencies,"existing_interfaces":w.interfaces,"previous_answer_was_refused_because":feedback}).to_string();
        if prompt.len() > 96_000 {
            return Err(ApiError::bad_request(
                "Functional AI context exceeds 96,000 bytes; reduce scope",
            ));
        }
        let response = tokio::time::timeout(
            ai_providers::STRUCTURED_TIMEOUT,
            provider.structured(StructuredRequest {
                system_prompt: include_str!("../prompts/functional-v1.txt"),
                prompt: &prompt,
                schema: &schema,
            }),
        )
        .await
        .map_err(|_| {
            ApiError(
                axum::http::StatusCode::GATEWAY_TIMEOUT,
                "FUNCTIONAL_AI_TIMEOUT",
                "Functional decomposition timed out; nothing was saved".into(),
            )
        })??;
        match save(s, p, &w, &schema, &response.text, &name, &model).await {
            // One more try, and the AI is told what was wrong with its first answer.
            Err(e) if e.1 == INVALID && feedback.is_none() => feedback = Some(e.2),
            result => return result,
        }
    }
}
const INVALID: &str = "INVALID_FUNCTIONAL_DECOMPOSITION";
fn invalid(why: &str) -> ApiError {
    ApiError(
        axum::http::StatusCode::BAD_GATEWAY,
        INVALID,
        format!("The AI answer was refused: {why}. Nothing was saved"),
    )
}
async fn save(
    s: &AppState,
    p: Uuid,
    w: &FunctionalWorkspace,
    schema: &Value,
    text: &str,
    name: &str,
    model: &str,
) -> Result<String, ApiError> {
    let value: Value = serde_json::from_str(text).map_err(|_| invalid("it is not valid JSON"))?;
    if !crate::requirements::schema::valid(&value, schema) {
        return Err(invalid("it does not follow the required format"));
    }
    let result: Decomposition = serde_json::from_value(value)
        .map_err(|_| invalid("it does not follow the required format"))?;
    FunctionalDecompositionService::persist(
        &s.store,
        p,
        w,
        result,
        Origin::AiSuggested,
        Some(name.into()),
        Some(model.into()),
    )
    .await
    .map_err(|e| {
        if e.0 == axum::http::StatusCode::BAD_REQUEST {
            invalid(&e.2)
        } else {
            e
        }
    })
}
