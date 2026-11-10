#[path = "support/research_fixture.rs"]
mod support;
#[path = "support/temp_database.rs"]
#[allow(dead_code)]
mod temp_database;
use support::*;

#[tokio::test]
async fn full_coverage_scoring_selection_and_stale_baseline_workflow() {
    let f = fixture().await;
    let a = create(&f, "A external MCU", json!(["EVID-001"])).await;
    let b = create(&f, "B unknown", json!([])).await;
    let c = create(&f, "C incompatible", json!(["EVID-002"])).await;
    assert_eq!(
        (&*a, &*b, &*c),
        ("SYSARCH-001", "SYSARCH-002", "SYSARCH-003")
    );
    let conflicting = create(&f, "Conflicting evidence", json!(["EVID-001", "EVID-002"])).await;
    let (status, coverage) = request(
        &f.app,
        "GET",
        &format!(
            "/api/projects/{}/system-architectures/{conflicting}/coverage",
            f.p
        ),
        Value::Null,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(coverage["coverage"][0]["status"], "CONFLICTING");
    assert_eq!(coverage["eligibility"], "CONDITIONALLY_ELIGIBLE");
    assert_eq!(coverage["feasibility"], "CONDITIONALLY_FEASIBLE");
    let cmp = comparison(&f, &[a.clone(), b, c.clone()]).await;
    let (s, v) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/comparisons/{cmp}/evaluate", f.p),
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = workspace(&f).await;
    let results = &w["workspace"]["comparisons"][0]["evaluations"][0]["results"];
    assert_eq!(results[0]["coverage"][0]["status"], "SUPPORTED");
    assert_eq!(results[1]["eligibility"], "INSUFFICIENT_EVIDENCE");
    assert_eq!(results[2]["eligibility"], "INELIGIBLE");
    assert_eq!(results[2]["feasibility"], "NOT_FEASIBLE");
    assert!(results[0]["weighted_score"].is_null());
    assert_eq!(results[0]["score_completeness"], 30.0);
    let mut selection = json!({"comparison_id":cmp,"evaluation_id":v["evaluation_id"],"expected_fingerprint":w["workspace"]["fingerprint"],"rationale":"Explicitly accept the failure for investigation, not compliance","acknowledged":false,"known_risks":[],"unverified_requirements":[]});
    let path = format!("/api/projects/{}/system-architectures/{c}/select", f.p);
    assert_eq!(
        request(&f.app, "POST", &path, selection.clone()).await.0,
        StatusCode::BAD_REQUEST
    );
    selection["acknowledged"] = json!(true);
    let (s, v) = request(&f.app, "POST", &path, selection).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let w = workspace(&f).await;
    assert_eq!(w["workspace"]["selections"][0]["actor"], "LOCAL_ENGINEER");
    assert_eq!(
        w["workspace"]["architectures"][2]["status"],
        "SELECTED_BY_ENGINEER"
    );
    assert!(
        !w["workspace"]["selections"][0]["unverified_requirements"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let (s, req) = request(
        &f.app,
        "GET",
        &format!("/api/projects/{}/requirements", f.p),
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(req["requirements"][0]["verification_status"], "UNVERIFIED");
    let mut content = req["requirements"][0]["content"].clone();
    content["description"] = json!("GNSS with revised constraint");
    let (s, b) = request(
        &f.app,
        "PATCH",
        &format!("/api/projects/{}/requirements/REQ-001", f.p),
        json!({"content":content,"expected_revision":req["requirements"][0]["revision"]}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let w = workspace(&f).await;
    assert_eq!(
        w["workspace"]["comparisons"][0]["status"],
        "STALE_REVIEW_REQUIRED"
    );
    assert_eq!(
        w["workspace"]["selections"][0]["status"],
        "STALE_REVIEW_REQUIRED"
    );
    assert_eq!(w["assessments"][0]["coverage"][0]["status"], Value::Null);
    let _ = f.store;
}
#[tokio::test]
async fn composites_preserve_reference_patterns_and_unknown_integration_risk() {
    let f = fixture().await;
    let (s, b) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/system-architectures/from-references", f.p),
        json!({"name":"GNSS + BLE composite","reference_ids":["ARCH-001","ARCH-002"]}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{b}");
    let w = workspace(&f).await;
    assert_eq!(
        w["workspace"]["architectures"][0]["reference_ids"],
        json!(["ARCH-001", "ARCH-002"])
    );
    assert_eq!(
        w["workspace"]["architectures"][0]["integration_compatibility"],
        "NOT_VERIFIED"
    );
    assert_eq!(w["workspace"]["risks"][0]["origin"], "RULE_DETECTED");
    assert!(w["workspace"]["risks"][0]["score"].is_null());
    assert_eq!(w["assessments"][0]["feasibility"], "CONDITIONALLY_FEASIBLE");
}
#[tokio::test]
async fn comparison_weights_ratings_reproducibility_and_high_scores_do_not_override_failure() {
    let f = fixture().await;
    let a = create(&f, "Supported", json!(["EVID-001"])).await;
    let b = create(&f, "Failed", json!(["EVID-002"])).await;
    let cmp = comparison(&f, &[a.clone(), b.clone()]).await;
    let w = workspace(&f).await;
    let mut criteria = w["workspace"]["comparisons"][0]["criteria"].clone();
    criteria[0]["weight"] = json!(-10);
    let (s, _) = request(
        &f.app,
        "PUT",
        &format!("/api/projects/{}/comparisons/{cmp}/criteria", f.p),
        json!({"expected_revision":1,"criteria":criteria}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    for id in [a, b] {
        for criterion in ["POWER", "RISK", "COST", "COMPLEXITY", "SUPPLY"] {
            let(s,v)=request(&f.app,"PUT",&format!("/api/projects/{}/comparisons/{cmp}/ratings",f.p),json!({"architecture_id":id,"criterion_id":criterion,"value":5,"rationale":"Engineer preference estimate, not a verified measurement","evidence_ids":[]})).await;
            assert_eq!(s, StatusCode::OK, "{v}");
        }
    }
    for _ in 0..2 {
        assert_eq!(
            request(
                &f.app,
                "POST",
                &format!("/api/projects/{}/comparisons/{cmp}/evaluate", f.p),
                Value::Null
            )
            .await
            .0,
            StatusCode::OK
        );
    }
    let w = workspace(&f).await;
    let runs = w["workspace"]["comparisons"][0]["evaluations"]
        .as_array()
        .unwrap();
    assert_eq!(runs.len(), 2);
    assert_eq!(runs[0]["results"], runs[1]["results"]);
    assert_eq!(runs[1]["results"][0]["weighted_score"], 100.0);
    assert_eq!(runs[1]["results"][1]["weighted_score"], Value::Null);
    assert_eq!(runs[1]["results"][1]["known_contribution"], 70.0);
}
#[tokio::test]
async fn ai_outputs_are_separate_validated_and_cannot_change_weights_or_selection() {
    let f = fixture().await;
    let a = create(&f, "A", json!(["EVID-001"])).await;
    let b = create(&f, "B", json!([])).await;
    let cmp = comparison(&f, &[a, b]).await;
    request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/comparisons/{cmp}/evaluate", f.p),
        Value::Null,
    )
    .await;
    let before = workspace(&f).await;
    let path = format!("/api/projects/{}/comparisons/{cmp}/ai-analysis", f.p);
    let (s, b) = request(&f.app, "POST", &path, Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    for mode in 1..=7 {
        f.mode.store(mode, Ordering::SeqCst);
        let (s, b) = request(&f.app, "POST", &path, Value::Null).await;
        assert!(
            s.is_client_error() || s.is_server_error(),
            "mode {mode}: {b}"
        );
    }
    f.mode.store(8, Ordering::SeqCst);
    let (s, b) = request(&f.app, "POST", &path, Value::Null).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let after = workspace(&f).await;
    assert_eq!(
        before["workspace"]["comparisons"][0]["criteria"],
        after["workspace"]["comparisons"][0]["criteria"]
    );
    assert_eq!(
        after["workspace"]["comparisons"][0]["recommendations"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    assert_eq!(after["workspace"]["selections"], json!([]));
    let (s, b) = request(
        &f.app,
        "POST",
        &format!(
            "/api/projects/{}/comparisons/{cmp}/recommendations/REC-001/risks",
            f.p
        ),
        json!({"architecture_id":"SYSARCH-001","risk_index":0}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let w = workspace(&f).await;
    assert_eq!(w["workspace"]["risks"][0]["origin"], "AI_IDENTIFIED");
    assert_eq!(w["workspace"]["risks"][0]["status"], "PENDING_REVIEW");
    assert!(w["workspace"]["risks"][0]["score"].is_null());
}
#[tokio::test]
async fn invalid_links_ids_and_project_isolation_are_rejected() {
    let f = fixture().await;
    let a = create(&f, "A", json!(["EVID-001"])).await;
    let (s, _) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/system-architectures", f.p),
        architecture("Forged", json!([]), json!(["EVID-999"])),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let other = uuid::Uuid::new_v4();
    for suffix in [
        format!("system-architectures/{a}"),
        "comparison-workspace".into(),
        "comparisons/CMP-001".into(),
    ] {
        assert_eq!(
            request(
                &f.app,
                "GET",
                &format!("/api/projects/{other}/{suffix}"),
                Value::Null
            )
            .await
            .0,
            StatusCode::NOT_FOUND
        );
    }
    let(s,_)=request(&f.app,"PATCH",&format!("/api/projects/{}/system-architectures/{a}",f.p),json!({"input":architecture("A",json!([]),json!(["EVID-001"])),"expected_revision":1,"status":"SELECTED_BY_ENGINEER"})).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn generated_candidates_are_unverified_ai_proposals_and_unknown_evidence_never_promotes_coverage()
 {
    let f = fixture().await;
    let (s, b) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/system-architectures/generate", f.p),
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let w = workspace(&f).await;
    assert_eq!(w["workspace"]["architectures"][0]["origin"], "AI_PROPOSED");
    assert_eq!(w["workspace"]["architectures"][0]["status"], "DRAFT");
    assert_eq!(
        w["workspace"]["architectures"][0]["verification_status"],
        "UNVERIFIED"
    );
    assert_eq!(w["assessments"][0]["coverage"][0]["status"], "UNKNOWN");
    assert_eq!(w["workspace"]["selections"], json!([]));
}
#[tokio::test]
async fn risk_edit_review_thresholds_and_assumptions_preserve_planning_uncertainty() {
    let f = fixture().await;
    let (s, b) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/system-architectures/from-references", f.p),
        json!({"name":"Reference system","reference_ids":["ARCH-001"]}),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED, "{b}");
    let a = b["id"].as_str().unwrap();
    let risk = json!({"category":"POWER","description":"Unverified startup current budget","likelihood":5,"impact":5,"mitigation":"Measure startup transients","evidence_ids":["EVID-001"]});
    let path = format!("/api/projects/{}/system-architectures/{a}/risks", f.p);
    let (s, b) = request(&f.app, "POST", &path, risk.clone()).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let rid = b["id"].as_str().unwrap();
    let w = workspace(&f).await;
    assert_eq!(w["workspace"]["risks"][0]["score"], 25);
    assert_eq!(w["workspace"]["risks"][0]["severity"], "CRITICAL");
    let (s, b) = request(
        &f.app,
        "POST",
        &format!("{path}/{rid}/review"),
        json!({"expected_revision":1,"status":"APPROVED"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let (s, b) = request(
        &f.app,
        "PATCH",
        &format!("{path}/{rid}"),
        json!({"expected_revision":2,"input":risk}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let w = workspace(&f).await;
    assert_eq!(w["workspace"]["risks"][0]["status"], "PENDING_REVIEW");
    let aid = w["workspace"]["architectures"][0]["assumptions"][0]["id"]
        .as_str()
        .unwrap();
    let (s, b) = request(
        &f.app,
        "PATCH",
        &format!(
            "/api/projects/{}/system-architectures/{a}/assumptions/{aid}",
            f.p
        ),
        json!({"status":"ACCEPTED_FOR_PLANNING"}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    assert_eq!(b["verification_status"], "NOT_VERIFIED");
    let (s, _) = request(
        &f.app,
        "PUT",
        &format!("/api/projects/{}/comparison-risk-bands", f.p),
        json!({"medium":15,"high":10,"critical":17}),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
}
#[tokio::test]
async fn selection_and_evaluation_inputs_survive_reopening_and_architecture_ids_remain_stable() {
    let path = temp_database::path("pcb-m4");
    let url = format!("sqlite://{path}");
    let f = fixture_at(&url).await;
    let a = create(&f, "A", json!(["EVID-001"])).await;
    let b = create(&f, "B", json!([])).await;
    let cmp = comparison(&f, &[a.clone(), b]).await;
    let (s, r) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/comparisons/{cmp}/evaluate", f.p),
        Value::Null,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let w = workspace(&f).await;
    assert_eq!(
        w["workspace"]["comparisons"][0]["evaluations"][0]["inputs"]["criteria"][0]["weight"],
        30.0
    );
    let(s,b)=request(&f.app,"POST",&format!("/api/projects/{}/system-architectures/{a}/select",f.p),json!({"comparison_id":cmp,"evaluation_id":r["evaluation_id"],"expected_fingerprint":w["workspace"]["fingerprint"],"rationale":"Retain unknown power and cost for planned investigation","acknowledged":true,"known_risks":[],"unverified_requirements":[]})).await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let p = f.p.clone();
    drop(f);
    let store = ProjectStore::connect(&url).await.unwrap();
    let w = store
        .comparison_workspace(p.parse().unwrap())
        .await
        .unwrap();
    assert_eq!(w.selections[0].status, "CURRENT");
    assert_eq!(w.selections[0].architecture_id, a);
    assert_eq!(
        w.comparisons[0].evaluations[0].inputs.criteria[0].weight,
        30.
    );
    drop(store);
    temp_database::remove(path).await;
}

#[tokio::test]
async fn weight_edits_preserve_ratings_and_frozen_evaluation_inputs() {
    let f = fixture().await;
    let a = create(&f, "A", json!(["EVID-001"])).await;
    let b = create(&f, "B", json!([])).await;
    let cmp = comparison(&f, &[a.clone(), b]).await;
    request(&f.app,"PUT",&format!("/api/projects/{}/comparisons/{cmp}/ratings",f.p),json!({"architecture_id":a,"criterion_id":"POWER","value":4,"rationale":"Engineer preference","evidence_ids":[]})).await;
    request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/comparisons/{cmp}/evaluate", f.p),
        Value::Null,
    )
    .await;
    let w = workspace(&f).await;
    let mut criteria = w["workspace"]["comparisons"][0]["criteria"].clone();
    criteria[0]["weight"] = json!(35);
    criteria[1]["weight"] = json!(15);
    let (s, b) = request(
        &f.app,
        "PUT",
        &format!("/api/projects/{}/comparisons/{cmp}/criteria", f.p),
        json!({"expected_revision":1,"criteria":criteria}),
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{b}");
    let w = workspace(&f).await;
    assert_eq!(w["workspace"]["comparisons"][0]["ratings"][0]["value"], 4.0);
    assert_eq!(
        w["workspace"]["comparisons"][0]["evaluations"][0]["inputs"]["criteria"][1]["weight"],
        20.0
    );
    assert_eq!(
        w["workspace"]["comparisons"][0]["evaluations"][0]["status"],
        "STALE_REVIEW_REQUIRED"
    );
}

#[tokio::test]
async fn missing_mandatory_capability_needs_its_own_acknowledgment() {
    let f = fixture().await;
    let mut input = architecture("Unmapped mandatory function", json!([]), json!([]));
    input["capabilities"][0]["requirement_ids"] = json!([]);
    let (status, a) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/system-architectures", f.p),
        input,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{a}");
    let a = a["id"].as_str().unwrap();
    let b = create(&f, "Mapped alternative", json!(["EVID-001"])).await;
    let cmp = comparison(&f, &[a.into(), b]).await;
    let (_, evaluation) = request(
        &f.app,
        "POST",
        &format!("/api/projects/{}/comparisons/{cmp}/evaluate", f.p),
        Value::Null,
    )
    .await;
    let w = workspace(&f).await;
    let mut selection = json!({"comparison_id":cmp,"evaluation_id":evaluation["evaluation_id"],"expected_fingerprint":w["workspace"]["fingerprint"],"rationale":"Plan a dedicated investigation for the mandatory gap","acknowledged":true,"known_risks":[],"unverified_requirements":[]});
    let path = format!("/api/projects/{}/system-architectures/{a}/select", f.p);
    let (status, body) = request(&f.app, "POST", &path, selection.clone()).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{body}");
    assert!(body.to_string().contains("REQ-001"));
    selection["unverified_requirements"] = json!(["REQ-001"]);
    let (status, body) = request(&f.app, "POST", &path, selection).await;
    assert_eq!(status, StatusCode::OK, "{body}");
}
