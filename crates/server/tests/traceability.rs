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
        if r.schema["properties"].get("suggested_groups").is_some() {
            let context: Value = serde_json::from_str(r.prompt).unwrap();
            let id = if mode == 1 {
                "CROSS_PROJECT:INVENTED".to_owned()
            } else {
                context["nodes"][0]["artifact_id"]
                    .as_str()
                    .unwrap()
                    .to_owned()
            };
            let mut v = json!({"suggested_groups":[{"name":"Advisory presentation group","artifact_ids":[id]}],"suggested_labels":[],"layout_preferences":"LEFT_TO_RIGHT","rationale":"Presentation-only grouping requires explicit engineer review","referenced_artifact_ids":[id]});
            if mode == 2 {
                v["layout_preferences"] = json!("INVENTED");
            }
            if mode == 3 || mode == 7 {
                v["approved"] = json!(true);
            }
            return Ok(AiResponse {
                text: v.to_string(),
                verification_state: VerificationState::Unverified,
            });
        }
        if r.schema["properties"].get("suggested_function").is_some() {
            return Ok(AiResponse{text:json!({"category":"OTHER","related_selection_ids":if mode==7 {json!(["INVENTED"])}else{json!([])},"related_block_ids":[],"related_requirement_ids":[],"suggested_function":"Synthetic advisory investigation","rationale":"Software test only; no hardware claim","evidence_ids":[],"confidence":"LOW","recommended_investigation":"Review exact supporting implementation"}).to_string(),verification_state:VerificationState::Unverified});
        }
        if r.schema["properties"].get("relationship_type").is_some() {
            if mode == 10 {
                tokio::time::sleep(std::time::Duration::from_secs(31)).await;
            }
            let nodes = context["nodes"].as_array().unwrap();
            let a = nodes
                .iter()
                .find(|n| n["artifact_type"] == "REQUIREMENT")
                .unwrap();
            let b = nodes
                .iter()
                .find(|n| n["artifact_type"] == "COMPONENT_SELECTION")
                .unwrap();
            return Ok(AiResponse{text:json!({"source_node_id":if mode==7 {json!("INVENTED")}else{a["id"].clone()},"target_node_id":b["id"],"relationship_type":if mode==9{"INVALID"}else{"RELATED_TO"},"rationale":"Synthetic advisory association only","evidence_ids":if mode==8{json!(["INVENTED"])}else{json!([])},"confidence":"LOW"}).to_string(),verification_state:VerificationState::Unverified});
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

async fn traceability_ready() -> Fixture {
    traceability_ready_at("sqlite::memory:").await
}
async fn traceability_ready_at(url: &str) -> Fixture {
    let f = completeness_ready_at(url).await;
    let w = analyze(&f, false).await;
    for finding in w["findings"].as_array().unwrap() {
        let id = finding["id"].as_str().unwrap();
        let(s,v)=cm(&f,&format!("findings/{id}/review"),json!({"decision":"CONFIRMED_BY_ENGINEER","rationale":"Synthetic traceability prerequisite assessment","evidence_ids":[],"accept_risk":true,"known_risk":"Unknown manufacturer/system evidence retained","corrective_action":"Obtain exact data and complete hardware verification"})).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let(s,v)=cm(&f,"approve",json!({"run_id":w["runs"][0]["id"],"rationale":"Synthetic assessment reviewed with explicit exceptions","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    f
}
async fn tw(f: &Fixture) -> Value {
    let (s, v) = call(f, "GET", "traceability/workspace", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    v
}
async fn tm(f: &Fixture, path: &str, input: Value, revision: Option<i64>) -> (StatusCode, Value) {
    let w = tw(f).await;
    call(f,"POST",&format!("traceability/{path}"),json!({"input":input,"actor":"Synthetic traceability engineer","expected_fingerprint":w["fingerprint"],"expected_review_stamp":w["review_stamp"],"expected_revision":revision})).await
}
#[tokio::test]
async fn authoritative_graph_matrix_paths_impact_export_and_approval() {
    let f = traceability_ready().await;
    let upstream = sw(&f).await["baselines"].clone();
    let w = tw(&f).await;
    assert_eq!(
        w["prerequisite_met"], true,
        "{}",
        w["assessment"]["graph"]["baseline_context"]
    );
    assert_eq!(
        w["assessment"]["matrix"].as_array().unwrap().len(),
        vw(&f).await["requirements"].as_array().unwrap().len()
    );
    assert!(
        !w["assessment"]["graph"]["edges"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    // Existing source records are projected, never copied into new manual links.
    assert!(w["relationships"].as_array().unwrap().is_empty());
    let again = tw(&f).await;
    assert_eq!(again["assessment"]["graph"], w["assessment"]["graph"]);
    for endpoint in [
        "graph",
        "matrix",
        "coverage",
        "issues",
        "baseline",
        "history",
        "impact/history",
        "artifacts/REQUIREMENT/REQ-001",
        "forward/REQUIREMENT/REQ-001?depth=8&limit=100",
    ] {
        let (s, v) = call(&f, "GET", &format!("traceability/{endpoint}"), Value::Null).await;
        assert_eq!(s, StatusCode::OK, "{endpoint}: {v}");
    }
    let node = w["assessment"]["graph"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["artifact_type"] == "COMPONENT_SELECTION")
        .unwrap();
    let(s,v)=tm(&f,"impact/analyze",json!({"source_node_id":node["id"],"source_version":node["artifact_version"],"proposed_change_type":"COMPONENT_CHANGE","proposed_change_description":"Replace synthetic ADC/module; preview only","analysis_depth":8}),None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let impact_id = v["id"].as_str().unwrap();
    let w = tw(&f).await;
    assert!(
        w["impacts"][0]["affected_requirements"]
            .as_array()
            .unwrap()
            .iter()
            .any(|id| id == "REQ-001")
    );
    assert_eq!(
        tm(
            &f,
            &format!("impact/{impact_id}/review"),
            json!({"rationale":"Review synthetic impact without executing it"}),
            None
        )
        .await
        .0,
        StatusCode::OK
    );
    for format in ["json", "csv"] {
        let (s, v) = call(
            &f,
            "GET",
            &format!("traceability/export?format={format}&report=matrix"),
            Value::Null,
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
        assert!(v["content"].as_str().unwrap().contains("REQ-001"));
        assert!(v["content"].as_str().unwrap().contains("project_id"));
        assert!(!v.to_string().contains("api_key"));
    }
    let w = tw(&f).await;
    for issue in w["assessment"]["issues"].as_array().unwrap() {
        let(s,v)=tm(&f,"issues/review",json!({"issue_id":issue["id"],"status":"ACCEPTED_RISK","rationale":"Synthetic traceability exception remains visible","known_risk":"Incomplete links do not prove correct hardware","corrective_action":"Review source records before implementation"}),None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let(s,v)=tm(&f,"approve",json!({"rationale":"Reviewed synthetic traceability assessment with retained exceptions","acknowledged":true}),None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = tw(&f).await;
    assert!(
        w["baselines"][0]["approval_status"]
            .as_str()
            .unwrap()
            .starts_with("APPROVED")
    );
    assert_eq!(sw(&f).await["baselines"], upstream);
}
#[tokio::test]
async fn proposed_links_review_versions_duplicates_isolation_and_staleness() {
    let f = traceability_ready().await;
    let w = tw(&f).await;
    let nodes = w["assessment"]["graph"]["nodes"].as_array().unwrap();
    let a = nodes
        .iter()
        .find(|n| n["artifact_type"] == "REQUIREMENT")
        .unwrap();
    let b = nodes
        .iter()
        .find(|n| n["artifact_type"] == "COMPONENT_SELECTION")
        .unwrap();
    let input = json!({"source_node_id":a["id"],"target_node_id":b["id"],"source_version":a["artifact_version"],"target_version":b["artifact_version"],"relationship_type":"RELATED_TO","evidence_ids":[],"rationale":"Explicit review-only association; not verification"});
    let (s, v) = tm(&f, "relationships", input.clone(), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let id = v["id"].as_str().unwrap();
    assert_ne!(
        tm(&f, "relationships", input.clone(), None).await.0,
        StatusCode::OK
    );
    let w = tw(&f).await;
    assert!(
        w["assessment"]["graph"]["edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["id"] == id && e["review_status"] == "PENDING_REVIEW")
    );
    assert_eq!(
        tm(
            &f,
            &format!("relationships/{id}/review"),
            json!({"status":"APPROVED","rationale":"Engineer approved association only"}),
            Some(1)
        )
        .await
        .0,
        StatusCode::OK
    );
    assert_ne!(
        tm(
            &f,
            &format!("relationships/{id}/review"),
            json!({"status":"SYSTEM_DERIVED","rationale":"Forbidden status assignment"}),
            Some(1)
        )
        .await
        .0,
        StatusCode::OK
    );
    let mut wrong = input.clone();
    wrong["source_version"] = json!("old");
    wrong["relationship_type"] = json!("POWERED_BY");
    assert_ne!(tm(&f, "relationships", wrong, None).await.0, StatusCode::OK);
    let (s, v) = request(
        &f.app,
        "GET",
        &format!("/api/projects/{}/traceability/graph", uuid::Uuid::new_v4()),
        Value::Null,
    )
    .await;
    assert_ne!(s, StatusCode::OK, "{v}");
    assert_ne!(
        call(
            &f,
            "GET",
            "traceability/forward/REQUIREMENT/REQ-001?depth=99",
            Value::Null
        )
        .await
        .0,
        StatusCode::OK
    );
    let(s,v)=vm(&f,"assumptions",json!({"requirement_ids":["REQ-001"],"description":"New upstream assumption invalidates traceability","source":"Synthetic change","impact":"Reassess links","accepted":false}),None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let current = tw(&f).await;
    assert_eq!(current["assessment"]["graph"]["status"], "STALE");
    assert_eq!(
        current["assessment"]["matrix"][0]["traceability_status"],
        "STALE"
    );
}
#[tokio::test]
#[ignore = "Opt-in isolated local traceability integration fixture"]
async fn serve_traceability_fixture() {
    if std::env::var("PCB_TRACEABILITY_FIXTURE").as_deref() != Ok("1") {
        return;
    }
    let file = format!("/private/tmp/pcb-m11-synthetic-{}.db", uuid::Uuid::new_v4());
    let f = traceability_ready_at(&format!("sqlite://{file}?mode=rwc")).await;
    let meta = json!({"project_id":f.p,"database":file,"port":3141,"synthetic":true});
    std::fs::write("/private/tmp/pcb-m11-fixture.json", meta.to_string()).unwrap();
    println!("{meta}");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3141")
        .await
        .unwrap();
    axum::serve(listener, f.app).await.unwrap();
}

#[tokio::test]
async fn ai_advisory_schema_references_errors_and_no_approval() {
    let f = traceability_ready().await;
    let before = tw(&f).await;
    let source = before["assessment"]["graph"]["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["artifact_type"] == "REQUIREMENT")
        .unwrap()["id"]
        .clone();
    for mode in [4, 5, 6, 7, 8, 9] {
        f.mode.store(mode, Ordering::SeqCst);
        let (s, v) = tm(&f, "analyze-ai", json!({"focus_node_id":source}), None).await;
        assert_ne!(s, StatusCode::OK, "{v}");
        assert!(tw(&f).await["relationships"].as_array().unwrap().is_empty());
    }
    f.mode.store(0, Ordering::SeqCst);
    let (s, v) = tm(&f, "analyze-ai", json!({"focus_node_id":source}), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = tw(&f).await;
    assert_eq!(w["relationships"][0]["origin"], "AI_SUGGESTED");
    assert!(
        w["assessment"]["graph"]["edges"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["id"] == v["id"] && e["review_status"] == "PENDING_REVIEW")
    );
    assert!(w["baselines"].as_array().unwrap().is_empty());
    assert_eq!(
        w["assessment"]["matrix"][0]["verification_outcomes"],
        before["assessment"]["matrix"][0]["verification_outcomes"]
    );
    assert_ne!(
        tm(&f, "analyze-ai", json!({"focus_node_id":source}), None)
            .await
            .0,
        StatusCode::OK
    ); // duplicate
}

#[tokio::test]
async fn immutable_traceability_baseline_reopens_versions_and_exports_historical_snapshot() {
    let file = temp_database::path("pcb-m11-persistence");
    let url = format!("sqlite://{file}?mode=rwc");
    let mut f = traceability_ready_at(&url).await;
    let w = tw(&f).await;
    for issue in w["assessment"]["issues"].as_array().unwrap() {
        let(s,v)=tm(&f,"issues/review",json!({"issue_id":issue["id"],"status":"ACCEPTED_RISK","rationale":"Synthetic retained traceability exception","known_risk":"Coverage does not prove correct hardware","corrective_action":"Complete engineering record review"}),None).await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let (s, v) = tm(
        &f,
        "approve",
        json!({"rationale":"Reviewed synthetic snapshot version one","acknowledged":true}),
        None,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let before = tw(&f).await;
    f.app = app(AppState::new(ProjectStore::connect(&url).await.unwrap()));
    let after = tw(&f).await;
    assert_eq!(after["baselines"], before["baselines"]);
    assert_eq!(
        tm(
            &f,
            "approve",
            json!({"rationale":"Reviewed synthetic snapshot second version","acknowledged":true}),
            None
        )
        .await
        .0,
        StatusCode::OK
    );
    let w = tw(&f).await;
    assert_eq!(w["baselines"][0]["id"], w["baselines"][1]["id"]);
    assert_eq!(w["baselines"][0]["approval_status"], "SUPERSEDED");
    assert_eq!(w["baselines"][1]["version"], 2);
    let(s,v)=vm(&f,"assumptions",json!({"requirement_ids":["REQ-001"],"description":"Synthetic source change after traceability approval","source":"Software fixture","impact":"Stale graph","accepted":false}),None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = tw(&f).await;
    assert_eq!(w["baselines"][1]["approval_status"], "STALE");
    let (s, v) = call(
        &f,
        "GET",
        "traceability/export?format=json&report=matrix&baseline_version=1",
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let content: Value = serde_json::from_str(v["content"].as_str().unwrap()).unwrap();
    assert_eq!(
        content["metadata"]["export_scope"],
        "IMMUTABLE_BASELINE_SNAPSHOT"
    );
    assert_eq!(content["metadata"]["baseline_version"], 1);
    assert_eq!(
        content["records"],
        before["baselines"][0]["assessment"]["matrix"]
    );
    let (s, v) = call(
        &f,
        "GET",
        "traceability/export?format=json&report=matrix",
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let content: Value = serde_json::from_str(v["content"].as_str().unwrap()).unwrap();
    assert_eq!(content["metadata"]["baseline_version"], Value::Null);
    assert_eq!(content["metadata"]["traceability_status"], "STALE");
}

#[path = "support/diagrams_flow.rs"]
mod diagram_tests;

#[path = "support/assistant_flow.rs"]
mod assistant_tests;
