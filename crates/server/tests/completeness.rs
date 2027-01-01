#![allow(dead_code)]
#[path = "support/research_fixture.rs"]
#[allow(dead_code)]
mod support;
#[path = "support/temp_database.rs"]
#[allow(dead_code)]
mod temp_database;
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
        if url.contains("variant-r2") {
            return Ok(FetchedDocument { canonical_url:url.into(),mime:"text/html".into(),bytes:b"<html><h1>TEST-7-R2</h1><p>Texas Instruments TEST-7-R2 synthetic exact variant documentation.</p><p>Recommended operating supply voltage minimum 2.7 V and maximum 3.6 V.</p></html>".to_vec() });
        }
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
        if context["requested_exact_part"]["manufacturer_part_number"] == "TEST-7-R2" {
            return Ok(AiResponse {
                text: json!({"components":[]}).to_string(),
                verification_state: VerificationState::Unverified,
            });
        }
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
        if r.schema["properties"].get("suggested_function").is_some() {
            return Ok(AiResponse{text:json!({"category":"OTHER","related_selection_ids":if mode==7 {json!(["INVENTED"])}else{json!([])},"related_block_ids":[],"related_requirement_ids":[],"suggested_function":"Synthetic advisory investigation","rationale":"Software test only; no hardware claim","evidence_ids":[],"confidence":"LOW","recommended_investigation":"Review exact supporting implementation"}).to_string(),verification_state:VerificationState::Unverified});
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
    component_ready_at(ai, "sqlite::memory:").await
}
async fn component_ready_at(ai: bool, url: &str) -> (Fixture, Arc<AtomicUsize>) {
    let mut f = if url == "sqlite::memory:" {
        ready().await
    } else {
        ready_at(url).await
    };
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
async fn sw(f: &Fixture) -> Value {
    let (s, w) = call(f, "GET", "component-selection/workspace", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{w}");
    w
}
async fn selection_ready() -> Fixture {
    selection_ready_at("sqlite::memory:").await
}
async fn selection_ready_at(url: &str) -> Fixture {
    let (mut f, component_mode) = if url == "sqlite::memory:" {
        component_ready(true).await
    } else {
        component_ready_at(true, url).await
    };
    f.mode = component_mode;
    let w = manual_import(&f).await;
    let parameter = &w["parameters"][0];
    let id = parameter["id"].as_str().unwrap();
    let(status,out)=call(&f,"POST",&format!("component-parameters/{id}/review"),json!({"expected_revision":1,"status":"REVIEWED","rationale":"Synthetic operating supply evidence checked"})).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let(status,out)=call(&f,"POST","component-candidates/CAND-001/review",json!({"expected_revision":1,"status":"REVIEWED","rationale":"Reviewed synthetic exact identity and unresolved compatibility"})).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let (status, out) = call(
        &f,
        "POST",
        "components/COMP-001/evaluate",
        json!({"functional_block_id":"BLOCK-001"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{out}");
    let w = component_workspace(&f).await;
    let(status,out)=call(&f,"POST","component-candidate-baselines",json!({"expected_fingerprint":w["fingerprint"],"rationale":"Freeze actual reviewed synthetic candidate for selection testing"})).await;
    assert_eq!(status, StatusCode::OK, "{out}");
    f
}
fn choice() -> Value {
    json!({"component_id":"COMP-001","status":"SELECTED","role":"PRIMARY","origin":"ENGINEER_SELECTED","quantity":2,"rationale":"Two physical test devices; no channel count or compatibility inferred","evidence_ids":["CEVID-002"],"acknowledged_unknowns":true,"reference_designators":["U1","U2"]})
}
async fn selection_mutate(
    f: &Fixture,
    kind: &str,
    id: Option<&str>,
    input: Value,
    revision: Option<i64>,
) -> (StatusCode, Value) {
    let w = sw(f).await;
    call(f,if id.is_some(){"PATCH"}else{"POST"},&format!("component-selection/records/{kind}{}",id.map(|s|format!("/{s}")).unwrap_or_default()),json!({"input":input,"expected_revision":revision,"expected_fingerprint":w["fingerprint"],"actor":"Synthetic test engineer"})).await
}
async fn create_choice(f: &Fixture) -> String {
    let w = sw(f).await;
    let mut input = choice();
    input["evidence_ids"] = json!([w["candidates"]["parameters"][0]["evidence"]["id"]]);
    let (s, v) = selection_mutate(f, "selections", None, input, None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    v["id"].as_str().unwrap().into()
}
async fn waive_current(f: &Fixture) {
    let w = sw(f).await;
    for issue in w["validation"]["issues"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["blocking"] == true && i["exception_id"].is_null())
    {
        assert_eq!(
            issue["waivable"], true,
            "Unexpected unwaivable fixture issue {issue}"
        );
        let(s,v)=selection_mutate(f,"exceptions",None,json!({"issue_key":issue["key"],"exception_type":"SYNTHETIC_TEST_ACCEPTANCE_ONLY","requirement_ids":issue["requirement_ids"],"selection_id":issue["selection_id"],"technical_justification":"Explicit synthetic planning acceptance; no physical claim","known_risk":"Electrical compatibility is not established","corrective_action":"Obtain and review missing manufacturer evidence before actual implementation"}),None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
}

async fn vw(f: &Fixture) -> Value {
    let (s, w) = call(f, "GET", "verification/workspace", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{w}");
    w
}
async fn vm(f: &Fixture, path: &str, input: Value, revision: Option<i64>) -> (StatusCode, Value) {
    let w = vw(f).await;
    call(f,if revision.is_some(){"PATCH"}else{"POST"},&format!("verification/{path}"),json!({"input":input,"expected_revision":revision,"expected_fingerprint":w["fingerprint"],"actor":"Synthetic software test engineer"})).await
}
async fn verification_ready() -> Fixture {
    verification_ready_at("sqlite::memory:").await
}
async fn verification_ready_at(url: &str) -> Fixture {
    let f = if url == "sqlite::memory:" {
        selection_ready().await
    } else {
        selection_ready_at(url).await
    };
    let id = create_choice(&f).await;
    let w = sw(&f).await;
    let (s,v)=selection_mutate(&f,"allocations",None,json!({"selection_id":id,"block_id":"BLOCK-001","allocation_type":"INTEGRATED_FUNCTION","status":"IMPLEMENTED","capability_description":"Explicit synthetic fixture only","rationale":"Test reviewed functional mapping","evidence_ids":[w["candidates"]["parameters"][0]["evidence"]["id"]]}),None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    waive_current(&f).await;
    assert_eq!(
        call(&f, "POST", "component-selection/validate", Value::Null)
            .await
            .0,
        StatusCode::OK
    );
    let w = sw(&f).await;
    let(s,v)=call(&f,"POST","component-selection/approve",json!({"expected_fingerprint":w["fingerprint"],"rationale":"Explicit synthetic software baseline with retained exceptions","actor":"Test engineer","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(vw(&f).await["prerequisite_met"], true);
    f
}
async fn generate_plans(f: &Fixture) {
    let w = vw(f).await;
    let (s, v) = call(
        f,
        "POST",
        "verification/plans/generate",
        json!({"expected_fingerprint":w["fingerprint"],"actor":"Test engineer"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
}
async fn run_verify(f: &Fixture, affected: bool) -> Value {
    let w = vw(f).await;
    let(s,v)=call(f,"POST","verification/run",json!({"expected_fingerprint":w["fingerprint"],"requirement_ids":[],"affected_only":affected})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    for _ in 0..100 {
        let w = vw(f).await;
        if !w["runs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| matches!(r["status"].as_str(), Some("QUEUED" | "RUNNING")))
        {
            return w;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("bounded synthetic run did not complete");
}

async fn completeness_ready() -> Fixture {
    completeness_ready_at("sqlite::memory:").await
}
async fn completeness_ready_at(url: &str) -> Fixture {
    let f = verification_ready_at(url).await;
    generate_plans(&f).await;
    let w = run_verify(&f, false).await;
    for result in w["results"].as_array().unwrap() {
        let(s,v)=vm(&f,"review",json!({"verification_id":result["id"],"issue_id":null,"requirement_ids":[result["requirement_id"]],"action":"EXCEPTION","rationale":"Synthetic retained unknown; software test only","known_risk":"Physical evidence incomplete","corrective_action":"Retrieve exact evidence and execute hardware tests"}),None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let w = vw(&f).await;
    let(s,v)=call(&f,"POST","verification/approve",json!({"run_id":w["runs"][0]["id"],"expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"actor":"Test engineer","rationale":"Synthetic assessment with retained unknowns","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    f
}
async fn cw(f: &Fixture) -> Value {
    let (s, v) = call(f, "GET", "completeness/workspace", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    v
}
async fn cm(f: &Fixture, path: &str, input: Value) -> (StatusCode, Value) {
    let w = cw(f).await;
    call(f,"POST",&format!("completeness/{path}"),json!({"input":input,"actor":"Synthetic test engineer","expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"]})).await
}
async fn analyze(f: &Fixture, affected: bool) -> Value {
    let w = cw(f).await;
    let (s, v) = call(
        f,
        "POST",
        "completeness/analyze",
        json!({"expected_fingerprint":w["fingerprint"],"affected_only":affected}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    cw(f).await
}
#[tokio::test]
async fn completeness_analysis_reviews_resolution_approval_and_staleness() {
    let f = completeness_ready().await;
    let before = sw(&f).await;
    let w = cw(&f).await;
    assert_eq!(w["prerequisite_met"], true);
    assert!(w["runs"].as_array().unwrap().is_empty());
    let w = analyze(&f, false).await;
    assert_eq!(w["runs"][0]["status"], "COMPLETED");
    assert!(w["functions"].as_array().unwrap().len() > 1);
    assert!(
        w["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|f| f["origin"] == "VERIFICATION_DERIVED")
    );
    assert_eq!(w["metrics"]["confirmed_missing"], 0);
    assert!(w["runs"][0]["input_snapshot"]["component"].is_object());
    let first = w["findings"][0]["id"].as_str().unwrap();
    let (s, _) = cm(
        &f,
        "approve",
        json!({"run_id":w["runs"][0]["id"],"rationale":"Premature approval","acknowledged":true}),
    )
    .await;
    assert_ne!(s, StatusCode::OK);
    let(s,v)=cm(&f,&format!("findings/{first}/resolution"),json!({"action":"ADD_ENGINEERING_EVIDENCE","required_function":"Synthetic supply review","proposed_action":"Review current exact part supply implementation","implementation_options":["Review integrated regulator"],"verification_requirements":["M9 electrical compatibility","M6 peak-current headroom"]})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        cw(&f).await["findings"][0]["resolution_status"],
        "RESOLUTION_PROPOSED"
    );
    for finding in w["findings"].as_array().unwrap() {
        let id = finding["id"].as_str().unwrap();
        let(s,v)=cm(&f,&format!("findings/{id}/review"),json!({"decision":"CONFIRMED_BY_ENGINEER","rationale":"Reviewed synthetic unresolved investigation","evidence_ids":[],"accept_risk":true,"known_risk":"Required evidence missing; not verified hardware","corrective_action":"Complete manufacturer and physical verification before implementation"})).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let(s,v)=cm(&f,"approve",json!({"run_id":w["runs"][0]["id"],"rationale":"Assessment reviewed with explicit exceptions","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = cw(&f).await;
    assert_eq!(
        w["baselines"][0]["approval_status"],
        "APPROVED_WITH_EXCEPTIONS"
    );
    for endpoint in [
        "runs",
        "findings",
        "functions",
        "dependencies",
        "metrics",
        "baseline",
        "history",
    ] {
        assert_eq!(
            call(&f, "GET", &format!("completeness/{endpoint}"), Value::Null)
                .await
                .0,
            StatusCode::OK
        );
    }
    let w2 = analyze(&f, true).await;
    assert_eq!(w2["findings"][0]["id"], w["findings"][0]["id"]);
    assert_eq!(w2["findings"][0]["review_status"], "PENDING_REVIEW");
    assert!(
        !w2["runs"][1]["reused_function_ids"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    // Upstream M9 modification invalidates M10, but never rewrites frozen outcomes or approval.
    let(s,v)=vm(&f,"assumptions",json!({"requirement_ids":["REQ-001"],"description":"New test-only uncertainty","source":"Synthetic engineer","impact":"Requires analysis refresh","accepted":false}),None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = cw(&f).await;
    assert_eq!(w["metrics"]["status"], "STALE");
    assert_eq!(w["baselines"][0]["approval_status"], "STALE");
    assert_eq!(sw(&f).await["baselines"], before["baselines"]);
}
#[tokio::test]
async fn completeness_closed_inputs_project_isolation_and_prerequisites() {
    let f = fixture().await;
    let w = cw(&f).await;
    assert_eq!(w["prerequisite_met"], false);
    assert_ne!(
        call(
            &f,
            "POST",
            "completeness/analyze",
            json!({"expected_fingerprint":w["fingerprint"],"affected_only":false})
        )
        .await
        .0,
        StatusCode::OK
    );
    let f = completeness_ready().await;
    let w = analyze(&f, false).await;
    let (s, _) = call(
        &f,
        "POST",
        "completeness/analyze",
        json!({"expected_fingerprint":"stale","affected_only":false}),
    )
    .await;
    assert_ne!(s, StatusCode::OK);
    let first = w["findings"][0]["id"].as_str().unwrap();
    let(s,_)=cm(&f,&format!("findings/{first}/review"),json!({"decision":"CONFIRMED_BY_ENGINEER","rationale":"Synthetic review","evidence_ids":["INVENTED"],"accept_risk":false,"known_risk":null,"corrective_action":null})).await;
    assert_ne!(s, StatusCode::OK);
    let(s,_)=cm(&f,"dependencies",json!({"name":"Invented oscillator","target_function_id":null,"category":"CLOCK","selection_id":"SEL-NONEXISTENT","classification":"MANDATORY_EXTERNAL","applicability":"APPLICABLE","condition":"Unknown","implementation_status":"NOT_IMPLEMENTED","implementation_type":"NOT_IMPLEMENTED","implementation_selection_ids":[],"requirement_ids":[],"block_ids":[],"interface_ids":[],"power_rail_ids":[],"evidence_ids":["MADE-UP"],"rationale":"No valid evidence"})).await;
    assert_ne!(s, StatusCode::OK);
    let path = format!(
        "/api/projects/{}/completeness/findings/{first}",
        uuid::Uuid::new_v4()
    );
    assert_ne!(
        request(&f.app, "GET", &path, Value::Null).await.0,
        StatusCode::OK
    );
    f.mode.store(4, Ordering::SeqCst);
    assert_ne!(
        call(&f, "POST", "completeness/analyze-ai", Value::Null)
            .await
            .0,
        StatusCode::OK
    ); // fixture AI emits unrelated research schema
    assert!(
        cw(&f).await["ai_suggestions"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
#[ignore = "Opt-in isolated local completeness integration fixture"]
async fn serve_completeness_fixture() {
    if std::env::var("PCB_COMPLETENESS_FIXTURE").as_deref() != Ok("1") {
        return;
    }
    let file = format!("/private/tmp/pcb-m10-synthetic-{}.db", uuid::Uuid::new_v4());
    let f = completeness_ready_at(&format!("sqlite://{file}?mode=rwc")).await;
    let metadata = json!({"project_id":f.p,"database":file,"port":3140,"synthetic":true});
    std::fs::write("/private/tmp/pcb-m10-fixture.json", metadata.to_string()).unwrap();
    println!("{metadata}");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3140")
        .await
        .unwrap();
    axum::serve(listener, f.app).await.unwrap();
}

#[tokio::test]
async fn exact_manufacturer_classification_edit_and_audit() {
    let f = completeness_ready().await;
    let w = analyze(&f, false).await;
    let e = w["evidence"]
        .as_array()
        .unwrap()
        .iter()
        .find(|e| e["id"].as_str().unwrap().starts_with("CEVID"))
        .unwrap();
    let input = json!({"name":"Synthetic supply evidence review","target_function_id":null,"category":"POWER","selection_id":w["selections"][0]["id"],"classification":"UNKNOWN","applicability":"UNKNOWN","condition":"Review exact variant configuration","implementation_status":"NOT_VERIFIED","implementation_type":"UNKNOWN","implementation_selection_ids":[],"requirement_ids":["REQ-001"],"block_ids":["BLOCK-001"],"interface_ids":[],"power_rail_ids":[],"evidence_ids":[e["id"]],"rationale":"Classify an existing exact manufacturer excerpt without inventing a mandatory circuit"});
    let (s, v) = cm(&f, "dependencies", input.clone()).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let id = v["id"].as_str().unwrap();
    let w = cw(&f).await;
    assert_eq!(w["runs"][0]["status"], "STALE");
    let(s,v)=call(&f,"PATCH",&format!("completeness/dependencies/{id}"),json!({"input":input,"actor":"Test engineer","expected_fingerprint":w["fingerprint"],"expected_revision":1})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(cw(&f).await["dependencies"][0]["revision"], 2);
    let w = analyze(&f, false).await;
    assert_eq!(w["metrics"]["confirmed_missing"], 0);
    assert!(w["runs"][1]["input_snapshot"]["dependencies"].is_array());
}

#[tokio::test]
async fn completeness_immutable_baseline_survives_reopening_database() {
    let file = temp_database::path("pcb-m10-persistence");
    let url = format!("sqlite://{file}?mode=rwc");
    let mut f = completeness_ready_at(&url).await;
    let w = analyze(&f, false).await;
    for finding in w["findings"].as_array().unwrap() {
        let id = finding["id"].as_str().unwrap();
        let(s,v)=cm(&f,&format!("findings/{id}/review"),json!({"decision":"REJECTED_BY_ENGINEER","rationale":"Synthetic workflow rejection only; no product acceptance","evidence_ids":[],"accept_risk":false,"known_risk":null,"corrective_action":null})).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let(s,v)=cm(&f,"approve",json!({"run_id":w["runs"][0]["id"],"rationale":"Synthetic persistence assessment","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let before = cw(&f).await;
    f.app = app(AppState::new(ProjectStore::connect(&url).await.unwrap()));
    let after = cw(&f).await;
    assert_eq!(after["baselines"], before["baselines"]);
    assert_eq!(after["runs"], before["runs"]);
}
