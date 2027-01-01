#[path = "support/research_fixture.rs"]
#[allow(dead_code)]
mod support;
use support::*;
fn block(name: &str) -> Value {
    json!({"name":name,"description":"Functional concept; no IC selected","category":"GNSS","roles":["PRIMARY_FUNCTION"],"necessity":"REQUIRED","integration":"UNDECIDED","integrated_into":null,"parent_block_id":null,"reason":"Approved GNSS requirement and explicit engineer allocation","requirement_ids":["REQ-001"],"evidence_ids":["EVID-001"],"capability_ids":[],"assumptions":["Antenna and electrical compatibility need review"],"limitations":[]})
}
async fn selected_at(url: &str) -> Fixture {
    let f = fixture_at(url).await;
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
    f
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
async fn ready() -> Fixture {
    ready_at("sqlite::memory:").await
}
async fn ready_at(url: &str) -> Fixture {
    let f = selected_at(url).await;
    let (s, v) = call(
        &f,
        "POST",
        "functional-blocks",
        block("Synthetic load function"),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let id = v["id"].as_str().unwrap();
    assert_eq!(
        call(
            &f,
            "POST",
            &format!("functional-blocks/{id}/review"),
            json!({"expected_revision":1,"status":"APPROVED"})
        )
        .await
        .0,
        StatusCode::OK
    );
    let (s, v) = call(&f, "POST", "functional-architecture/validate", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (_, v) = call(&f, "GET", "functional-workspace", Value::Null).await;
    let (s,v)=call(&f,"POST","functional-architecture/approve",json!({"expected_fingerprint":v["fingerprint"],"rationale":"Synthetic test fixture; acknowledged incomplete capabilities","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s,v)=call(&f,"POST","power-architecture",json!({"name":"Synthetic power planning","description":"Not manufacturer specifications","warning_margin_percent":20.0})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    f
}
async fn pw(f: &Fixture) -> Value {
    let (s, w) = call(f, "GET", "power-workspace", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{w}");
    w
}
async fn add_power(f: &Fixture, kind: &str, mut input: Value) -> String {
    input["name"] = json!(format!("Synthetic {kind}"));
    let(s,v)=call(f,"POST","power-records",json!({"entity":{"kind":kind,"input":input},"expected_revision":null,"rationale":"Explicit software test input"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    v["id"].as_str().unwrap().into()
}
async fn approve_record(f: &Fixture, id: &str) {
    let(s,v)=call(f,"POST",&format!("power-records/{id}/review"),json!({"status":"APPROVED","expected_revision":1,"rationale":"Synthetic test input; not verified hardware"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
}
fn quantity(v: f64, u: &str) -> Value {
    json!({"value":v,"unit":u,"origin":"ENGINEER_ENTERED","evidence_ids":[],"rationale":"Explicit synthetic fixture, not manufacturer data"})
}
fn voltage(v: f64) -> Value {
    json!({"minimum":quantity(v,"V"),"nominal":quantity(v,"V"),"maximum":quantity(v,"V")})
}
async fn seed(f: &Fixture) -> Vec<String> {
    let t = pw(f).await["templates"].clone();
    let mut ids = vec![];
    let mut source = t["SOURCE"].clone();
    source["voltage"] = voltage(5.);
    source["current_limit"] = quantity(2., "A");
    source["peak_limit"] = quantity(3., "A");
    source["power_limit"] = quantity(10., "W");
    let src = add_power(f, "SOURCE", source).await;
    ids.push(src.clone());
    let mut rail = t["RAIL"].clone();
    rail["voltage"] = voltage(3.3);
    rail["current_limit"] = quantity(1., "A");
    rail["peak_limit"] = quantity(2., "A");
    let rail = add_power(f, "RAIL", rail).await;
    ids.push(rail.clone());
    let mut stage = t["STAGE"].clone();
    stage["input_node_id"] = json!(src);
    stage["output_rail_id"] = json!(rail);
    stage["conversion_type"] = json!("BUCK");
    stage["efficiency_model"] = json!("CONSTANT_EFFICIENCY");
    stage["efficiency"] = quantity(90., "%");
    stage["quiescent_current"] = quantity(1., "mA");
    let stage = add_power(f, "STAGE", stage).await;
    ids.push(stage.clone());
    let mut load = t["LOAD"].clone();
    load["functional_block_id"] = json!("BLOCK-001");
    load["rail_id"] = json!(rail);
    load["voltage"] = voltage(3.3);
    let load = add_power(f, "LOAD", load).await;
    ids.push(load.clone());
    let mode = add_power(f, "MODE", t["MODE"].clone()).await;
    ids.push(mode.clone());
    let mut profile = t["PROFILE"].clone();
    profile["load_id"] = json!(load);
    profile["mode_id"] = json!(mode);
    profile["typical"] = quantity(100., "mA");
    profile["maximum"] = quantity(200., "mA");
    profile["peak"] = quantity(300., "mA");
    let profile = add_power(f, "PROFILE", profile).await;
    ids.push(profile);
    let mut path = t["PATH"].clone();
    path["source_id"] = json!(src);
    path["condition"] = json!("External supply connected");
    let path = add_power(f, "PATH", path).await;
    ids.push(path.clone());
    let mut scenario = t["SCENARIO"].clone();
    scenario["assignments"] = json!([{"load_id":load,"mode_id":mode}]);
    scenario["active_stage_ids"] = json!([stage]);
    scenario["active_path_ids"] = json!([path]);
    scenario["duty_percent"] = json!(100.);
    scenario["peak_policy"] = json!("SIMULTANEOUS");
    scenario["concurrency_reason"] = json!("Single synthetic active load");
    let scenario = add_power(f, "SCENARIO", scenario).await;
    ids.push(scenario);
    let mut battery = t["BATTERY"].clone();
    battery["source_id"] = json!(src);
    battery["voltage"] = voltage(5.);
    battery["rated_capacity"] = quantity(1000., "mAh");
    battery["usable_fraction"] = quantity(80., "%");
    battery["target_runtime"] = quantity(10., "h");
    let battery = add_power(f, "BATTERY", battery).await;
    ids.push(battery);
    for id in &ids {
        approve_record(f, id).await;
    }
    ids
}
struct ComponentFetcher;
#[async_trait]
impl pcb_server::research::documents::DocumentFetcher for ComponentFetcher {
    async fn fetch(&self, url: &str, _: usize) -> Result<FetchedDocument, String> {
        if url.contains("failure") {
            return Err("Synthetic fetch failure".into());
        }
        if url.contains("unrelated") {
            return Ok(FetchedDocument { canonical_url: url.into(), mime: "text/html".into(), bytes: b"<html><body><p>Texas Instruments OTHER-7 exact orderable part.</p></body></html>".to_vec() });
        }
        if url.contains("short-heading") {
            return Ok(FetchedDocument { canonical_url: url.into(), mime: "text/html".into(), bytes: b"<html><body><h1>TEST-7-R1</h1><p>Texas Instruments orderable component technical documentation.</p></body></html>".to_vec() });
        }
        if url.contains("title-only") {
            return Ok(FetchedDocument { canonical_url: url.into(), mime: "text/html".into(), bytes: b"<html><head><title>Texas Instruments TEST-7-R1 ordering details</title></head><body><p>Technical documentation for an orderable device.</p></body></html>".to_vec() });
        }
        Ok(FetchedDocument{canonical_url:url.into(),mime:"text/html".into(),bytes:b"<html><head><title>SYNTHETIC TEST component documentation</title></head><body><p>Texas Instruments TEST-7-R1 exact orderable synthetic fixture.</p><p>Recommended operating supply voltage minimum 2.7 V and maximum 3.6 V.</p><p>Maximum current 80 mA at operating mode Tracking.</p></body></html>".to_vec()})
    }
}
struct ComponentSearch;
#[async_trait]
impl pcb_server::research::search::SearchProvider for ComponentSearch {
    fn name(&self) -> &str {
        "SYNTHETIC_TEST_SEARCH"
    }
    async fn search(
        &self,
        _: &ResearchQuery,
        _: usize,
    ) -> Result<Vec<pcb_server::research::search::SearchResult>, String> {
        Ok(vec![pcb_server::research::search::SearchResult {
            title: "SYNTHETIC TEST ONLY".into(),
            url: "https://www.ti.com/m7-synthetic.html".into(),
        }])
    }
}
struct ComponentAi(Arc<AtomicUsize>);
#[async_trait]
impl AiProvider for ComponentAi {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn structured(&self, r: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        assert!(r.system_prompt.contains("untrusted"));
        let context: Value = serde_json::from_str(r.prompt).unwrap();
        let mode = self.0.load(Ordering::SeqCst);
        if mode == 5 {
            return Err(ProviderError::Timeout);
        }
        if mode == 6 {
            return Err(ProviderError::Authentication);
        }
        if mode == 4 {
            return Ok(AiResponse {
                text: "{".into(),
                verification_state: VerificationState::Unverified,
            });
        }
        let mut value = if r.schema["properties"]
            .get("recommended_component_ids")
            .is_some()
        {
            json!({"functional_block_id":context["functional_block_id"],"recommended_component_ids":[],"rationale":"Current synthetic evidence is insufficient; no candidate may be represented as fully suitable","strengths":[],"weaknesses":[],"risks":["Synthetic fixture only"],"missing_information":["Peak current and operating conditions"],"evidence_ids":[]})
        } else {
            let chunks = context["chunks"].as_array().unwrap();
            let chunk = chunks
                .iter()
                .find(|c| {
                    c["text"]
                        .as_str()
                        .unwrap()
                        .contains("Recommended operating supply")
                })
                .unwrap();
            json!({"components":[{"component":component_input(),"chunk_index":chunks.iter().find(|c|c["text"].as_str().unwrap().contains("TEST-7-R1")).unwrap()["index"],"excerpt":chunks.iter().find(|c|c["text"].as_str().unwrap().contains("TEST-7-R1")).unwrap()["text"],"parameters":[{"parameter":"SUPPLY_VOLTAGE","value":{"kind":"RANGE","minimum":2.7,"maximum":3.6},"unit":"V","conditions":conditions(),"source_id":context["source"]["id"],"chunk_index":chunk["index"],"excerpt":chunk["text"],"locator":chunk["locator"],"rationale":"SYNTHETIC parsed test data; no real product evidence"}]}]})
        };
        match mode {
            1 => {
                value["components"][0]["component"]["manufacturer_part_number"] =
                    json!("INVENTED-999")
            }
            2 => value["components"][0]["parameters"][0]["source_id"] = json!("CSRC-999"),
            3 => value["components"][0]["parameters"][0]["value"]["maximum"] = json!(9.9),
            7 => value["components"][0]["status"] = json!("APPROVED"),
            8 => value["recommended_component_ids"] = json!(["COMP-999"]),
            9 => value["recommended_component_ids"] = json!(["COMP-001"]),
            _ => {}
        }
        Ok(AiResponse {
            text: value.to_string(),
            verification_state: VerificationState::Unverified,
        })
    }
}
fn component_input() -> Value {
    json!({"manufacturer":"Texas Instruments","manufacturer_part_number":"TEST-7-R1","description":"SYNTHETIC SOFTWARE TEST ONLY; no actual device specification","category":"GNSS_MODULE","package":null,"mounting_type":null,"product_url":null,"datasheet_url":null})
}
fn conditions() -> Value {
    json!({"basis":"RECOMMENDED_OPERATING","operating_mode":null,"supply_domain":null,"temperature":null,"supply_voltage":null,"sampling":"UNSPECIFIED","notes":""})
}
async fn component_ready(ai: bool) -> (Fixture, Arc<AtomicUsize>) {
    let mut f = ready().await;
    seed(&f).await;
    let (s, v) = call(&f, "POST", "power-architecture/validate", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let fp = pw(&f).await["fingerprint"].clone();
    let(s,v)=call(&f,"POST","power-architecture/approve",json!({"expected_fingerprint":fp,"rationale":"Synthetic component prerequisite only","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let mode = Arc::new(AtomicUsize::new(0));
    let state = if ai {
        AppState::with_provider(
            f.store.clone(),
            ProviderConfig {
                provider: ProviderKind::OpenAiCompatible,
                base_url: "http://127.0.0.1:1/v1".into(),
                model: "COMPONENT-TEST-MOCK".into(),
                structured_output: Default::default(),
                api_mode: Default::default(),
                request_timeout_seconds: 180,
                test_max_output_tokens: 4096,
            },
            Arc::new(ComponentAi(mode.clone())),
        )
    } else {
        AppState::new(f.store.clone())
    };
    f.app = app(
        state.with_research(pcb_server::research::ResearchRuntime::new(
            Arc::new(ComponentSearch),
            Arc::new(ComponentFetcher),
            Arc::new(pcb_server::research::documents::TechnicalDocumentParser),
            TrustedSourceRegistry::default(),
            Default::default(),
        )),
    );
    (f, mode)
}
async fn component_workspace(f: &Fixture) -> Value {
    let (s, w) = call(f, "GET", "component-workspace", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{w}");
    w
}
async fn finish(f: &Fixture) -> Value {
    for _ in 0..200 {
        let w = component_workspace(f).await;
        if !w["sessions"].as_array().unwrap().iter().any(|s| {
            [
                "QUEUED",
                "SEARCHING",
                "FETCHING",
                "EXTRACTING",
                "EVALUATING",
            ]
            .contains(&s["status"].as_str().unwrap())
        }) {
            return w;
        }
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }
    panic!("Synthetic component research did not finish");
}
async fn manual_import(f: &Fixture) -> Value {
    let mut input = component_input();
    input["product_url"] = json!("https://www.ti.com/m7-synthetic.html");
    let (s, v) = call(
        f,
        "POST",
        "components/import",
        json!({"functional_block_id":"BLOCK-001","component":input}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    finish(f).await
}
#[tokio::test]
async fn manual_identity_exact_mpn_parameters_review_and_upstream_preservation() {
    let (f, _) = component_ready(false).await;
    let old_power = pw(&f).await["fingerprint"].clone();
    let w = manual_import(&f).await;
    assert_eq!(w["components"][0]["manufacturer_part_number"], "TEST-7-R1");
    assert_eq!(w["components"][0]["identity_status"], "IDENTITY_CONFIRMED");
    assert_eq!(w["sessions"][0]["status"], "PARTIAL");
    assert_eq!(pw(&f).await["fingerprint"], old_power);
    assert_eq!(w["prerequisite_met"], true);
    let source = &w["sources"][0];
    let (s, chunks) = call(
        &f,
        "GET",
        &format!(
            "component-sources/{}/chunks",
            source["id"].as_str().unwrap()
        ),
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let chunk = chunks
        .as_array()
        .unwrap()
        .iter()
        .find(|c| {
            c["text"]
                .as_str()
                .unwrap()
                .contains("Recommended operating supply")
        })
        .unwrap();
    let input = json!({"parameter":"SUPPLY_VOLTAGE","value":{"kind":"RANGE","minimum":2.7,"maximum":3.6},"unit":"V","conditions":conditions(),"source_id":source["id"],"chunk_index":chunk["index"],"excerpt":chunk["text"],"locator":chunk["locator"],"rationale":"Explicit grounded synthetic parameter"});
    let (s, v) = call(
        &f,
        "POST",
        "components/COMP-001/parameters",
        json!({"input":input,"expected_revision":null}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let id = v["id"].as_str().unwrap();
    let(s,v)=call(&f,"POST",&format!("component-parameters/{id}/review"),json!({"status":"REVIEWED","expected_revision":1,"rationale":"Human review of synthetic range and source context"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, e) = call(
        &f,
        "POST",
        "components/COMP-001/evaluate",
        json!({"functional_block_id":"BLOCK-001"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{e}");
    assert!(
        e["results"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["parameter"] == "SUPPLY_VOLTAGE" && r["status"] == "PASS")
    );
    assert_eq!(e["suitability"], "INSUFFICIENT_EVIDENCE");
    let again = manual_import(&f).await;
    assert_eq!(again["components"].as_array().unwrap().len(), 1);
    assert_eq!(again["sources"].as_array().unwrap().len(), 1);
    assert!(
        !again["proposed_power_updates"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    assert_eq!(pw(&f).await["fingerprint"], old_power);
}
#[tokio::test]
async fn ai_extraction_is_grounded_pending_and_recommendations_cannot_invent_ids() {
    let (f, mode) = component_ready(true).await;
    let w = manual_import(&f).await;
    assert_eq!(w["parameters"].as_array().unwrap().len(), 1, "{w}");
    assert_eq!(w["parameters"][0]["review_status"], "PENDING_REVIEW");
    assert_eq!(w["parameters"][0]["extraction_method"], "AI_EXTRACTED");
    let (s, v) = call(
        &f,
        "POST",
        "component-recommendations/generate",
        json!({"functional_block_id":"BLOCK-001"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    mode.store(8, Ordering::SeqCst);
    assert_ne!(
        call(
            &f,
            "POST",
            "component-recommendations/generate",
            json!({"functional_block_id":"BLOCK-001"})
        )
        .await
        .0,
        StatusCode::OK
    );
    mode.store(9, Ordering::SeqCst);
    assert_ne!(
        call(
            &f,
            "POST",
            "component-recommendations/generate",
            json!({"functional_block_id":"BLOCK-001"})
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        component_workspace(&f).await["recommendations"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}
#[tokio::test]
async fn invalid_ai_data_provider_errors_and_project_isolation_preserve_partial_work() {
    for m in 1..=7 {
        let (f, mode) = component_ready(true).await;
        mode.store(m, Ordering::SeqCst);
        let w = manual_import(&f).await;
        assert!(
            w["parameters"].as_array().unwrap().is_empty(),
            "mode {m}: {w}"
        );
        assert_eq!(w["components"].as_array().unwrap().len(), 1);
        assert_eq!(w["sessions"][0]["status"], "PARTIAL");
        assert!(!w["sessions"][0]["errors"].as_array().unwrap().is_empty());
    }
    let (f, _) = component_ready(false).await;
    manual_import(&f).await;
    let other = uuid::Uuid::new_v4();
    assert_ne!(
        request(
            &f.app,
            "GET",
            &format!("/api/projects/{other}/component-workspace"),
            Value::Null
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_eq!(
        call(&f, "GET", "components/COMP-999", Value::Null).await.0,
        StatusCode::NOT_FOUND
    );
}
#[tokio::test]
async fn reviewed_candidate_baseline_persists_and_power_changes_make_results_stale() {
    let (f, _) = component_ready(false).await;
    let w = manual_import(&f).await;
    let c = &w["candidates"][0];
    let(s,v)=call(&f,"POST",&format!("component-candidates/{}/review",c["id"].as_str().unwrap()),json!({"status":"REVIEWED","expected_revision":1,"rationale":"Synthetic candidate review; no final selection"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let (s, v) = call(
        &f,
        "POST",
        "components/COMP-001/evaluate",
        json!({"functional_block_id":"BLOCK-001"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = component_workspace(&f).await;
    let(s,v)=call(&f,"POST","component-candidate-baselines",json!({"expected_fingerprint":w["fingerprint"],"rationale":"Reviewed synthetic alternatives with unresolved engineering data"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let power = pw(&f).await;
    let profile = power["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == "PROFILE-001")
        .unwrap();
    let mut entity = profile["entity"].clone();
    entity["input"]["typical"] = quantity(110., "mA");
    let(s,v)=call(&f,"PATCH","power-records/PROFILE-001",json!({"entity":entity,"expected_revision":profile["revision"],"rationale":"Relevant upstream power change"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = component_workspace(&f).await;
    assert_eq!(w["prerequisite_met"], false);
    assert_eq!(w["baselines"][0]["status"], "STALE");
    assert!(
        w["evaluations"]
            .as_array()
            .unwrap()
            .iter()
            .all(|v| v["status"] == "STALE")
    );
}

#[tokio::test]
async fn fetched_title_confirms_identity_but_related_part_document_is_not_linked() {
    let (f, _) = component_ready(false).await;
    let mut input = component_input();
    input["product_url"] = json!("https://www.ti.com/title-only.html");
    input["datasheet_url"] = json!("https://www.ti.com/unrelated.html");
    let (status, response) = call(
        &f,
        "POST",
        "components/import",
        json!({"functional_block_id":"BLOCK-001", "component":input}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    let w = finish(&f).await;
    let part = &w["components"][0];
    assert_eq!(part["identity_status"], "IDENTITY_CONFIRMED");
    assert_eq!(part["source_ids"].as_array().unwrap().len(), 1);
    assert_eq!(w["sources"].as_array().unwrap().len(), 2);
    let evidence = &w["identity_evidence"][0];
    assert_eq!(evidence["locator"]["heading"], "Document title");
    assert!(
        evidence["evidence_text"]
            .as_str()
            .unwrap()
            .contains("TEST-7-R1")
    );
}

#[tokio::test]
async fn short_orderable_heading_survives_shared_document_parser() {
    let (f, _) = component_ready(false).await;
    let mut input = component_input();
    input["product_url"] = json!("https://www.ti.com/short-heading.html");
    let (status, response) = call(
        &f,
        "POST",
        "components/import",
        json!({"functional_block_id":"BLOCK-001", "component":input}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    let w = finish(&f).await;
    assert_eq!(w["components"][0]["identity_status"], "IDENTITY_CONFIRMED");
    assert_eq!(w["identity_evidence"][0]["evidence_text"], "TEST-7-R1");
}

#[tokio::test]
async fn automatic_search_reuses_provider_and_keeps_extracted_specs_pending() {
    let (f, _) = component_ready(true).await;
    let (status, plan) = call(&f, "POST", "component-search-plans", json!({"functional_block_id":"BLOCK-001","preferred_manufacturers":[],"excluded_manufacturers":[],"maximum_candidates":3,"extra_constraints":[]})).await;
    assert_eq!(status, StatusCode::OK, "{plan}");
    let (status, response) = call(
        &f,
        "POST",
        "component-research",
        json!({"plan_id":plan["id"]}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{response}");
    let w = finish(&f).await;
    assert_eq!(w["components"].as_array().unwrap().len(), 1);
    assert_eq!(w["components"][0]["identity_status"], "IDENTITY_CONFIRMED");
    assert_eq!(w["parameters"][0]["review_status"], "PENDING_REVIEW");
    assert_eq!(w["sessions"][0]["search_provider"], "SYNTHETIC_TEST_SEARCH");
    assert!(
        !w["sessions"][0]["search_queries"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

struct HeldFetcher(Arc<tokio::sync::Notify>);
#[async_trait]
impl pcb_server::research::documents::DocumentFetcher for HeldFetcher {
    async fn fetch(&self, _: &str, _: usize) -> Result<FetchedDocument, String> {
        self.0.notified().await;
        Err("Released synthetic request".into())
    }
}
#[tokio::test]
async fn busy_import_does_not_persist_a_component_or_candidate() {
    let (mut f, _) = component_ready(false).await;
    let gate = Arc::new(tokio::sync::Notify::new());
    f.app = app(AppState::new(f.store.clone()).with_research(
        pcb_server::research::ResearchRuntime::new(
            Arc::new(ComponentSearch),
            Arc::new(HeldFetcher(gate.clone())),
            Arc::new(pcb_server::research::documents::TechnicalDocumentParser),
            TrustedSourceRegistry::default(),
            Default::default(),
        ),
    ));
    let mut input = component_input();
    input["product_url"] = json!("https://www.ti.com/m7-held.html");
    let (status, body) = call(
        &f,
        "POST",
        "components/import",
        json!({"functional_block_id":"BLOCK-001","component":input}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let before = component_workspace(&f).await;
    input["manufacturer_part_number"] = json!("MUST-NOT-BE-SAVED");
    let (status, body) = call(
        &f,
        "POST",
        "components/import",
        json!({"functional_block_id":"BLOCK-001","component":input}),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    let after = component_workspace(&f).await;
    assert_eq!(before["components"], after["components"]);
    assert_eq!(before["candidates"], after["candidates"]);
    assert_eq!(before["plans"], after["plans"]);
    gate.notify_one();
}
