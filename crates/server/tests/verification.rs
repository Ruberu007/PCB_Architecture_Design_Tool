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
    let (f, _) = if url == "sqlite::memory:" {
        component_ready(true).await
    } else {
        component_ready_at(true, url).await
    };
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
#[tokio::test]
async fn plans_runs_coverage_reviews_exceptions_baseline_and_staleness() {
    let file = temp_database::path("pcb-m9-persistence");
    let url = format!("sqlite://{file}?mode=rwc");
    let mut f = verification_ready_at(&url).await;
    let upstream = pw(&f).await["fingerprint"].clone();
    generate_plans(&f).await;
    let w = vw(&f).await;
    assert_eq!(
        w["plans"].as_array().unwrap().len(),
        w["requirements"].as_array().unwrap().len()
    );
    // Draft plans are executed honestly as NOT VERIFIED.
    let w = run_verify(&f, false).await;
    assert_eq!(w["runs"][0]["status"], "COMPLETED");
    assert_eq!(w["results"][0]["outcome"], "NOT_VERIFIED");
    assert_eq!(w["coverage"]["evaluation_percent"], 100.0);
    let plan = &w["plans"][0];
    let mut input = plan["input"].clone();
    input["status"] = json!("REVIEWED");
    input["planned_checks"][0]["selection_ids"] = json!([w["selections"][0]["id"]]);
    let (s, v) = vm(
        &f,
        &format!("plans/{}", plan["id"].as_str().unwrap()),
        input,
        Some(1),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(vw(&f).await["results"][0]["execution_state"], "STALE");
    let w = run_verify(&f, false).await;
    let run = w["runs"].as_array().unwrap().last().unwrap();
    let(s,_)=call(&f,"POST","verification/approve",json!({"run_id":run["id"],"expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"actor":"Test engineer","rationale":"Premature test approval","acknowledged":true})).await;
    assert_ne!(s, StatusCode::OK);
    for result in w["results"].as_array().unwrap() {
        let (s,v)=vm(&f,"review",json!({"verification_id":result["id"],"issue_id":null,"requirement_ids":[result["requirement_id"]],"action":"EXCEPTION","rationale":"Synthetic retained unknown; no verified product claim","known_risk":"Capability and physical evidence remain incomplete","corrective_action":"Retrieve exact evidence and execute appropriate hardware tests"}),None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let w = vw(&f).await;
    let(s,v)=call(&f,"POST","verification/approve",json!({"run_id":run["id"],"expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"actor":"Test engineer","rationale":"Reviewed synthetic report with explicit unresolved exceptions","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    // Reopen through a new application state; outcomes and frozen approval survive.
    let reopened = ProjectStore::connect(&url).await.unwrap();
    f.app = app(AppState::new(reopened));
    let before = vw(&f).await;
    let (status, frozen_inputs) = call(
        &f,
        "GET",
        &format!("verification/runs/{}/inputs", run["id"].as_str().unwrap()),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        frozen_inputs
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["kind"] == "requirement")
    );
    assert!(
        frozen_inputs
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["kind"] == "trust_policy")
    );
    assert_eq!(
        before["baselines"][0]["run"]["results"][0]["outcome"],
        "NOT_VERIFIED"
    );
    assert_eq!(
        before["baselines"][0]["approval_status"],
        "APPROVED_WITH_EXCEPTIONS"
    );
    let (s, history) = call(&f, "GET", "verification/history", Value::Null).await;
    assert_eq!(s, StatusCode::OK);
    assert!(history.as_array().unwrap().len() >= 5);
    let result = &before["results"][0];
    let(s,v)=vm(&f,"review",json!({"verification_id":result["id"],"issue_id":null,"requirement_ids":[result["requirement_id"]],"action":"REQUEST_REVERIFICATION","rationale":"Additional evidence is required for this synthetic result","known_risk":null,"corrective_action":null}),None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let after = vw(&f).await;
    assert_eq!(after["baselines"][0]["approval_status"], "STALE");
    assert_eq!(after["coverage"]["evaluated"], 0);
    let w = run_verify(&f, true).await;
    assert!(
        !w["results"][0]["limitations"]
            .as_array()
            .unwrap()
            .iter()
            .any(|v| v.as_str().unwrap().contains("reused"))
    );
    assert_eq!(pw(&f).await["fingerprint"], upstream);
}
#[tokio::test]
async fn guarded_inputs_invalid_links_and_project_isolation() {
    let f = verification_ready().await;
    generate_plans(&f).await;
    let w = vw(&f).await;
    let plan = &w["plans"][0];
    let mut bad = plan["input"].clone();
    bad["planned_checks"] = json!([]);
    assert_ne!(
        vm(
            &f,
            &format!("plans/{}", plan["id"].as_str().unwrap()),
            bad,
            Some(1)
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_ne!(vm(&f,"links",json!({"requirement_id":"REQ-999","implementation_type":"COMPONENT_SELECTION","implementation_id":"SEL-001","relationship":"IMPLEMENTS","evidence_ids":[],"rationale":"Wrong project requirement must fail"}),None).await.0,StatusCode::OK);
    let (s, _) = call(
        &f,
        "POST",
        "verification/run",
        json!({"expected_fingerprint":"stale","requirement_ids":[],"affected_only":false}),
    )
    .await;
    assert_eq!(s, StatusCode::CONFLICT);
    let other = uuid::Uuid::new_v4();
    let (s, _) = request(
        &f.app,
        "GET",
        &format!("/api/projects/{other}/verification/workspace"),
        Value::Null,
    )
    .await;
    assert_ne!(s, StatusCode::OK);
    let (_, run) = call(&f, "GET", "verification/runs/VRUN-999", Value::Null).await;
    assert!(run.get("error").is_some());
}
#[tokio::test]
async fn manual_test_evidence_requires_review_exact_conditions_and_subject_revision() {
    let f = verification_ready().await;
    generate_plans(&f).await;
    let w = vw(&f).await;
    let plan = &w["plans"][0];
    let req = plan["input"]["requirement_id"].clone();
    let mut input = plan["input"].clone();
    input["method"] = json!("TEST");
    input["status"] = json!("REVIEWED");
    input["planned_checks"][0]["conditions"]["notes"] =
        json!("Synthetic test procedure under explicit controlled conditions");
    let conditions = input["planned_checks"][0]["conditions"].clone();
    let (s, v) = vm(
        &f,
        &format!("plans/{}", plan["id"].as_str().unwrap()),
        input.clone(),
        Some(1),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let refs = &w["baseline_refs"];
    let measurement = json!({"requirement_ids":[req],"parameter":input["planned_checks"][0]["parameter"],"evidence_type":"TEST_REPORT","method":"TEST","scope":input["scope"],"description":"Synthetic software record, not a real hardware test","value":input["planned_checks"][0]["expected"],"unit":input["planned_checks"][0]["unit"],"conditions":conditions,"date":"2026-10-22","engineer":"Synthetic test engineer","subject_baseline":format!("{}@{}",refs["component_baseline_id"].as_str().unwrap(),refs["component_baseline_version"].as_i64().unwrap()),"report_reference":"SYNTHETIC-REPORT-001","attachment_reference":null,"performed":true});
    let (s, v) = vm(&f, "evidence", measurement.clone(), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let eid = v["id"].as_str().unwrap();
    assert_eq!(
        run_verify(&f, false).await["results"][0]["outcome"],
        "NOT_VERIFIED"
    );
    let w = vw(&f).await;
    let(s,v)=call(&f,"POST",&format!("verification/evidence/{eid}/review"),json!({"expected_fingerprint":w["fingerprint"],"expected_revision":1,"status":"REVIEWED","rationale":"Reviewed explicitly synthetic performed test metadata","actor":"Synthetic reviewer"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = run_verify(&f, false).await;
    assert_eq!(w["results"][0]["outcome"], "PASS");
    assert!(w["results"][0]["evidence_ids"].as_array().unwrap().len() == 1);
    let mut changed = measurement.clone();
    changed["subject_baseline"] = json!("COMPBASE-foreign@1");
    assert_ne!(
        vm(&f, &format!("evidence/{eid}"), changed, Some(2)).await.0,
        StatusCode::OK
    );
    let mut changed = measurement;
    changed["conditions"]["operating_mode"] = json!("Different unverified condition");
    let (s, v) = vm(&f, &format!("evidence/{eid}"), changed, Some(2)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(
        run_verify(&f, true).await["results"][0]["outcome"],
        "NOT_VERIFIED"
    );
}
struct VerificationAi(Arc<AtomicUsize>);
#[async_trait]
impl AiProvider for VerificationAi {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn structured(&self, r: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        let mode = self.0.load(Ordering::SeqCst);
        if mode == 5 {
            return Err(ProviderError::Timeout);
        }
        if mode == 6 {
            return Err(ProviderError::Authentication);
        }
        let context: Value = serde_json::from_str(r.prompt).unwrap();
        let mut v = json!({"requirement_id":context["requirement"]["id"],"suggested_methods":["ANALYSIS"],"suggested_checks":["Inspect current electrical evidence"],"missing_information":["Physical test data absent"],"evidence_requirements":[],"engineering_risks":[],"explanation":"Advice only, not a verification result","evidence_ids":[]});
        match mode {
            1 => v["outcome"] = json!("PASS"),
            2 => v["evidence_ids"] = json!(["CEVID-INVENTED"]),
            3 => v["requirement_id"] = json!("REQ-INVENTED"),
            4 => {
                return Ok(AiResponse {
                    text: "{".into(),
                    verification_state: VerificationState::Unverified,
                });
            }
            _ => {}
        }
        Ok(AiResponse {
            text: v.to_string(),
            verification_state: VerificationState::Unverified,
        })
    }
}
#[tokio::test]
async fn ai_advice_is_closed_scoped_and_cannot_override_outcomes() {
    let mut f = verification_ready().await;
    generate_plans(&f).await;
    let original = run_verify(&f, false).await["results"].clone();
    let mode = Arc::new(AtomicUsize::new(0));
    f.app = app(AppState::with_provider(
        f.store.clone(),
        ProviderConfig {
            provider: ProviderKind::OpenAiCompatible,
            base_url: "http://127.0.0.1:1/v1".into(),
            model: "MOCK-VERIFICATION-NO-PAID-CALLS".into(),
            structured_output: Default::default(),
            api_mode: Default::default(),
            request_timeout_seconds: 180,
            test_max_output_tokens: 4096,
        },
        Arc::new(VerificationAi(mode.clone())),
    ));
    let req = vw(&f).await["requirements"][0]["id"].clone();
    let (s, v) = call(
        &f,
        "POST",
        "verification/analyze-ai",
        json!({"requirement_id":req}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    for n in 1..=6 {
        mode.store(n, Ordering::SeqCst);
        let (s, _) = call(
            &f,
            "POST",
            "verification/analyze-ai",
            json!({"requirement_id":req}),
        )
        .await;
        assert_ne!(s, StatusCode::OK);
    }
    assert_eq!(vw(&f).await["results"], original);
}
/// Opt-in local integration harness. Always creates its own disposable synthetic database.
#[tokio::test]
#[ignore = "Starts a local synthetic verification fixture server; opt-in only"]
async fn serve_verification_fixture() {
    assert_eq!(
        std::env::var("PCB_VERIFICATION_FIXTURE").as_deref(),
        Ok("1")
    );
    let file = format!("/private/tmp/pcb-m9-synthetic-{}.db", uuid::Uuid::new_v4());
    let f = verification_ready_at(&format!("sqlite://{file}?mode=rwc")).await;
    std::fs::write(
        "/private/tmp/pcb-m9-fixture.json",
        json!({"project_id":f.p,"database":file,"synthetic_only":true}).to_string(),
    )
    .unwrap();
    println!(
        "SYNTHETIC SOFTWARE TEST ONLY: project={}, database={file}; no real manufacturer specifications or measurements",
        f.p
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3139")
        .await
        .unwrap();
    axum::serve(listener, f.app).await.unwrap();
}

#[tokio::test]
async fn supplemental_criteria_require_a_current_approved_requirement_target() {
    let f = verification_ready().await;
    for (title, value, unit) in [
        ("ADC resolution", 16., "bit"),
        ("ADC sampling 200 kSPS per channel", 200., "kS/s"),
    ] {
        let (status,v)=call(&f,"POST","requirements",json!({"content":{"category":"PROCESSING","title":title,"description":title,"requirement_type":"NUMERIC","target":{"kind":"NUMBER","value":value},"unit":unit,"minimum":null,"maximum":null,"tolerance":null,"priority":"MANDATORY"}})).await;
        assert_eq!(status, StatusCode::CREATED, "{v}");
        let requirement = v["requirements"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["content"]["title"] == title)
            .unwrap();
        let (status, v) = call(
            &f,
            "POST",
            &format!(
                "requirements/{}/approve",
                requirement["id"].as_str().unwrap()
            ),
            json!({"expected_revision":requirement["revision"]}),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "{v}");
    }
    generate_plans(&f).await;
    let w = vw(&f).await;
    let resolution = w["requirements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["content"]["title"] == "ADC resolution")
        .unwrap();
    let sampling = w["requirements"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["content"]["title"] == "ADC sampling 200 kSPS per channel")
        .unwrap();
    let original = w["plans"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["input"]["requirement_id"] == sampling["id"])
        .unwrap();
    let mut input = original["input"].clone();
    let check = input["planned_checks"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["key"] == "ADC_RESOLUTION")
        .unwrap();
    check["expected"] = json!({"kind":"NUMERIC","minimum":17.,"typical":null,"maximum":17.});
    check["unit"] = json!("bit");
    check["operation"] = json!("AT_LEAST");
    check["requirement_ids"] = json!([sampling["id"], resolution["id"]]);
    assert_ne!(
        vm(
            &f,
            &format!("plans/{}", original["id"].as_str().unwrap()),
            input.clone(),
            Some(1)
        )
        .await
        .0,
        StatusCode::OK
    );
    let check = input["planned_checks"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|c| c["key"] == "ADC_RESOLUTION")
        .unwrap();
    check["expected"] = json!({"kind":"NUMERIC","minimum":16.,"typical":null,"maximum":16.});
    let (status, v) = vm(
        &f,
        &format!("plans/{}", original["id"].as_str().unwrap()),
        input,
        Some(1),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{v}");
}
