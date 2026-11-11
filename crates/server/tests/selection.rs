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
#[tokio::test]
async fn quantity_allocations_waivers_baseline_versions_and_audit() {
    let f = selection_ready().await;
    let upstream = pw(&f).await["fingerprint"].clone();
    let id = create_choice(&f).await;
    let w = sw(&f).await;
    assert_eq!(w["validation"]["summary"]["physical_components"], 2);
    assert_eq!(w["validation"]["can_approve"], false);
    let evidence = w["candidates"]["parameters"][0]["evidence"]["id"].clone();
    let(s,out)=selection_mutate(&f,"allocations",None,json!({"selection_id":id,"block_id":"BLOCK-001","allocation_type":"INTEGRATED_FUNCTION","status":"IMPLEMENTED","capability_description":"Explicit synthetic test allocation; no channel coverage inference","rationale":"Test reviewed capability mapping","evidence_ids":[evidence]}),None).await;
    assert_eq!(s, StatusCode::OK, "{out}");
    let w = sw(&f).await;
    assert_eq!(w["validation"]["summary"]["physical_components"], 2);
    assert_eq!(w["validation"]["completeness"][0]["status"], "IMPLEMENTED");
    let(s,_)=call(&f,"POST","component-selection/approve",json!({"expected_fingerprint":w["fingerprint"],"rationale":"Premature approval","actor":"Test","acknowledged":true})).await;
    assert_ne!(s, StatusCode::OK);
    waive_current(&f).await;
    let (s, v) = call(&f, "POST", "component-selection/validate", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["can_approve"], true);
    let w = sw(&f).await;
    let(s,v)=call(&f,"POST","component-selection/approve",json!({"expected_fingerprint":w["fingerprint"],"rationale":"Explicit test approval with retained exceptions","actor":"Test engineer","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = sw(&f).await;
    assert_eq!(
        w["baselines"][0]["approval_status"],
        "APPROVED_WITH_EXCEPTIONS"
    );
    assert_eq!(w["baselines"][0]["version"], 1);
    assert_eq!(w["baselines"][0]["selections"][0]["input"]["quantity"], 2);
    let mut input = w["selections"][0]["input"].clone();
    input["quantity"] = json!(3);
    input["reference_designators"] = json!(["U1", "U2", "U3"]);
    let (s, out) = selection_mutate(&f, "selections", Some(&id), input, Some(1)).await;
    assert_eq!(s, StatusCode::OK, "{out}");
    let w = sw(&f).await;
    assert_eq!(w["baselines"][0]["approval_status"], "STALE");
    assert_eq!(w["validation"]["summary"]["physical_components"], 3);
    assert_eq!(w["validation"]["can_approve"], false);
    let allocation = &w["allocations"][0];
    let (s, v) = selection_mutate(
        &f,
        "allocations",
        Some(allocation["id"].as_str().unwrap()),
        allocation["input"].clone(),
        Some(1),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    waive_current(&f).await;
    call(&f, "POST", "component-selection/validate", Value::Null).await;
    let w = sw(&f).await;
    let(s,v)=call(&f,"POST","component-selection/approve",json!({"expected_fingerprint":w["fingerprint"],"rationale":"Second explicit revision with changed quantity","actor":"Test engineer","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = sw(&f).await;
    assert_eq!(w["baselines"][0]["selections"][0]["input"]["quantity"], 2);
    assert_eq!(w["baselines"][1]["selections"][0]["input"]["quantity"], 3);
    assert_eq!(w["baselines"][0]["approval_status"], "SUPERSEDED");
    assert_eq!(pw(&f).await["fingerprint"], upstream);
    let (s, history) = call(&f, "GET", "component-selection/history", Value::Null).await;
    assert_eq!(s, StatusCode::OK);
    assert!(
        history
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["action"] == "APPROVE")
    );
    assert!(history.as_array().unwrap().iter().all(|e| {
        e["actor"]
            .as_str()
            .unwrap()
            .starts_with("LOCAL_UNAUTHENTICATED:")
    }));
}
#[tokio::test]
async fn selection_guards_reject_duplicates_invalid_quantity_evidence_and_scope() {
    let f = selection_ready().await;
    let mut input = choice();
    input["quantity"] = json!(0);
    assert_ne!(
        selection_mutate(&f, "selections", None, input, None)
            .await
            .0,
        StatusCode::OK
    );
    let mut input = choice();
    input["evidence_ids"] = json!(["INVENTED"]);
    assert_ne!(
        selection_mutate(&f, "selections", None, input, None)
            .await
            .0,
        StatusCode::OK
    );
    let id = create_choice(&f).await;
    let w = sw(&f).await;
    let input = w["selections"][0]["input"].clone();
    assert_ne!(
        selection_mutate(&f, "selections", None, input.clone(), None)
            .await
            .0,
        StatusCode::OK
    );
    assert_ne!(
        selection_mutate(&f, "selections", Some(&id), input, Some(99))
            .await
            .0,
        StatusCode::OK
    );
    let(s,v)=selection_mutate(&f,"allocations",None,json!({"selection_id":id,"block_id":"BLOCK-999","allocation_type":"PRIMARY","status":"IMPLEMENTED","capability_description":"Unknown project block","rationale":"Test invalid allocation","evidence_ids":[]}),None).await;
    assert_ne!(s, StatusCode::OK, "{v}");
    let other = uuid::Uuid::new_v4();
    assert_eq!(
        request(
            &f.app,
            "GET",
            &format!("/api/projects/{other}/component-selection/workspace"),
            Value::Null
        )
        .await
        .0,
        StatusCode::NOT_FOUND
    );
    let(s,_)=selection_mutate(&f,"issue-reviews",None,json!({"issue_key":w["validation"]["issues"][0]["key"],"status":"RESOLVED","rationale":"Cannot conceal rule failure"}),None).await;
    assert_ne!(s, StatusCode::OK);
    let(s,_)=call(&f,"POST","component-selection/approve",json!({"expected_fingerprint":w["fingerprint"],"rationale":"No acknowledgment","actor":"Test","acknowledged":false})).await;
    assert_ne!(s, StatusCode::OK);
}
async fn add_variant(f: &Fixture) {
    let mut input = component_input();
    input["manufacturer_part_number"] = json!("TEST-7-R2");
    input["product_url"] = json!("https://www.ti.com/variant-r2.html");
    let (s, v) = call(
        f,
        "POST",
        "components/import",
        json!({"functional_block_id":"BLOCK-001","component":input}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = finish(f).await;
    assert_eq!(w["components"][1]["identity_status"], "IDENTITY_CONFIRMED");
    let(s,v)=call(f,"POST","component-candidates/CAND-002/review",json!({"expected_revision":1,"status":"NEEDS_INVESTIGATION","rationale":"Actual synthetic variant identity; specs unresolved"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    for id in ["COMP-001", "COMP-002"] {
        let (s, v) = call(
            f,
            "POST",
            &format!("components/{id}/evaluate"),
            json!({"functional_block_id":"BLOCK-001"}),
        )
        .await;
        assert_eq!(s, StatusCode::OK, "{v}");
    }
    let w = component_workspace(f).await;
    let(s,v)=call(f,"POST","component-candidate-baselines",json!({"expected_fingerprint":w["fingerprint"],"rationale":"Reviewed both synthetic variants for alternatives"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
}
#[tokio::test]
async fn alternatives_replacement_and_upstream_change_preserve_decision_history() {
    let f = selection_ready().await;
    add_variant(&f).await;
    let id = create_choice(&f).await;
    let alternative = json!({"selection_id":id,"component_id":"COMP-002","status":"PROPOSED","classification":"NOT_VERIFIED","substitution_constraints":["Pinout, package and firmware require investigation"],"evidence_ids":[],"rationale":"Preserve an unresolved alternative without a drop-in claim"});
    let (s, v) = selection_mutate(&f, "alternatives", None, alternative.clone(), None).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_ne!(
        selection_mutate(&f, "alternatives", None, alternative.clone(), None)
            .await
            .0,
        StatusCode::OK
    );
    let aid = v["id"].as_str().unwrap();
    let mut proposed = alternative.clone();
    proposed["status"] = json!("APPROVED_ALTERNATIVE");
    proposed["classification"] = json!("DROP_IN_CANDIDATE");
    assert_ne!(
        selection_mutate(&f, "alternatives", Some(aid), proposed.clone(), Some(1))
            .await
            .0,
        StatusCode::OK
    );
    proposed["classification"] = json!("NOT_VERIFIED");
    let (s, v) = selection_mutate(&f, "alternatives", Some(aid), proposed, Some(1)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = sw(&f).await;
    assert!(
        w["validation"]["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["key"].as_str().unwrap().starts_with("SUBSTITUTION:"))
    );
    let mut input = w["selections"][0]["input"].clone();
    input["component_id"] = json!("COMP-002");
    input["evidence_ids"] = json!([]);
    assert_ne!(
        selection_mutate(&f, "selections", Some(&id), input.clone(), Some(1))
            .await
            .0,
        StatusCode::OK
    );
    let(s,v)=call(&f,"POST",&format!("component-selection/replace/{id}"),json!({"input":input,"expected_revision":1,"expected_fingerprint":w["fingerprint"],"actor":"Test replacement engineer"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_ne!(v["id"], id);
    let w = sw(&f).await;
    assert_eq!(w["selections"][0]["input"]["status"], "SUPERSEDED");
    assert_eq!(w["selections"][1]["input"]["component_id"], "COMP-002");
    assert_eq!(w["validation"]["summary"]["physical_components"], 2);
    assert!(
        w["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["input"]["decision_type"] == "CHANGE_COMPONENT")
    );
    let mut load = pw(&f).await["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == "LOAD-001")
        .unwrap()
        .clone();
    load["entity"]["input"]["assumptions"] = json!(["Changed upstream power assumption"]);
    let(s,v)=call(&f,"PATCH","power-records/LOAD-001",json!({"entity":load["entity"],"expected_revision":load["revision"],"rationale":"Synthetic upstream invalidation"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = sw(&f).await;
    assert_eq!(w["prerequisite_met"], false);
    assert!(
        w["validation"]["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["key"] == "PREREQUISITES")
    );
}
struct SelectionReviewAi(Arc<AtomicUsize>);
#[async_trait]
impl AiProvider for SelectionReviewAi {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Ok(ConnectionTest {
            connected: true,
            message: "Synthetic selection review provider",
        })
    }
    async fn structured(&self, r: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        let mode = self.0.load(Ordering::SeqCst);
        if mode == 4 {
            return Err(ProviderError::Timeout);
        }
        if mode == 5 {
            return Err(ProviderError::Authentication);
        }
        let context: Value = serde_json::from_str(r.prompt).unwrap();
        let mut value = json!({"selection_id":context["selection_id"],"strengths":[],"weaknesses":[],"integration_risks":["Synthetic missing integration evidence"],"power_impacts":["Power is unresolved"],"missing_information":["Reviewed operating specifications"],"alternative_considerations":[],"evidence_ids":[]});
        if mode == 1 {
            value["selection_id"] = json!("SEL-999");
        }
        if mode == 2 {
            value["evidence_ids"] = json!(["INVENTED"]);
        }
        if mode == 3 {
            value["approval_status"] = json!("APPROVED");
        }
        Ok(AiResponse {
            text: value.to_string(),
            verification_state: VerificationState::Unverified,
        })
    }
}
#[tokio::test]
async fn ai_is_advisory_rejects_invented_references_and_cannot_mutate_selection() {
    let mut f = selection_ready().await;
    let id = create_choice(&f).await;
    let before = sw(&f).await;
    let mode = Arc::new(AtomicUsize::new(0));
    f.app = app(AppState::with_provider(
        f.store.clone(),
        ProviderConfig {
            provider: ProviderKind::OpenAiCompatible,
            base_url: "http://127.0.0.1:1/v1".into(),
            model: "SYNTHETIC-REVIEW".into(),
            structured_output: Default::default(),
            api_mode: Default::default(),
            request_timeout_seconds: 180,
            test_max_output_tokens: 4096,
        },
        Arc::new(SelectionReviewAi(mode.clone())),
    ));
    let (s, v) = call(
        &f,
        "POST",
        "component-selection/review-ai",
        json!({"selection_id":id}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    for m in 1..=5 {
        mode.store(m, Ordering::SeqCst);
        assert_ne!(
            call(
                &f,
                "POST",
                "component-selection/review-ai",
                json!({"selection_id":id})
            )
            .await
            .0,
            StatusCode::OK
        );
    }
    let after = sw(&f).await;
    assert_eq!(after["selections"], before["selections"]);
    assert_eq!(after["fingerprint"], before["fingerprint"]);
    assert_eq!(after["ai_reviews"].as_array().unwrap().len(), 1);
    assert_eq!(after["baselines"].as_array().unwrap().len(), 0);
    assert_eq!(after["validation"]["can_approve"], false);
}
#[tokio::test]
async fn approved_component_revision_and_frozen_evidence_survive_database_reopening() {
    let path = temp_database::path("pcb-selection-test");
    let url = format!("sqlite://{path}");
    let f = selection_ready_at(&url).await;
    create_choice(&f).await;
    waive_current(&f).await;
    let (s, v) = call(&f, "POST", "component-selection/validate", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = sw(&f).await;
    let(s,v)=call(&f,"POST","component-selection/approve",json!({"expected_fingerprint":w["fingerprint"],"rationale":"Test persisted baseline with explicitly accepted incomplete allocations","actor":"Persistence test","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let before = sw(&f).await;
    let reopened = ProjectStore::connect(&url).await.unwrap();
    let app = app(AppState::new(reopened));
    let (s, after) = request(
        &app,
        "GET",
        &format!("/api/projects/{}/component-selection/workspace", f.p),
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{after}");
    assert_eq!(after["selections"], before["selections"]);
    assert_eq!(after["baselines"], before["baselines"]);
    assert_eq!(
        after["baselines"][0]["parameters"][0]["evidence"]["source_hash"],
        before["candidates"]["parameters"][0]["evidence"]["source_hash"]
    );
    drop(app);
    drop(f);
    temp_database::remove(path).await;
}
#[tokio::test]
async fn concurrent_human_approvals_create_one_revision_and_return_controlled_errors() {
    let f = selection_ready().await;
    create_choice(&f).await;
    waive_current(&f).await;
    let (s, v) = call(&f, "POST", "component-selection/validate", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = sw(&f).await;
    let body = json!({"expected_fingerprint":w["fingerprint"],"rationale":"Explicit synthetic concurrent approval test","actor":"Synthetic test engineer","acknowledged":true});
    let (a, b) = tokio::join!(
        call(&f, "POST", "component-selection/approve", body.clone()),
        call(&f, "POST", "component-selection/approve", body)
    );
    assert_eq!(
        [a.0, b.0]
            .iter()
            .filter(|status| **status == StatusCode::OK)
            .count(),
        1,
        "{a:?} {b:?}"
    );
    assert!(
        [a.0, b.0]
            .iter()
            .all(|s| *s == StatusCode::OK || s.is_client_error())
    );
    assert_eq!(sw(&f).await["baselines"].as_array().unwrap().len(), 1);
}
