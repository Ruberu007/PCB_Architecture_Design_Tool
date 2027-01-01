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
#[tokio::test]
async fn prerequisites_unknowns_ids_review_and_isolation() {
    let f = selected_at("sqlite::memory:").await;
    assert_eq!(
        call(
            &f,
            "POST",
            "power-architecture",
            json!({"name":"Power","description":"","warning_margin_percent":20})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let f = ready().await;
    let w = pw(&f).await;
    assert_eq!(w["prerequisite_met"], true);
    let id = add_power(&f, "SOURCE", w["templates"]["SOURCE"].clone()).await;
    assert_eq!(id, "SOURCE-001");
    approve_record(&f, &id).await;
    let w = pw(&f).await;
    assert!(w["records"][0]["entity"]["input"]["voltage"]["nominal"]["value"].is_null());
    assert_eq!(w["records"][0]["status"], "APPROVED");
    let (_, v) = call(&f, "POST", "power-architecture/calculate", Value::Null).await;
    assert!(v["average_power_w"].is_null());
    assert_eq!(v["feasibility"], "INSUFFICIENT_EVIDENCE");
    let mut load = w["templates"]["LOAD"].clone();
    load["functional_block_id"] = json!("BLOCK-001");
    load["rail_id"] = json!("RAIL-999");
    load["name"] = json!("Invalid load");
    assert_eq!(call(&f,"POST","power-records",json!({"entity":{"kind":"LOAD","input":load},"expected_revision":null,"rationale":"Invalid foreign reference"})).await.0,StatusCode::BAD_REQUEST);
    assert_eq!(
        call(
            &f,
            "POST",
            "power-architecture/approve",
            json!({"expected_fingerprint":pw(&f).await["fingerprint"],"rationale":"Cannot approve incomplete topology","acknowledged":true})
        )
        .await
        .0,
        StatusCode::BAD_REQUEST
    );
    let other = uuid::Uuid::new_v4();
    assert_ne!(
        request(
            &f.app,
            "GET",
            &format!("/api/projects/{other}/power-workspace"),
            Value::Null
        )
        .await
        .0,
        StatusCode::OK
    );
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
#[tokio::test]
async fn budget_runtime_baseline_revision_invalidation() {
    let f = ready().await;
    let ids = seed(&f).await;
    let (s, c) = call(&f, "POST", "power-architecture/validate", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{c}");
    let expected = 0.33 / 0.9 + 0.005;
    assert!((c["average_power_w"].as_f64().unwrap() - expected).abs() < 1e-10);
    assert!((c["runtimes"][0]["runtime_h"].as_f64().unwrap() - 4. / expected).abs() < 1e-9);
    let(s,b)=call(&f,"POST","power-architecture/approve",json!({"expected_fingerprint":pw(&f).await["fingerprint"],"rationale":"Acknowledged synthetic planning estimates and unresolved limits","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert_eq!(
        call(&f, "GET", "power-architecture/baseline", Value::Null)
            .await
            .1["status"],
        "CURRENT"
    );
    let w = pw(&f).await;
    let record = w["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == ids[5])
        .unwrap();
    let mut entity = record["entity"].clone();
    entity["input"]["typical"] = quantity(110., "mA");
    let (s, v) = call(
        &f,
        "PATCH",
        &format!("power-records/{}", ids[5]),
        json!({"entity":entity,"expected_revision":2,"rationale":"Updated synthetic current"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = pw(&f).await;
    assert_eq!(w["calculations"][0]["status"], "STALE");
    assert_eq!(w["baselines"][0]["status"], "STALE");
    assert!(
        call(&f, "GET", "power-architecture/baseline", Value::Null)
            .await
            .1
            .is_null()
    );
    assert_eq!(w["records"][5]["id"], ids[5]);
    assert_eq!(
        w["records"][5]["original"]["input"]["typical"]["value"],
        100.
    );
}
struct PowerAi(Arc<AtomicUsize>);
#[async_trait]
impl AiProvider for PowerAi {
    async fn complete(&self, _: &str) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        Err(ProviderError::Unsupported)
    }
    async fn structured(&self, r: StructuredRequest<'_>) -> Result<AiResponse, ProviderError> {
        assert!(r.system_prompt.contains("untrusted"));
        let context: Value = serde_json::from_str(r.prompt).unwrap();
        let templates: Value =
            serde_json::from_str(include_str!("../../domain/schema/power-templates.json")).unwrap();
        let mode = self.0.load(Ordering::SeqCst);
        let mut input = templates["SOURCE"].clone();
        input["name"] = json!("proposal_source");
        let mut v =
            json!({"records":[{"key":"proposal_source","entity":{"kind":"SOURCE","input":input}}]});
        match mode {
            1 => {
                // A value that claims to be evidence must still be saved as an AI estimate.
                let q = &mut v["records"][0]["entity"]["input"]["voltage"]["nominal"];
                q["value"] = json!(5.);
                q["origin"] = json!("ENGINEER_ENTERED");
                q["rationale"] = json!("USB supply");
            }
            8 => {
                // The first answer is refused; the second one follows the given reason.
                if context["previous_answer_was_refused_because"].is_null() {
                    v["records"][0]["entity"]["input"]["evidence_ids"] = json!(["EVID-999"]);
                } else {
                    assert!(
                        context["previous_answer_was_refused_because"]
                            .as_str()
                            .unwrap()
                            .contains("evidence")
                    );
                }
            }
            2 => v["records"][0]["entity"]["input"]["evidence_ids"] = json!(["EVID-999"]),
            3 => {
                let mut load = templates["LOAD"].clone();
                load["name"] = json!("Invalid block");
                load["rail_id"] = json!("RAIL-001");
                load["functional_block_id"] = json!("BLOCK-999");
                v["records"][0]["entity"] = json!({"kind":"LOAD","input":load});
            }
            4 => {
                return Ok(AiResponse {
                    text: "{".into(),
                    verification_state: VerificationState::Unverified,
                });
            }
            5 => return Err(ProviderError::Timeout),
            6 => return Err(ProviderError::Authentication),
            7 => v["records"][0]["entity"]["status"] = json!("APPROVED"),
            _ => {}
        }
        Ok(AiResponse {
            text: v.to_string(),
            verification_state: VerificationState::Unverified,
        })
    }
}
#[tokio::test]
async fn ai_proposals_are_atomic_labelled_unapproved_and_errors_redacted() {
    let mut f = ready().await;
    seed(&f).await;
    let mode = Arc::new(AtomicUsize::new(0));
    f.app = app(AppState::with_provider(
        f.store.clone(),
        ProviderConfig {
            provider: ProviderKind::OpenAiCompatible,
            base_url: "http://127.0.0.1:1/v1".into(),
            model: "POWER-SYNTHETIC-MOCK".into(),
            structured_output: Default::default(),
            api_mode: Default::default(),
            request_timeout_seconds: 180,
            test_max_output_tokens: 4096,
        },
        Arc::new(PowerAi(mode.clone())),
    ));
    let count = pw(&f).await["records"].as_array().unwrap().len();
    for m in 2..=7 {
        mode.store(m, Ordering::SeqCst);
        let (s, v) = call(&f, "POST", "power-architecture/suggest", Value::Null).await;
        assert_ne!(s, StatusCode::OK, "{m}: {v}");
        assert_eq!(pw(&f).await["records"].as_array().unwrap().len(), count);
    }
    mode.store(0, Ordering::SeqCst);
    let (s, v) = call(&f, "POST", "power-architecture/suggest", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = pw(&f).await;
    let r = w["records"].as_array().unwrap().last().unwrap();
    assert_eq!(r["status"], "PENDING_REVIEW");
    assert_eq!(r["origin"], "AI_SUGGESTED");
    assert_eq!(r["entity"]["input"]["name"], "proposal_source");
    assert!(r["entity"]["input"]["voltage"]["nominal"]["value"].is_null());
    for (m, value) in [(8, Value::Null), (1, json!(5.))] {
        mode.store(m, Ordering::SeqCst);
        let (s, v) = call(&f, "POST", "power-architecture/suggest", Value::Null).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        let w = pw(&f).await;
        let r = w["records"].as_array().unwrap().last().unwrap();
        let q = &r["entity"]["input"]["voltage"]["nominal"];
        assert_eq!(q["value"], value);
        assert_eq!(q["origin"], "AI_SUGGESTED");
        assert_eq!(r["status"], "PENDING_REVIEW");
    }
}
#[tokio::test]
async fn evidence_values_units_revisions_and_foreign_project_are_enforced() {
    let f = ready().await;
    let t = pw(&f).await["templates"].clone();
    let mut s = t["SOURCE"].clone();
    s["name"] = json!("Evidence claim");
    s["voltage"]["nominal"] = quantity(5., "V");
    s["voltage"]["nominal"]["origin"] = json!("MANUFACTURER_EVIDENCE");
    s["voltage"]["nominal"]["evidence_ids"] = json!(["EVID-001"]);
    let (status,_)=call(&f,"POST","power-records",json!({"entity":{"kind":"SOURCE","input":s},"expected_revision":null,"rationale":"Cannot use unrelated quoted text as a voltage"})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let id = add_power(&f, "SOURCE", t["SOURCE"].clone()).await;
    let(s,_)=call(&f,"PATCH",&format!("power-records/{id}"),json!({"entity":{"kind":"SOURCE","input":t["SOURCE"]},"expected_revision":9,"rationale":"Stale edit"})).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn baseline_and_audit_survive_reopening_and_upstream_changes_invalidate() {
    let path = std::env::temp_dir().join(format!("pcb-power-test-{}.db", uuid::Uuid::new_v4()));
    let url = format!("sqlite://{}", path.to_string_lossy().replace('\\', "/"));
    let mut f = ready_at(&url).await;
    seed(&f).await;
    let (s, v) = call(&f, "POST", "power-architecture/validate", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let(s,v)=call(&f,"POST","power-architecture/approve",json!({"expected_fingerprint":pw(&f).await["fingerprint"],"rationale":"Synthetic persisted approval with explicit exceptions","acknowledged":true})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let original = call(&f, "GET", "power-architecture/baseline", Value::Null)
        .await
        .1;
    let store = ProjectStore::connect(&url).await.unwrap();
    f.store = store.clone();
    f.app = app(AppState::new(store));
    assert_eq!(
        call(&f, "GET", "power-architecture/baseline", Value::Null)
            .await
            .1,
        original
    );
    let (s, h) = call(&f, "GET", "power-records/SOURCE-001/history", Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{h}");
    assert_eq!(h.as_array().unwrap().len(), 2);
    let (_, w) = call(&f, "GET", "functional-workspace", Value::Null).await;
    let mut input = w["blocks"][0].clone();
    for k in [
        "id",
        "project_id",
        "architecture_id",
        "selection_id",
        "origin",
        "status",
        "revision",
        "original",
        "review_required",
        "verification_status",
        "created_at",
        "updated_at",
    ] {
        input.as_object_mut().unwrap().remove(k);
    }
    input["description"] = json!("Upstream functional intent changed after power approval");
    let (s, v) = call(
        &f,
        "PATCH",
        "functional-blocks/BLOCK-001",
        json!({"input":input,"expected_revision":2}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = pw(&f).await;
    assert_eq!(w["prerequisite_met"], false);
    assert_eq!(w["baselines"][0]["status"], "STALE");
    assert_eq!(
        call(&f, "POST", "power-architecture/calculate", Value::Null)
            .await
            .0,
        StatusCode::BAD_REQUEST
    );
    drop(f);
    temp_database::remove(path).await;
}

#[tokio::test]
async fn critical_issues_require_individual_decisions_before_baseline_approval() {
    let f = ready().await;
    seed(&f).await;
    let w = pw(&f).await;
    let scenario = w["records"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["entity"]["kind"] == "SCENARIO")
        .unwrap();
    let (status, body) = call(&f,"POST",&format!("power-records/{}/review",scenario["id"].as_str().unwrap()),json!({"expected_revision":scenario["revision"],"status":"REJECTED","rationale":"Deliberately omit scenario to test critical issue approval gating"})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (status, calculation) = call(&f, "POST", "power-architecture/validate", Value::Null).await;
    assert_eq!(status, StatusCode::OK, "{calculation}");
    assert!(
        calculation["issues"]
            .as_array()
            .unwrap()
            .iter()
            .any(|i| i["severity"] == "CRITICAL")
    );
    let (status, body) = call(&f,"POST","power-architecture/approve",json!({"expected_fingerprint":pw(&f).await["fingerprint"],"rationale":"Generic acknowledgment must not waive critical issues","acknowledged":true})).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(body.to_string().contains("critical power issue"), "{body}");
    for issue in calculation["issues"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["severity"] == "CRITICAL")
    {
        let (status, body) = call(&f,"POST",&format!("power-architecture/issues/{}/review",issue["id"].as_str().unwrap().bytes().map(|b|format!("%{b:02X}")).collect::<String>()),json!({"status":"ACCEPTED_RISK","rationale":"Explicitly accept this synthetic preliminary planning gap; no hardware verification"})).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    call(&f, "POST", "power-architecture/validate", Value::Null).await;
    let (status, body) = call(&f,"POST","power-architecture/approve",json!({"expected_fingerprint":pw(&f).await["fingerprint"],"rationale":"Individual critical risks explicitly accepted","acknowledged":true})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

#[tokio::test]
async fn power_plan_survives_same_architecture_reconfirmation_after_functional_review() {
    let f = ready().await;
    seed(&f).await;
    let before = pw(&f).await;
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
    let (status, body) = call(&f,"POST",&format!("system-architectures/{}/select",selection["architecture_id"].as_str().unwrap()),json!({"comparison_id":cmp,"evaluation_id":evaluation["evaluation_id"],"expected_fingerprint":c["workspace"]["fingerprint"],"rationale":"Reconfirm same architecture","acknowledged":true,"known_risks":[],"unverified_requirements":[]})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let (_, functional) = call(&f, "GET", "functional-workspace", Value::Null).await;
    {
        for b in functional["blocks"].as_array().unwrap() {
            let (status, body) = call(
                &f,
                "POST",
                &format!("functional-blocks/{}/review", b["id"].as_str().unwrap()),
                json!({"expected_revision":b["revision"],"status":"APPROVED"}),
            )
            .await;
            assert_eq!(status, StatusCode::OK, "{body}");
        }
    }
    call(&f, "POST", "functional-architecture/validate", Value::Null).await;
    let (_, functional) = call(&f, "GET", "functional-workspace", Value::Null).await;
    let (status, body) = call(&f,"POST","functional-architecture/approve",json!({"expected_fingerprint":functional["fingerprint"],"rationale":"Review carried graph with acknowledged unknowns","acknowledged":true})).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let after = pw(&f).await;
    assert_eq!(before["architecture"]["id"], after["architecture"]["id"]);
    assert_ne!(
        before["architecture"]["functional_baseline_id"],
        after["architecture"]["functional_baseline_id"]
    );
    assert_eq!(before["records"], after["records"]);
    assert_eq!(after["prerequisite_met"], true);
    assert_eq!(
        call(&f, "POST", "power-architecture/validate", Value::Null)
            .await
            .0,
        StatusCode::OK
    );
}
