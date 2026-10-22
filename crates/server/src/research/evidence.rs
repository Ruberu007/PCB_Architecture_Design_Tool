//! Dedicated provider-neutral evidence contract. No source text can assign trust or review status.
use crate::error::ApiError;
use ai_providers::{AiProvider, StructuredRequest};
use pcb_domain::research::{DocumentChunk, EvidenceExtraction};
use serde_json::Value;
pub const PROMPT_VERSION: &str = "evidence-v1";
pub const SYSTEM_PROMPT: &str = include_str!("../prompts/evidence-v1.txt");
pub const EXTRACTION_SCHEMA: &str =
    include_str!("../../../domain/schema/evidence-extraction-v1.json");
pub struct EvidenceExtractionService;
impl EvidenceExtractionService {
    pub async fn extract(
        provider: &dyn AiProvider,
        prompt: &str,
        requirements: &[String],
        chunks: &[DocumentChunk],
    ) -> Result<EvidenceExtraction, ApiError> {
        if prompt.len() > 64_000 {
            return Err(ApiError::bad_request(
                "Evidence context exceeds the prompt budget",
            ));
        }
        let schema: Value =
            serde_json::from_str(EXTRACTION_SCHEMA).expect("checked evidence schema");
        let response = provider
            .structured(StructuredRequest {
                system_prompt: SYSTEM_PROMPT,
                prompt,
                schema: &schema,
            })
            .await?;
        let invalid = || {
            ApiError(axum::http::StatusCode::BAD_GATEWAY,"INVALID_EVIDENCE","Provider evidence failed schema or quotation grounding checks. No candidates were saved.".into())
        };
        let value: Value = serde_json::from_str(&response.text).map_err(|_| invalid())?;
        if !crate::requirements::schema::valid(&value, &schema) {
            return Err(invalid());
        }
        let result: EvidenceExtraction = serde_json::from_value(value).map_err(|_| invalid())?;
        result
            .validate(requirements, chunks)
            .map_err(|_| invalid())?;
        Ok(result)
    }
}
