//! Disposable approved planning fixtures for real document import. No part is preselected or fabricated.
#[path = "milestone6_smoke.rs"]
#[allow(dead_code)]
mod prerequisite;
use ai_providers::{
    AiProvider, AiResponse, ConnectionTest, ProviderConfig, ProviderError, ProviderKind,
    StructuredRequest,
};
use async_trait::async_trait;
use pcb_server::{
    AppState, app,
    power::{self, service},
    store::ProjectStore,
};
use serde_json::{Value, json};
use std::sync::Arc;
use uuid::Uuid;
struct LocalEvidenceOnlyAi;
#[async_trait]
impl AiProvider for LocalEvidenceOnlyAi {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Ok(ConnectionTest {
            connected: true,
            message: "Local software-validation provider; no paid calls",
        })
    }
    async fn structured(&self, r: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        let p: Value =
            serde_json::from_str(r.prompt).map_err(|_| ProviderError::InvalidResponse)?;
        let result = if r.schema["properties"].get("components").is_some() {
            let known = &p["requested_exact_part"];
            let mpn = known["manufacturer_part_number"].as_str().unwrap_or("");
            let chunk = p["chunks"].as_array().and_then(|v| {
                v.iter().find(|c| {
                    pcb_domain::components::contains_mpn(c["text"].as_str().unwrap_or(""), mpn)
                })
            });
            if let Some(chunk) = chunk.filter(|_| !mpn.is_empty()) {
                json!({"components":[{"component":{"manufacturer":known["manufacturer"],"manufacturer_part_number":known["manufacturer_part_number"],"description":"Real requested identity; no electrical parameters inferred by this local test provider","category":known["category"],"package":null,"mounting_type":null,"product_url":null,"datasheet_url":null},"chunk_index":chunk["index"],"excerpt":chunk["text"],"parameters":[]}]})
            } else {
                json!({"components":[]})
            }
        } else {
            json!({"functional_block_id":p["functional_block_id"],"recommended_component_ids":[],"rationale":"Local evidence-only test provider: no positive recommendation while critical compatibility and exact operating conditions remain unverified","strengths":[],"weaknesses":[],"risks":["Planning fixtures are synthetic; real component suitability requires additional reviewed evidence"],"missing_information":["Complete current, logic-level, mechanical and scenario characterization"],"evidence_ids":[]})
        };
        Ok(AiResponse {
            text: result.to_string(),
            verification_state: pcb_domain::VerificationState::Unverified,
        })
    }
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = format!("/private/tmp/pcb-m7-smoke-{}.db", Uuid::new_v4());
    let store = ProjectStore::connect(&format!("sqlite://{path}")).await?;
    let a = prerequisite::seed(
        &store,
        "Wearable LTE GNSS Panic Button",
        &[
            "MCU",
            "LTE Cat-1 bis",
            "GNSS receiver",
            "BLE",
            "Battery charger",
            "Power regulator",
            "Battery",
        ],
        prerequisite::inputs::wearable(),
    )
    .await?;
    let b = prerequisite::seed(
        &store,
        "High-Speed DAQ",
        &[
            "FPGA core",
            "FPGA auxiliary",
            "FPGA IO",
            "Multichannel ADC analog",
            "ADC digital",
            "3.3 V peripherals",
            "5 V peripherals",
            "Clock generator",
            "Ethernet",
            "CAN",
            "GNSS",
            "Storage",
        ],
        prerequisite::inputs::daq(),
    )
    .await?;
    for p in [a, b] {
        service::calculate(&store, p, true).await.map_err(|e| e.2)?;
        let w = service::workspace(&store, p).await.map_err(|e| e.2)?;
        service::approve(&store,p,power::Approval{expected_fingerprint:w.fingerprint,rationale:"SYNTHETIC prerequisite planning baseline for component software tests; acknowledges unresolved electrical questions".into(),acknowledged:true}).await.map_err(|e|e.2)?;
    }
    println!(
        "SYNTHETIC PLANNING ONLY database={path}\nwearable={a}\ndaq={b}\nComponent documents must be genuinely fetched; none are seeded."
    );
    let state = AppState::with_provider(
        store,
        ProviderConfig {
            provider: ProviderKind::OpenAiCompatible,
            base_url: "http://127.0.0.1:1/v1".into(),
            model: "LOCAL-EVIDENCE-ONLY-TEST".into(),
            structured_output: Default::default(),
            api_mode: Default::default(),
            request_timeout_seconds: 180,
            test_max_output_tokens: 4096,
        },
        Arc::new(LocalEvidenceOnlyAi),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3137").await?;
    axum::serve(listener, app(state)).await?;
    Ok(())
}
