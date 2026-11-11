#[path = "support/research_fixture.rs"]
#[allow(dead_code)]
mod support;
use support::*;
use uuid::Uuid;
struct FunctionalAi(Arc<AtomicUsize>);
fn block(name: &str) -> Value {
    json!({"name":name,"description":"Functional concept; no IC selected","category":"GNSS","roles":["PRIMARY_FUNCTION"],"necessity":"REQUIRED","integration":"UNDECIDED","integrated_into":null,"parent_block_id":null,"reason":"Approved GNSS requirement and explicit engineer allocation","requirement_ids":["REQ-001"],"evidence_ids":["EVID-001"],"capability_ids":[],"assumptions":["Antenna and electrical compatibility need review"],"limitations":[]})
}
fn decomposition() -> Value {
    json!({"blocks":[{"key":"gnss","input":block("AI GNSS function")},{"key":"host","input":{ "name":"Host communication","description":"Conditional functional host interface","category":"INTERFACE","roles":["SUPPORTING_FUNCTION","INTERFACE_FUNCTION"],"necessity":"CONDITIONALLY_REQUIRED","integration":"INTEGRATED","integrated_into":"gnss","parent_block_id":"gnss","reason":"Investigate host exchange for GNSS; not an external IC assumption","requirement_ids":["REQ-001"],"evidence_ids":[],"capability_ids":[],"assumptions":["Interface standard unknown"],"limitations":[]}}],"dependencies":[{"source_block_id":"gnss","target_block_id":"host","dependency_type":"COMMUNICATES_WITH","necessity":"CONDITIONALLY_REQUIRED","reason":"Conceptual host communication","evidence_ids":[]}],"interfaces":[{"source_block_id":"gnss","target_block_id":"host","interface_type":"OTHER","direction":"UNSPECIFIED","description":"Interface remains to be identified","parameters":[{"name":"Logic level","value":null,"unit":null,"evidence_ids":[]}],"evidence_ids":[],"assumptions":["Electrical specification unknown"]}],"requirement_allocations":[],"missing_capabilities":["Investigate RF and supply support"],"assumptions":["Synthetic AI output requires review"],"risks":["Integration has not been verified"]})
}
#[async_trait]
impl AiProvider for FunctionalAi {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn structured(&self, _: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        let mut result = decomposition();
        match self.0.load(Ordering::SeqCst) {
            1 => result["blocks"][0]["input"]["requirement_ids"] = json!(["REQ-999"]),
            2 => result["blocks"][0]["input"]["evidence_ids"] = json!(["EVID-999"]),
            3 => result["dependencies"][0]["target_block_id"] = json!("invented"),
            4 => {
                return Ok(AiResponse {
                    text: "{".into(),
                    verification_state: VerificationState::Unverified,
                });
            }
            5 => return Err(ProviderError::Timeout),
            6 => return Err(ProviderError::Authentication),
            7 => result["blocks"] = json!([]),
            8 => result["blocks"][0]["input"]["status"] = json!("APPROVED"),
            9 => result["interfaces"][0]["parameters"][0]["value"] = json!("3.3"),
            10 => result["blocks"][0]["key"] = json!("BLOCK-001"),
            11 => result["blocks"][1]["input"]["parent_block_id"] = json!("host"),
            _ => {}
        }
        Ok(AiResponse {
            text: result.to_string(),
            verification_state: VerificationState::Unverified,
        })
    }
}
async fn selected_fixture() -> (Fixture, Arc<AtomicUsize>) {
    selected_at("sqlite::memory:").await
}
async fn selected_at(url: &str) -> (Fixture, Arc<AtomicUsize>) {
    let mut f = fixture_at(url).await;
    let a = create(&f, "A", json!(["EVID-001"])).await;
    let b = create(&f, "B", json!([])).await;
    let cmp = comparison(&f, &[a.clone(), b]).await;
    let (status, evaluation) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/comparisons/{cmp}/evaluate", f.p),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let w = workspace(&f).await;
    let (status,out)=request(&f.app,"POST",&format!("/api/projects/{}/system-architectures/{a}/select",f.p),json!({"comparison_id":cmp,"evaluation_id":evaluation["evaluation_id"],"expected_fingerprint":w["workspace"]["fingerprint"],"rationale":"Explicit synthetic planning baseline; not verified","acknowledged":true,"known_risks":[],"unverified_requirements":[]})).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let mode = Arc::new(AtomicUsize::new(0));
    f.app = app(AppState::with_provider(
        f.store.clone(),
        ProviderConfig {
            provider: ProviderKind::OpenAiCompatible,
            base_url: "http://127.0.0.1:1/v1".into(),
            model: "FUNCTIONAL-TEST-MOCK".into(),
            structured_output: Default::default(),
            api_mode: Default::default(),
            request_timeout_seconds: 180,
            test_max_output_tokens: 4096,
        },
        Arc::new(FunctionalAi(mode.clone())),
    ));
    (f, mode)
}
async fn call(f: &Fixture, method: &str, path: &str, body: Value) -> (StatusCode, Value) {
    request(
        &f.app,
        method,
        &format!("/api/projects/{}/{}", f.p, path),
        body,
    )
    .await
}
async fn functional(f: &Fixture) -> Value {
    let (s, w) = call(f, "GET", "functional-workspace", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{w}");
    w
}
async fn add(f: &Fixture, name: &str) -> String {
    let (s, v) = call(f, "POST", "functional-blocks", block(name)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    v["id"].as_str().unwrap().into()
}
async fn review(f: &Fixture, id: &str, revision: i64, status: &str) {
    let (s, v) = call(
        f,
        "POST",
        &format!("functional-blocks/{id}/review"),
        json!({"expected_revision":revision,"status":status}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
}
#[tokio::test]
async fn block_lifecycle_provenance_ids_and_project_isolation() {
    let (f, _) = selected_fixture().await;
    let a = add(&f, "GNSS function").await;
    let b = add(&f, "Power allocation").await;
    assert_eq!((&*a, &*b), ("BLOCK-001", "BLOCK-002"));
    let w = functional(&f).await;
    assert_eq!(w["blocks"][0]["origin"], "ENGINEER_ADDED");
    assert_eq!(w["blocks"][0]["requirement_ids"], json!(["REQ-001"]));
    assert_eq!(w["blocks"][0]["evidence_ids"], json!(["EVID-001"]));
    review(&f, &a, 1, "APPROVED").await;
    let mut input = block("Edited GNSS intent");
    input["description"] =
        json!("Engineer changed description while preserving source and original suggestion");
    let (s, v) = call(
        &f,
        "PATCH",
        &format!("functional-blocks/{a}"),
        json!({"input":input,"expected_revision":2}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = functional(&f).await;
    assert_eq!(w["blocks"][0]["id"], a);
    assert_eq!(w["blocks"][0]["status"], "DRAFT");
    assert_eq!(w["blocks"][0]["original"]["name"], "GNSS function");
    let (s, h) = call(
        &f,
        "GET",
        &format!("functional-blocks/{a}/history"),
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(h.as_array().unwrap().len(), 2);
    let (s, v) = call(
        &f,
        "DELETE",
        &format!("functional-blocks/{b}"),
        json!({"expected_revision":1}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(add(&f, "New support").await, "BLOCK-003");
    let other = Project::new(CreateProject {
        name: "Isolated project".into(),
        description: "Other project".into(),
        natural_language_requirements: "Independent".into(),
    })
    .unwrap();
    f.store.insert(&other).await.unwrap();
    let (s, w) = request(
        &f.app,
        "GET",
        &format!("/api/projects/{}/functional-workspace", other.id),
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert!(w["blocks"].as_array().unwrap().is_empty());
    assert_eq!(
        request(
            &f.app,
            "GET",
            &format!("/api/projects/{}/functional-blocks/{a}", other.id),
            Value::Null
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&f, "POST", "functional-blocks", block("Edited GNSS intent"))
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    let mut invalid = block("Invalid provenance");
    invalid["evidence_ids"] = json!(["EVID-999"]);
    assert_eq!(
        call(&f, "POST", "functional-blocks", invalid).await.0,
        StatusCode::BAD_REQUEST
    );
    let mut invalid = block("Bad parent");
    invalid["parent_block_id"] = json!("BLOCK-999");
    assert_eq!(
        call(&f, "POST", "functional-blocks", invalid).await.0,
        StatusCode::BAD_REQUEST
    );
}
#[tokio::test]
async fn allocation_review_partial_many_to_many_and_missing_function_detection() {
    let (f, _) = selected_fixture().await;
    assert_eq!(
        functional(&f).await["allocation_matrix"][0]["status"],
        "NOT_ALLOCATED"
    );
    let a = add(&f, "GNSS receiver function").await;
    let b = add(&f, "GNSS host function").await;
    assert_eq!(
        functional(&f).await["allocation_matrix"][0]["status"],
        "NEEDS_REVIEW"
    );
    review(&f, &a, 1, "APPROVED").await;
    assert_eq!(
        functional(&f).await["allocation_matrix"][0]["status"],
        "ALLOCATED"
    );
    let(s,v)=call(&f,"PUT","functional-allocations",json!({"block_id":a,"requirement_id":"REQ-001","reason":"Only positioning data path allocated, RF remains unresolved","partial":true,"evidence_ids":["EVID-001"]})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    review(&f, &a, 3, "APPROVED").await;
    let w = functional(&f).await;
    assert_eq!(w["allocation_matrix"][0]["status"], "PARTIALLY_ALLOCATED");
    assert_eq!(
        w["allocation_matrix"][0]["block_ids"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    let mut renamed = block("Renamed partial GNSS function");
    renamed["description"] = json!("A wording edit does not expand functional responsibility");
    let (status, output) = call(
        &f,
        "PATCH",
        &format!("functional-blocks/{a}"),
        json!({"input":renamed,"expected_revision":4}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{output}");
    review(&f, &a, 5, "APPROVED").await;
    assert_eq!(
        functional(&f).await["allocation_matrix"][0]["status"],
        "PARTIALLY_ALLOCATED"
    );
    review(&f, &b, 1, "REJECTED").await;
    let w = functional(&f).await;
    assert!(
        w["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["category"] == "MISSING_ALLOCATION")
    );
    let req = block("Invalid requirement");
    let mut req = req;
    req["requirement_ids"] = json!(["REQ-999"]);
    assert_eq!(
        call(&f, "POST", "functional-blocks", req).await.0,
        StatusCode::BAD_REQUEST
    );
}
#[tokio::test]
async fn dependencies_interfaces_unknowns_cycles_and_review_are_persisted() {
    let (f, _) = selected_fixture().await;
    let a = add(&f, "GNSS").await;
    let b = add(&f, "Host").await;
    let dep = |source: &str, target: &str, kind: &str| json!({"source_block_id":source,"target_block_id":target,"dependency_type":kind,"necessity":"CONDITIONALLY_REQUIRED","reason":"Explicit functional relationship","evidence_ids":[]});
    let (s, d) = call(
        &f,
        "POST",
        "functional-dependencies",
        dep(&a, &b, "REQUIRES"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{d}");
    assert_eq!(
        call(
            &f,
            "POST",
            "functional-dependencies",
            dep(&b, &a, "REQUIRES")
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        call(
            &f,
            "POST",
            "functional-dependencies",
            dep(&a, &a, "REQUIRES")
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        call(
            &f,
            "POST",
            "functional-dependencies",
            dep(&a, "BLOCK-999", "REQUIRES")
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        call(
            &f,
            "POST",
            "functional-dependencies",
            dep(&a, &b, "REQUIRES")
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(
        call(
            &f,
            "POST",
            "functional-dependencies",
            dep(&a, &b, "COMMUNICATES_WITH")
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        call(
            &f,
            "POST",
            "functional-dependencies",
            dep(&b, &a, "COMMUNICATES_WITH")
        )
        .await
        .0,
        StatusCode::OK
    );
    let interface = json!({"source_block_id":a,"target_block_id":b,"interface_type":"UART","direction":"OUTPUT","description":"Conceptual serial path; specification unknown","parameters":[{"name":"Baud rate","value":null,"unit":"baud","evidence_ids":[]}],"evidence_ids":[],"assumptions":["Logic voltage remains unknown"]});
    let (s, i) = call(&f, "POST", "functional-interfaces", interface.clone()).await;
    assert_eq!(s, StatusCode::OK, "{i}");
    assert_eq!(
        call(&f, "POST", "functional-interfaces", interface).await.0,
        StatusCode::BAD_REQUEST
    );
    let w = functional(&f).await;
    assert!(w["interfaces"][0]["parameters"][0]["value"].is_null());
    assert!(
        w["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["category"] == "DIRECTION_CONFLICT")
    );
    let (s, v) = call(
        &f,
        "POST",
        &format!("functional-interfaces/{}/review", i["id"].as_str().unwrap()),
        json!({"expected_revision":1,"status":"APPROVED"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(functional(&f).await["interfaces"][0]["status"], "APPROVED");
}
#[tokio::test]
async fn ai_generation_is_atomic_strict_pending_and_cannot_set_specs_or_permanent_ids() {
    let (f, mode) = selected_fixture().await;
    let original = workspace(&f).await;
    for mode_value in 1..=11 {
        mode.store(mode_value, Ordering::SeqCst);
        let (s, v) = call(&f, "POST", "functional-blocks/generate", Value::Null).await;
        assert!(!s.is_success(), "mode {mode_value}: {v}");
        assert!(
            functional(&f).await["blocks"]
                .as_array()
                .unwrap()
                .is_empty()
        );
    }
    mode.store(0, Ordering::SeqCst);
    let (s, v) = call(&f, "POST", "functional-blocks/generate", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = functional(&f).await;
    assert_eq!(w["blocks"][0]["id"], "BLOCK-001");
    assert_eq!(w["blocks"][0]["origin"], "AI_SUGGESTED");
    assert_eq!(w["blocks"][0]["status"], "PENDING_REVIEW");
    assert_eq!(w["blocks"][1]["parent_block_id"], "BLOCK-001");
    assert_eq!(w["dependencies"].as_array().unwrap().len(), 1);
    assert_eq!(w["interfaces"].as_array().unwrap().len(), 1);
    assert!(w["interfaces"][0]["parameters"][0]["value"].is_null());
    assert_eq!(
        original["workspace"]["selections"],
        workspace(&f).await["workspace"]["selections"]
    );
    review(&f, "BLOCK-002", 1, "REJECTED").await;
    assert_eq!(functional(&f).await["blocks"][1]["status"], "REJECTED");
}
#[tokio::test]
async fn baseline_is_human_acknowledged_immutable_persistent_and_stale_after_requirement_edit() {
    let path = std::env::temp_dir().join(format!("pcb-functional-{}.db", Uuid::new_v4()));
    let url = format!("sqlite://{}", path.display());
    let (f, _) = selected_at(&url).await;
    let (s, v) = call(&f, "POST", "functional-blocks/derive", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = functional(&f).await;
    assert_eq!(w["blocks"][0]["origin"], "REQUIREMENT_DERIVED");
    review(&f, "BLOCK-001", 1, "APPROVED").await;
    let (s, v) = call(&f, "POST", "functional-architecture/validate", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = functional(&f).await;
    let mut input = json!({"expected_fingerprint":w["fingerprint"],"rationale":"Engineer approved functional intent; accepted unverified interfaces and support investigations","acknowledged":false});
    assert_eq!(
        call(&f, "POST", "functional-architecture/approve", input.clone())
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    input["acknowledged"] = json!(true);
    let (s, v) = call(&f, "POST", "functional-architecture/approve", input).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = functional(&f).await;
    assert_eq!(w["baselines"][0]["status"], "CURRENT");
    assert_eq!(w["baselines"][0]["blocks"][0]["id"], "BLOCK-001");
    assert_eq!(w["baselines"][0]["actor"], "LOCAL_ENGINEER");
    assert_eq!(
        w["baselines"][0]["requirement_revisions"],
        json!([["REQ-001", 1]])
    );
    let reopened = ProjectStore::connect(&url).await.unwrap();
    let check = pcb_server::functional::service::FunctionalBlockService::workspace(
        &reopened,
        Uuid::parse_str(&f.p).unwrap(),
    )
    .await
    .unwrap();
    assert_eq!(check.baselines[0].status, "CURRENT");
    let (_, requirements) = request(
        &f.app,
        "GET",
        &format!("/api/projects/{}/requirements", f.p),
        Value::Null,
    )
    .await;
    let mut content = requirements["requirements"][0]["content"].clone();
    content["description"] = json!("Revised positioning constraint");
    let (s, v) = request(
        &f.app,
        "PATCH",
        &format!("/api/projects/{}/requirements/REQ-001", f.p),
        json!({"content":content,"expected_revision":requirements["requirements"][0]["revision"]}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = functional(&f).await;
    assert_eq!(w["baselines"][0]["status"], "STALE_REVIEW_REQUIRED");
    assert_eq!(w["blocks"][0]["review_required"], true);
    assert_eq!(
        w["baselines"][0]["blocks"][0]["requirement_ids"],
        json!(["REQ-001"])
    );
    assert_eq!(
        call(&f, "POST", "functional-architecture/validate", Value::Null)
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    assert!(
        call(&f, "GET", "functional-architecture/baseline", Value::Null)
            .await
            .1
            .is_null()
    );
}
#[tokio::test]
async fn no_selection_unknown_project_issue_review_and_baseline_edit_invalidation() {
    let f = fixture().await;
    assert!(!functional(&f).await["selection_current"].as_bool().unwrap());
    assert_eq!(
        call(
            &f,
            "POST",
            "functional-blocks",
            block("Cannot mutate without selection")
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let (f, _) = selected_fixture().await;
    let id = add(&f, "GNSS").await;
    let w = functional(&f).await;
    let i = w["issues"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["category"] == "CONDITIONAL_SUPPORT")
        .unwrap();
    let(s,v)=call(&f,"POST",&format!("functional-issues/{}/review",i["id"].as_str().unwrap()),json!({"status":"NOT_APPLICABLE","rationale":"Engineer will investigate integration; generic support is not a manufacturer requirement"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(
        functional(&f).await["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["status"] == "NOT_APPLICABLE")
    );
    let bad = Uuid::new_v4();
    assert_eq!(
        request(
            &f.app,
            "GET",
            &format!("/api/projects/{bad}/functional-workspace"),
            Value::Null
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    review(&f, &id, 1, "APPROVED").await;
    call(&f, "POST", "functional-architecture/validate", Value::Null).await;
    let w = functional(&f).await;
    let(s,v)=call(&f,"POST","functional-architecture/approve",json!({"expected_fingerprint":w["fingerprint"],"rationale":"Explicitly approve synthetic functional intent","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    add(&f, "Additional supporting function").await;
    assert_eq!(
        functional(&f).await["baselines"][0]["status"],
        "STALE_REVIEW_REQUIRED"
    );
}

#[tokio::test]
async fn ai_cannot_overwrite_an_existing_engineer_allocation_decision() {
    let (f, _) = selected_fixture().await;
    let id = add(&f, "Existing engineer responsibility").await;
    review(&f, &id, 1, "APPROVED").await;
    let w = pcb_server::functional::service::FunctionalBlockService::workspace(
        &f.store,
        Uuid::parse_str(&f.p).unwrap(),
    )
    .await
    .unwrap();
    let mut proposed = decomposition();
    proposed["requirement_allocations"] = json!([{"block_id":id,"requirement_id":"REQ-001","reason":"AI attempts to replace an existing reviewed allocation","partial":true,"evidence_ids":[]}]);
    let proposed: pcb_domain::functional::Decomposition = serde_json::from_value(proposed).unwrap();
    assert!(
        pcb_server::functional::service::FunctionalDecompositionService::persist(
            &f.store,
            Uuid::parse_str(&f.p).unwrap(),
            &w,
            proposed,
            pcb_domain::functional::Origin::AiSuggested,
            Some("MOCK".into()),
            Some("MOCK".into())
        )
        .await
        .is_err()
    );
    let after = functional(&f).await;
    assert_eq!(after["blocks"].as_array().unwrap().len(), 1);
    assert_eq!(after["blocks"][0]["status"], "APPROVED");
    assert_eq!(after["allocations"][0]["partial"], false);
    assert_eq!(after["allocations"][0]["status"], "APPROVED");
}

#[tokio::test]
async fn reconfirming_same_architecture_preserves_work_and_requires_review() {
    let (f, _) = selected_fixture().await;
    let id = add(&f, "Retained GNSS function").await;
    review(&f, &id, 1, "APPROVED").await;
    let old = functional(&f).await;
    let c = workspace(&f).await;
    let selection = &c["workspace"]["selections"][0];
    let cmp = selection["comparison_id"].as_str().unwrap();
    let (_, evaluation) = call(
        &f,
        "POST",
        &format!("comparisons/{cmp}/evaluate"),
        Value::Null,
    )
    .await;
    let c = workspace(&f).await;
    let (status, out) = call(&f, "POST", &format!("system-architectures/{}/select", selection["architecture_id"].as_str().unwrap()),
        json!({"comparison_id":cmp,"evaluation_id":evaluation["evaluation_id"],"expected_fingerprint":c["workspace"]["fingerprint"],"rationale":"Reconfirm unchanged architecture after review","acknowledged":true,"known_risks":[],"unverified_requirements":[]})).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let w = functional(&f).await;
    assert_ne!(w["selection"]["id"], old["selection"]["id"]);
    assert_eq!(w["blocks"][0]["id"], id);
    assert_eq!(w["blocks"][0]["status"], "PENDING_REVIEW");
    assert_eq!(w["blocks"][0]["revision"], 3);
    assert_eq!(
        w["allocations"].as_array().unwrap().len(),
        old["allocations"].as_array().unwrap().len()
    );
    assert_eq!(
        call(&f, "GET", &format!("functional-blocks/{id}"), Value::Null)
            .await
            .0,
        StatusCode::OK
    );
    review(&f, &id, 3, "APPROVED").await;
}

#[tokio::test]
async fn unrelated_source_discovery_keeps_selection_current() {
    let (f, _) = selected_fixture().await;
    let before = workspace(&f).await;
    let p = Uuid::parse_str(&f.p).unwrap();
    let requirements = f.store.requirement_workspace(p).await.unwrap().requirements;
    let session = f
        .store
        .begin_research(p, &requirements, "MOCK", None, None)
        .await
        .unwrap();
    f.store
        .register_source(
            p,
            &session,
            &pcb_server::research::search::SearchResult {
                title: "Unrelated research discovery".into(),
                url: "https://www.ti.com/reference-design/unrelated-qa2".into(),
            },
            &TrustedSourceRegistry::default(),
            &requirements,
        )
        .await
        .unwrap();
    let after = workspace(&f).await;
    assert_eq!(
        before["workspace"]["fingerprint"],
        after["workspace"]["fingerprint"]
    );
    assert_eq!(functional(&f).await["selection_current"], true);
    let (_, research) = call(&f, "GET", "research", Value::Null).await;
    let source = research["sources"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["id"] == "SRC-001")
        .unwrap();
    let (status, out) = call(
        &f,
        "POST",
        "sources/SRC-001/review",
        json!({"status":"REJECTED","expected_revision":source["revision"]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{out}");
    assert_ne!(
        after["workspace"]["fingerprint"],
        workspace(&f).await["workspace"]["fingerprint"]
    );
}

#[tokio::test]
async fn approving_an_interface_does_not_verify_unsupported_parameter_values() {
    let (f, _) = selected_fixture().await;
    let first = add(&f, "Processor").await;
    let second = add(&f, "Debug function").await;
    let mut input = decomposition()["interfaces"][0].clone();
    input["source_block_id"] = json!(first);
    input["target_block_id"] = json!(second);
    input["interface_type"] = json!("SWD");
    input["direction"] = json!("BIDIRECTIONAL");
    input["parameters"] =
        json!([{"name":"Clock frequency","value":"4","unit":"MHz","evidence_ids":[]}]);
    let (status, body) = call(&f, "POST", "functional-interfaces", input).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let id = body["id"].as_str().unwrap();
    let (status, body) = call(
        &f,
        "POST",
        &format!("functional-interfaces/{id}/review"),
        json!({"expected_revision":1,"status":"APPROVED"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        functional(&f).await["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["category"] == "UNVERIFIED_INTERFACE_PARAMETER")
    );
}

#[tokio::test]
async fn changed_functional_issue_conditions_do_not_reuse_decisions() {
    let (f, _) = selected_fixture().await;
    let id = add(&f, "Stable GNSS name").await;
    let w = functional(&f).await;
    let issue = w["issues"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["category"] == "CONDITIONAL_SUPPORT")
        .unwrap();
    let issue_id = issue["id"].as_str().unwrap();
    let (status,body)=call(&f,"POST",&format!("functional-issues/{issue_id}/review"),json!({"status":"ACCEPTED_RISK","rationale":"Accepted for the original functional condition"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        functional(&f).await["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["id"] == issue_id && i["status"] == "ACCEPTED_RISK")
    );
    let mut changed = block("Stable GNSS name");
    changed["description"] = json!("Changed functional condition requiring renewed investigation");
    let (status, body) = call(
        &f,
        "PATCH",
        &format!("functional-blocks/{id}"),
        json!({"input":changed,"expected_revision":1}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let w = functional(&f).await;
    let issue = w["issues"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == issue_id)
        .unwrap();
    assert_eq!(issue["status"], "OPEN");
    assert_eq!(issue["rationale"], "");
    assert!(
        w["issue_review_history"]
            .as_array()
            .unwrap()
            .iter()
            .any(
                |r| r["rationale"] == "Accepted for the original functional condition"
                    && r["applicable"] == false
            )
    );
}
