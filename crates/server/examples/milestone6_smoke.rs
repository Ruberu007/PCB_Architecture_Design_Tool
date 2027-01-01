//! Disposable wearable + DAQ browser fixture. No manufacturer values or paid AI requests.
#[path = "../../domain/tests/support/power_fixture.rs"]
#[allow(dead_code)]
pub(crate) mod inputs;
use ai_providers::{
    AiProvider, AiResponse, ConnectionTest, ProviderConfig, ProviderError, ProviderKind,
    StructuredRequest,
};
use async_trait::async_trait;
use pcb_domain::{
    CreateProject, Project, VerificationState,
    comparison::*,
    functional::{BlockInput, Review},
    power::Record,
    requirements::{RequirementContent, ReviewStatus},
};
use pcb_server::{
    AppState, app,
    comparison::service::{
        ArchitectureSelectionService, ArchitectureService, ComparisonService, SelectionInput,
    },
    functional::service::{
        ApprovalInput, FunctionalBaselineService, FunctionalBlockService,
        FunctionalValidationService,
    },
    power::{self, service},
    store::ProjectStore,
};
use serde_json::{Value, json};
use std::sync::Arc;
use uuid::Uuid;
struct SyntheticAi;
#[async_trait]
impl AiProvider for SyntheticAi {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn structured(&self, _: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        let mut t: Value =
            serde_json::from_str(include_str!("../../domain/schema/power-templates.json")).unwrap();
        t["SOURCE"]["name"] = json!("SYNTHETIC proposed backup source — values UNKNOWN");
        Ok(AiResponse{text:json!({"records":[{"key":"proposed_backup","entity":{"kind":"SOURCE","input":t["SOURCE"]}}]}).to_string(),verification_state:VerificationState::Unverified})
    }
}
pub(crate) async fn seed(
    store: &ProjectStore,
    name: &str,
    blocks: &[&str],
    records: Vec<Record>,
) -> Result<Uuid, String> {
    let project=Project::new(CreateProject{name:format!("{name} — SYNTHETIC SOFTWARE TEST"),description:"Disposable fixture. All electrical values are explicit software assumptions, not manufacturer specifications or physical sign-off.".into(),natural_language_requirements:format!("Synthetic planning fixture: {}",blocks.join(", "))}).map_err(|e|e.0.to_string())?;
    let p = project.id;
    store.insert(&project).await.map_err(|e| e.to_string())?;
    let req:RequirementContent=serde_json::from_value(json!({"category":"POWER","title":"Power distribution planning","description":"Synthetic test requirement to allocate conceptual power domains","requirement_type":"TEXT","target":null,"unit":null,"minimum":null,"maximum":null,"tolerance":null,"priority":"MANDATORY"})).map_err(|e|e.to_string())?;
    let req = store.create_requirement(p, req).await.map_err(|e| e.2)?;
    store
        .review_requirement(p, &req, 1, ReviewStatus::Approved)
        .await
        .map_err(|e| e.2)?;
    let input:ArchitectureInput=serde_json::from_value(json!({"name":"Synthetic conceptual architecture","description":"Software planning fixture with no component selection","architecture_type":"ENGINEER_DEFINED","reference_ids":[],"capabilities":[{"kind":"POWER","name":"Power distribution","description":"Explicit test concept","requirement_ids":[req],"evidence_ids":[],"assumptions":[],"limitations":[]}],"assumptions":["All integration requires independent verification"],"limitations":[]})).map_err(|e|e.to_string())?;
    let a = ArchitectureService::create(store, p, input.clone(), SystemOrigin::EngineerCreated)
        .await
        .map_err(|e| e.2)?;
    let mut b = input;
    b.name = "Synthetic alternate concept".into();
    let b = ArchitectureService::create(store, p, b, SystemOrigin::EngineerCreated)
        .await
        .map_err(|e| e.2)?;
    let comparison =
        ComparisonService::create(store, p, "Synthetic explicit selection", &[a.clone(), b])
            .await
            .map_err(|e| e.2)?;
    let evaluation = ComparisonService::evaluate(store, p, &comparison)
        .await
        .map_err(|e| e.2)?;
    let c = ArchitectureService::context(store, p)
        .await
        .map_err(|e| e.2)?;
    ArchitectureSelectionService::select(
        store,
        p,
        &a,
        &SelectionInput {
            comparison_id: comparison,
            evaluation_id: evaluation,
            expected_fingerprint: c.workspace.fingerprint,
            rationale: "Synthetic software fixture approval only; no actual engineering sign-off"
                .into(),
            acknowledged: true,
            known_risks: vec!["No manufacturer evidence".into()],
            unverified_requirements: vec![],
        },
    )
    .await
    .map_err(|e| e.2)?;
    for name in blocks {
        let block:BlockInput=serde_json::from_value(json!({"name":name,"description":"Synthetic functional concept; no selected part","category":"OTHER","roles":["PRIMARY_FUNCTION"],"necessity":"REQUIRED","integration":"UNDECIDED","integrated_into":null,"parent_block_id":null,"reason":"Explicit synthetic test architecture requirement","requirement_ids":[req],"evidence_ids":[],"capability_ids":[],"assumptions":["Implementation unverified"],"limitations":[]})).map_err(|e|e.to_string())?;
        let id = FunctionalBlockService::save(store, p, &block, None)
            .await
            .map_err(|e| e.2)?;
        FunctionalBlockService::review(store, p, &id, 1, Review::Approved)
            .await
            .map_err(|e| e.2)?;
    }
    FunctionalValidationService::validate(store, p)
        .await
        .map_err(|e| e.2)?;
    let w = FunctionalBlockService::workspace(store, p)
        .await
        .map_err(|e| e.2)?;
    FunctionalBaselineService::approve(store,p,&ApprovalInput{expected_fingerprint:w.fingerprint,rationale:"Synthetic test planning baseline; acknowledges missing allocations and all unverified capabilities".into(),acknowledged:true}).await.map_err(|e|e.2)?;
    service::create(
        store,
        p,
        power::Create {
            name: format!("{name} synthetic power architecture"),
            description: "Explicit test values only".into(),
            warning_margin_percent: 20.,
        },
    )
    .await
    .map_err(|e| e.2)?;
    for r in records {
        let id = service::save(
            store,
            p,
            power::Save {
                entity: r.entity,
                expected_revision: None,
                rationale: "Explicit synthetic software fixture assumption".into(),
            },
            None,
        )
        .await
        .map_err(|e| e.2)?;
        assert_eq!(id, r.id);
        service::review(
            store,
            p,
            &id,
            power::ReviewInput {
                status: pcb_domain::power::Review::Approved,
                expected_revision: 1,
                rationale: "Synthetic test review only; not verified electrical data".into(),
            },
        )
        .await
        .map_err(|e| e.2)?;
    }
    service::calculate(store, p, false).await.map_err(|e| e.2)?;
    Ok(p)
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = format!("/private/tmp/pcb-m6-smoke-{}.db", Uuid::new_v4());
    let store = ProjectStore::connect(&format!("sqlite://{path}")).await?;
    let wearable = seed(
        &store,
        "Wearable LTE GNSS Panic Button",
        &[
            "MCU",
            "LTE modem",
            "GNSS",
            "BLE",
            "Battery",
            "Charger",
            "Power regulation",
        ],
        inputs::wearable(),
    )
    .await?;
    let daq = seed(
        &store,
        "High-Speed DAQ",
        &[
            "FPGA core",
            "FPGA auxiliary",
            "FPGA IO",
            "ADC analog",
            "ADC digital",
            "3.3 V peripheral",
            "5 V peripheral",
            "Clock generator",
            "Ethernet",
            "CAN",
            "GNSS",
            "Storage",
            "Digital inputs",
            "Analog inputs",
        ],
        inputs::daq(),
    )
    .await?;
    println!("SYNTHETIC TEST ONLY database={path}\nwearable={wearable}\ndaq={daq}");
    let state = AppState::with_provider(
        store,
        ProviderConfig {
            provider: ProviderKind::OpenAiCompatible,
            base_url: "http://127.0.0.1:1/v1".into(),
            model: "SYNTHETIC-M6-MOCK".into(),
            structured_output: Default::default(),
            api_mode: Default::default(),
            request_timeout_seconds: 180,
            test_max_output_tokens: 4096,
        },
        Arc::new(SyntheticAi),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3137").await?;
    axum::serve(listener, app(state)).await?;
    Ok(())
}
