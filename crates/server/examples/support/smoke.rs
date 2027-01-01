//! Explicit, disposable software-validation fixture. Never manufacturer evidence or a real design.
//! Run: cargo run -p pcb-server --example milestone4_smoke
use ai_providers::{
    AiProvider, AiResponse, ConnectionTest, ProviderConfig, ProviderError, ProviderKind,
    StructuredRequest,
};
use async_trait::async_trait;
use pcb_domain::{CreateProject, Project, VerificationState, requirements::*, research::*};
use pcb_server::{
    AppState, app,
    research::{
        ExtractionContext,
        documents::{FetchedDocument, ParsedDocument},
        policy::TrustedSourceRegistry,
        search::SearchResult,
    },
    store::ProjectStore,
};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::sync::Arc;
struct LocalMock(bool);
#[async_trait]
impl AiProvider for LocalMock {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Ok(ConnectionTest {
            connected: true,
            message: "Local synthetic software-validation provider; no paid requests",
        })
    }
    async fn structured(&self, r: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        let p: serde_json::Value =
            serde_json::from_str(r.prompt).map_err(|_| ProviderError::InvalidResponse)?;
        let output = if self.0 && r.schema["properties"].get("blocks").is_some() {
            let block = |key: &str,
                         name: &str,
                         category: &str,
                         requirements: Vec<&str>,
                         parent: Option<&str>,
                         necessity: &str| json!({"key":key,"input":{"name":name,"description":"SYNTHETIC functional concept; no IC selected","category":category,"roles":[if parent.is_some(){"SUPPORTING_FUNCTION"}else{"PRIMARY_FUNCTION"}],"necessity":necessity,"integration":"UNDECIDED","integrated_into":null,"parent_block_id":parent,"reason":"Synthetic selected architecture and approved functional requirement; investigate implementation","requirement_ids":requirements,"evidence_ids":[],"capability_ids":[],"assumptions":["Electrical implementation, support integration and parameters remain UNKNOWN"],"limitations":[]}});
            let mut result = json!({"blocks":[block("host","Main Processing","PROCESSING",vec![],None,"CONDITIONALLY_REQUIRED"),block("cell","Cellular Communication","CELLULAR",vec!["REQ-001"],None,"REQUIRED"),block("gnss","GNSS Positioning","GNSS",vec!["REQ-003"],None,"REQUIRED"),block("ble","BLE Communication","BLE",vec!["REQ-004"],None,"REQUIRED"),block("battery","Battery Subsystem","BATTERY",vec!["REQ-005"],None,"REQUIRED"),block("sim","Subscriber identity investigation","INTERFACE",vec!["REQ-001"],Some("cell"),"CONDITIONALLY_REQUIRED")],"dependencies":[{"source_block_id":"cell","target_block_id":"host","dependency_type":"COMMUNICATES_WITH","necessity":"CONDITIONALLY_REQUIRED","reason":"Investigate functional host exchange; interface undecided","evidence_ids":[]}],"interfaces":[{"source_block_id":"host","target_block_id":"cell","interface_type":"OTHER","direction":"UNSPECIFIED","description":"Selected conceptual architecture implies host interaction; electrical implementation unknown","parameters":[{"name":"Logic level","value":null,"unit":"V","evidence_ids":[]}],"evidence_ids":[],"assumptions":["Protocol and electrical compatibility require investigation"]}],"requirement_allocations":[],"missing_capabilities":["USB-C charging and runtime allocation remain missing in this synthetic initial proposal"],"assumptions":["Generated functions require explicit engineer review"],"risks":["Runtime, regulatory and RF coexistence not verified"]});
            if let Some(cap) = p["selected_architecture"]["capabilities"]
                .as_array()
                .and_then(|caps| caps.iter().find(|c| c["kind"] == "PROCESSING"))
            {
                result["blocks"][0]["input"]["capability_ids"] = json!([cap["id"]]);
            }
            result
        } else if r.schema["properties"].get("architecture_type").is_some() {
            let id = p["context"]["approved_requirements"][0]["id"].clone();
            json!({"name":"[SYNTHETIC] AI conceptual alternative","description":"Software test proposal; no real engineering validation","architecture_type":"CUSTOM_PROPOSED","reference_ids":[],"capabilities":[{"kind":"CELLULAR","name":"Conceptual cellular capability","description":"Unverified conceptual capability","requirement_ids":[id],"evidence_ids":[],"assumptions":[],"limitations":["No supporting manufacturer evidence"]}],"assumptions":["Integration requires investigation"],"limitations":["Synthetic test only"]})
        } else {
            json!({"outcome":"INSUFFICIENT_EVIDENCE","recommended_architecture_ids":[],"rationale":"Synthetic test: USA cellular approval, battery runtime and full integration remain unknown. Investigate before selecting for implementation.","strengths":[],"weaknesses":["Available test evidence cannot establish runtime or regulatory compliance"],"risks":["Unverified RF coexistence and peak-current integration"],"unresolved_questions":["Measure the runtime and startup current profile"],"evidence_ids":[],"confidence":"LOW"})
        };
        Ok(AiResponse {
            text: output.to_string(),
            verification_state: VerificationState::Unverified,
        })
    }
}
pub async fn run(milestone5: bool) -> Result<(), Box<dyn std::error::Error>> {
    let path = format!(
        "/private/tmp/pcb-m{}-smoke-{}.db",
        if milestone5 { 5 } else { 4 },
        uuid::Uuid::new_v4()
    );
    let store = ProjectStore::connect(&format!("sqlite://{path}")).await?;
    let project=Project::new(CreateProject{name:"Wearable Panic Button — SYNTHETIC TEST".into(),description:"Disposable software-validation fixture. Sources, patterns and AI are synthetic; not real manufacturer proof or component choices.".into(),natural_language_requirements:"LTE Cat-1 bis, USA cellular operation, GNSS, BLE, rechargeable Li-Po, USB-C charging, runtime >=72 hours".into()})?;
    store.insert(&project).await?;
    for (category, title) in [
        (RequirementCategory::Cellular, "LTE Cat-1 bis"),
        (RequirementCategory::Regulatory, "USA cellular operation"),
        (RequirementCategory::Gnss, "GNSS positioning"),
        (RequirementCategory::Ble, "BLE capability"),
        (RequirementCategory::Battery, "Rechargeable Li-Po"),
        (RequirementCategory::Charging, "USB-C charging"),
        (RequirementCategory::Battery, "Battery runtime >=72 hours"),
    ] {
        let value = json!({"category":category,"title":title,"description":format!("Synthetic test requirement: {title}"),"requirement_type":"TEXT","target":null,"unit":null,"tolerance":null,"minimum":null,"maximum":null,"priority":"MANDATORY"});
        let content: RequirementContent = serde_json::from_value(value)?;
        let id = store
            .create_requirement(project.id, content)
            .await
            .map_err(|e| e.2)?;
        store
            .review_requirement(project.id, &id, 1, ReviewStatus::Approved)
            .await
            .map_err(|e| e.2)?;
    }
    let requirements = store
        .requirement_workspace(project.id)
        .await
        .map_err(|e| e.2)?
        .requirements;
    let session = store
        .begin_research(project.id, &requirements, "SYNTHETIC_TEST", None, None)
        .await
        .map_err(|e| e.2)?;
    let registry = TrustedSourceRegistry::from_toml(
        "[[sources]]\npublisher='SYNTHETIC SOFTWARE TEST ONLY'\nmanufacturer='NOT A REAL MANUFACTURER'\ndomains=['example.com']\ntier='TIER_1_MANUFACTURER'\n",
    )?;
    for (index, title, requirement_id) in [
        (0, "Cellular pattern", "REQ-001"),
        (1, "GNSS pattern", "REQ-003"),
        (2, "BLE pattern", "REQ-004"),
        (3, "Charging pattern", "REQ-006"),
    ] {
        let text = format!(
            "SYNTHETIC SOFTWARE TEST ONLY. {title} describes a conceptual subsystem. An alternate fixture configuration omits this capability. This is not actual manufacturer evidence."
        );
        let found = SearchResult {
            title: format!("[SYNTHETIC] {title} reference design"),
            url: format!("https://example.com/synthetic/{index}"),
        };
        let (id, _) = store
            .register_source(project.id, &session, &found, &registry, &requirements)
            .await
            .map_err(|e| e.2)?;
        let locator = EvidenceLocator {
            page: Some(1),
            ..Default::default()
        };
        let doc = FetchedDocument {
            canonical_url: found.url,
            mime: "text/html".into(),
            bytes: text.as_bytes().to_vec(),
        };
        let parsed = ParsedDocument {
            title: Some(found.title),
            document_number: Some("SYNTHETIC-NOT-MANUFACTURER-PROOF".into()),
            document_revision: None,
            publication_date: None,
            chunks: vec![DocumentChunk {
                index: 0,
                text: text.clone(),
                locator: locator.clone(),
            }],
        };
        let hash = format!("{:x}", Sha256::digest(&doc.bytes));
        store
            .save_document(project.id, &id, &doc, &parsed, &hash, &registry)
            .await
            .map_err(|e| e.2)?;
        let source = store
            .research_workspace(project.id)
            .await
            .map_err(|e| e.2)?
            .sources
            .into_iter()
            .find(|s| s.id == id)
            .unwrap();
        let mut evidence = vec![EvidenceCandidate {
            requirement_ids: vec![requirement_id.into()],
            chunk_index: 0,
            claim: format!("[SYNTHETIC] {title} supports the test requirement"),
            claim_type: ClaimType::Architecture,
            support_level: SupportLevel::Supports,
            extracted_value: None,
            unit: None,
            evidence_text: text.clone(),
            locator: locator.clone(),
            confidence: Confidence::Low,
        }];
        if index == 0 {
            let mut contrary = evidence[0].clone();
            contrary.support_level = SupportLevel::Contradicts;
            contrary.claim = "[SYNTHETIC] Alternate cellular configuration omits LTE".into();
            evidence.push(contrary);
        }
        let extraction = EvidenceExtraction {
            evidence_candidates: evidence,
            architectures: vec![ArchitectureCandidate {
                name: format!("[SYNTHETIC] {title}"),
                description: "Software fixture pattern, not a manufacturer design".into(),
                architecture_type: ArchitectureType::ManufacturerReferenceDesign,
                evidence_indices: vec![0],
                functional_blocks: vec![],
                confidence: Confidence::Low,
            }],
            unsupported: vec![],
            conflicts: vec![],
            notes: "Synthetic software fixture only".into(),
        };
        store
            .save_extraction(
                project.id,
                &source,
                &requirements,
                ExtractionContext {
                    fingerprint: &format!("synthetic-{index}"),
                    provider: "LOCAL_MOCK",
                    model: "SOFTWARE_TEST",
                },
                &extraction,
            )
            .await
            .map_err(|e| e.2)?;
    }
    store
        .research_status(project.id, &session, ResearchStatus::ReviewRequired, None)
        .await
        .map_err(|e| e.2)?;
    let w = store
        .research_workspace(project.id)
        .await
        .map_err(|e| e.2)?;
    for s in &w.sources {
        store
            .research_review(project.id, "source", &s.id, s.revision, "APPROVED", None)
            .await
            .map_err(|e| e.2)?;
    }
    for e in &w.evidence {
        store
            .research_review(project.id, "evidence", &e.id, e.revision, "APPROVED", None)
            .await
            .map_err(|e| e.2)?;
    }
    for a in &w.architectures {
        store
            .research_review(
                project.id,
                "architecture",
                &a.id,
                a.revision,
                "ENGINEER_APPROVED",
                None,
            )
            .await
            .map_err(|e| e.2)?;
    }
    if milestone5 {
        use pcb_domain::comparison::{CapabilityInput, CapabilityKind, SystemOrigin};
        use pcb_server::comparison::service::{
            ArchitectureSelectionService, ArchitectureService, ComparisonService, SelectionInput,
        };
        let context = ArchitectureService::context(&store, project.id)
            .await
            .map_err(|e| e.2)?;
        let mut input = ArchitectureService::from_references(
            &[
                "ARCH-001".into(),
                "ARCH-002".into(),
                "ARCH-003".into(),
                "ARCH-004".into(),
            ],
            "[SYNTHETIC] External MCU + cellular + GNSS + BLE concept".into(),
            &context,
        )
        .map_err(|e| e.2)?;
        input.capabilities.push(CapabilityInput {
            kind: CapabilityKind::Processing,
            name: "Conceptual main processing".into(),
            description: "Explicit synthetic planning capability, not a selected component".into(),
            requirement_ids: vec![],
            evidence_ids: vec![],
            assumptions: vec!["Implementation unverified".into()],
            limitations: vec![],
        });
        let a = ArchitectureService::create(
            &store,
            project.id,
            input.clone(),
            SystemOrigin::EngineerCreated,
        )
        .await
        .map_err(|e| e.2)?;
        input.name = "[SYNTHETIC] Alternate conceptual candidate".into();
        let b =
            ArchitectureService::create(&store, project.id, input, SystemOrigin::EngineerCreated)
                .await
                .map_err(|e| e.2)?;
        let cmp = ComparisonService::create(
            &store,
            project.id,
            "Synthetic prerequisite comparison",
            &[a.clone(), b],
        )
        .await
        .map_err(|e| e.2)?;
        let eval = ComparisonService::evaluate(&store, project.id, &cmp)
            .await
            .map_err(|e| e.2)?;
        let context = ArchitectureService::context(&store, project.id)
            .await
            .map_err(|e| e.2)?;
        ArchitectureSelectionService::select(&store,project.id,&a,&SelectionInput{comparison_id:cmp,evaluation_id:eval,expected_fingerprint:context.workspace.fingerprint,rationale:"SYNTHETIC FIXTURE ONLY: seeded explicit planning decision to test functional architecture, not actual engineer sign-off".into(),acknowledged:true,known_risks:vec!["All product integration unverified".into()],unverified_requirements:vec![]}).await.map_err(|e|e.2)?;
    }
    let state = AppState::with_provider(
        store,
        ProviderConfig {
            provider: ProviderKind::OpenAiCompatible,
            base_url: "http://127.0.0.1:1/v1".into(),
            model: "SYNTHETIC-LOCAL-MOCK".into(),
            structured_output: Default::default(),
            api_mode: Default::default(),
            request_timeout_seconds: 180,
            test_max_output_tokens: 4096,
        },
        Arc::new(LocalMock(milestone5)),
    );
    println!(
        "SYNTHETIC TEST ONLY — database {path}; project {}",
        project.id
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3137").await?;
    axum::serve(listener, app(state)).await?;
    Ok(())
}
