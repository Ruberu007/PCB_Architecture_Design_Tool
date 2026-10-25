use super::*;
use sqlx::SqliteConnection;
pub(super) fn text(s: &str, max: usize) -> Result<(), ApiError> {
    crate::verification::service::text(s, max)
}
pub(super) fn parse<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, ApiError> {
    serde_json::from_value(v).map_err(|_| bad("Invalid closed traceability input"))
}
async fn source_stamp(c: &mut SqliteConnection, s: &AppState, p: Uuid) -> Result<String, ApiError> {
    let mut values = vec![
        VERSION.into(),
        crate::verification::store::fingerprint(c, p, s).await?,
    ];
    for table in [
        "verification_results",
        "verification_review_records",
        "verification_baseline_items",
        "completeness_runs",
        "completeness_baselines",
        "completeness_reviews",
        "completeness_resolutions",
        "completeness_dependencies",
    ] {
        values.extend(
            sqlx::query_scalar::<_, String>(&format!(
                "SELECT snapshot FROM {table} WHERE project_id=? ORDER BY rowid"
            ))
            .bind(p.to_string())
            .fetch_all(&mut *c)
            .await?,
        );
    }
    Ok(digest(&values))
}
pub(crate) async fn fingerprint(
    c: &mut SqliteConnection,
    s: &AppState,
    p: Uuid,
) -> Result<String, ApiError> {
    let mut values = vec![source_stamp(c, s, p).await?];
    for table in ["traceability_links", "traceability_edge_reviews"] {
        values.extend(
            sqlx::query_scalar::<_, String>(&format!(
                "SELECT snapshot FROM {table} WHERE project_id=? ORDER BY rowid"
            ))
            .bind(p.to_string())
            .fetch_all(&mut *c)
            .await?,
        );
    }
    Ok(digest(&values))
}
async fn review_stamp(c: &mut SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    Ok(digest(
        &sqlx::query_scalar::<_, String>(
            "SELECT snapshot FROM traceability_issue_reviews WHERE project_id=? ORDER BY rowid",
        )
        .bind(p.to_string())
        .fetch_all(c)
        .await?,
    ))
}
pub(crate) async fn guard(
    c: &mut SqliteConnection,
    s: &AppState,
    p: Uuid,
    expected: &str,
) -> Result<(), ApiError> {
    if fingerprint(c, s, p).await? != expected {
        return Err(bad(
            "Traceability inputs changed; refresh the graph and current artifact versions",
        ));
    }
    Ok(())
}
pub async fn workspace(s: &AppState, p: Uuid) -> Result<Workspace, ApiError> {
    let project = s
        .store
        .get(p)
        .await?
        .ok_or_else(|| bad("Project not found"))?;
    for _ in 0..3 {
        let fp = fingerprint(&mut *s.store.pool.acquire().await?, s, p).await?;
        let links = all::<LinkRecord>(&s.store, p, "traceability_links").await?;
        let edge_reviews = all::<EdgeReview>(&s.store, p, "traceability_edge_reviews").await?;
        let cached: Option<String> = sqlx::query_scalar(
            "SELECT snapshot FROM traceability_graphs WHERE project_id=? AND fingerprint=?",
        )
        .bind(p.to_string())
        .bind(&fp)
        .fetch_optional(&s.store.pool)
        .await?;
        let graph = if let Some(cached) = cached {
            decode(&cached)?
        } else {
            let previous:Option<String>=sqlx::query_scalar("SELECT snapshot FROM traceability_graphs WHERE project_id=? ORDER BY rowid DESC LIMIT 1").bind(p.to_string()).fetch_optional(&s.store.pool).await?;
            let previous: Option<Graph> = previous.as_deref().map(decode).transpose()?;
            let source_fp = source_stamp(&mut *s.store.pool.acquire().await?, s, p).await?;
            let mut g = if let Some(old) = previous.as_ref().filter(|old| {
                old.graph_version == VERSION
                    && old
                        .baseline_context
                        .get("source_fingerprint")
                        .and_then(Value::as_str)
                        == Some(source_fp.as_str())
            }) {
                let mut reused = old.clone();
                reused.edges.retain(|e| {
                    e.origin == Origin::ExistingDomainRelationship
                        || e.origin == Origin::RuleDerived
                });
                reused.fingerprint = fp.clone();
                reused.generated_at = now();
                reused.reused_node_ids = old.nodes.iter().map(|n| n.id.clone()).collect();
                reused
            } else {
                let mut fresh = projection::build(s, p, &fp).await?;
                fresh.baseline_context["source_fingerprint"] = json!(source_fp);
                fresh
            };
            for record in &links {
                let input = &record.input;
                let review = edge_reviews
                    .iter()
                    .rev()
                    .find(|r| r.edge_id == record.id && r.edge_revision == record.revision);
                let status = review
                    .map(|r| r.input.status)
                    .unwrap_or(ReviewStatus::PendingReview);
                g.edges.push(Edge {
                    id: record.id.clone(),
                    project_id: p.to_string(),
                    source_node_id: input.source_node_id.clone(),
                    target_node_id: input.target_node_id.clone(),
                    source_version: input.source_version.clone(),
                    target_version: input.target_version.clone(),
                    relationship_type: input.relationship_type,
                    origin: record.origin,
                    review_status: status,
                    source_record_ids: vec![record.id.clone()],
                    evidence_ids: input.evidence_ids.clone(),
                    rationale: input.rationale.clone(),
                    created_at: record.created_at.clone(),
                    updated_at: review
                        .map(|r| r.created_at.clone())
                        .unwrap_or_else(|| record.created_at.clone()),
                });
            }
            // Preserve unchanged projection sections and their stable references. Version mismatches
            // are assessed below; an upstream baseline change never resurrects an old approved edge.
            if g.reused_node_ids.is_empty()
                && let Some(old) = previous
            {
                let nodes: std::collections::BTreeMap<_, _> =
                    old.nodes.iter().map(|n| (&n.id, n)).collect();
                for n in &mut g.nodes {
                    if let Some(prior) = nodes.get(&n.id).filter(|prior| ***prior == *n) {
                        g.reused_node_ids.push(prior.id.clone());
                        *n = (**prior).clone();
                    }
                }
            }
            let mut tx = s.store.pool.begin().await?;
            if fingerprint(&mut tx, s, p).await? != fp {
                continue;
            }
            sqlx::query("INSERT OR IGNORE INTO traceability_graphs VALUES (?,?,?)")
                .bind(p.to_string())
                .bind(&fp)
                .bind(encode(&g))
                .execute(&mut *tx)
                .await?;
            for n in &g.nodes {
                sqlx::query("INSERT OR IGNORE INTO traceability_node_index VALUES (?,?,?,?,?,?)")
                    .bind(p.to_string())
                    .bind(&fp)
                    .bind(&n.id)
                    .bind(token(&n.artifact_type))
                    .bind(&n.artifact_id)
                    .bind(&n.artifact_version)
                    .execute(&mut *tx)
                    .await?;
            }
            for e in &g.edges {
                sqlx::query("INSERT OR IGNORE INTO traceability_edge_index VALUES (?,?,?,?,?,?,?)")
                    .bind(p.to_string())
                    .bind(&fp)
                    .bind(&e.id)
                    .bind(&e.source_node_id)
                    .bind(&e.target_node_id)
                    .bind(token(&e.relationship_type))
                    .bind(token(&e.review_status))
                    .execute(&mut *tx)
                    .await?;
            }
            tx.commit().await?;
            g
        };
        let mut assessment = engine::assess(graph);
        let issue_reviews = all::<IssueReview>(&s.store, p, "traceability_issue_reviews").await?;
        for issue in &mut assessment.issues {
            if let Some(r) = issue_reviews
                .iter()
                .rev()
                .find(|r| r.fingerprint == fp && r.input.issue_id == issue.id)
            {
                issue.status = r.input.status;
            }
        }
        assessment.coverage.open_issues = assessment
            .issues
            .iter()
            .filter(|i| matches!(i.status, IssueStatus::Open | IssueStatus::UnderReview))
            .count();
        let mut baselines = all::<Baseline>(&s.store, p, "traceability_baselines").await?;
        let stamp = review_stamp(&mut *s.store.pool.acquire().await?, p).await?;
        let last = baselines.last().map(|b| b.version);
        for b in &mut baselines {
            if Some(b.version) != last {
                b.approval_status = "SUPERSEDED".into()
            } else if b.fingerprint != fp || b.review_stamp != stamp {
                b.approval_status = "STALE".into()
            }
        }
        let mut impacts = all::<Impact>(&s.store, p, "traceability_impacts").await?;
        for impact in &mut impacts {
            if impact.fingerprint != fp {
                impact.status = "STALE_DRY_RUN".into()
            }
        }
        if fingerprint(&mut *s.store.pool.acquire().await?, s, p).await? != fp {
            continue;
        }
        return Ok(Workspace{project_id:p.to_string(),project_name:project.name,fingerprint:fp,review_stamp:stamp,prerequisite_met:assessment.graph.status=="CURRENT",prerequisite_message:"Approval requires mutually current M2–M10 engineering baselines. Partial read-only traceability remains available with unresolved/stale context.".into(),assessment,relationships:links,edge_reviews,issue_reviews,impacts,impact_reviews:all(&s.store,p,"traceability_impact_reviews").await?,baselines,exports:all(&s.store,p,"traceability_exports").await?,relationship_types:vec![Relationship::DerivedFrom,Relationship::AllocatedTo,Relationship::ImplementedBy,Relationship::DependsOn,Relationship::InterfacesWith,Relationship::PoweredBy,Relationship::SupportedByEvidence,Relationship::ReferencesSource,Relationship::VerifiedBy,Relationship::EvaluatedBy,Relationship::ResultedIn,Relationship::HasFinding,Relationship::Affects,Relationship::ResolvedBy,Relationship::ApprovedByDecision,Relationship::Supersedes,Relationship::RelatedTo]});
    }
    Err(bad(
        "Engineering context is changing; retry traceability projection",
    ))
}
pub async fn link(
    s: &AppState,
    p: Uuid,
    edit: Option<&str>,
    m: Mutation,
) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    let input: LinkInput = parse(m.input)?;
    let previous = edit.and_then(|id| w.relationships.iter().find(|r| r.id == id));
    if edit.is_some() && previous.is_none_or(|r| Some(r.revision) != m.expected_revision) {
        return Err(bad(
            "Relationship revision changed or is not in this project",
        ));
    }
    let mut g = w.assessment.graph.clone();
    if let Some(prior) = previous {
        g.edges.retain(|e| e.id != prior.id);
    }
    engine::validate_link(&g, &input).map_err(|e| bad(e.0))?;
    let actor = crate::verification::service::actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &m.expected_fingerprint).await?;
    let id = if let Some(r) = previous {
        r.id.clone()
    } else {
        next(&mut tx, p, "TRACE").await?
    };
    let record = LinkRecord {
        id: id.clone(),
        project_id: p.to_string(),
        input,
        origin: Origin::EngineerCreated,
        revision: previous.map(|r| r.revision + 1).unwrap_or(1),
        fingerprint: w.fingerprint,
        actor,
        created_at: now(),
    };
    sqlx::query("INSERT INTO traceability_links VALUES (?,?,?) ON CONFLICT(project_id,id) DO UPDATE SET snapshot=excluded.snapshot").bind(p.to_string()).bind(&id).bind(encode(&record)).execute(&mut *tx).await?;
    sqlx::query("INSERT INTO traceability_link_revisions VALUES (?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(record.revision)
        .bind(encode(&record))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
pub async fn review_link(s: &AppState, p: Uuid, id: &str, m: Mutation) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    let record = w
        .relationships
        .iter()
        .find(|r| r.id == id && Some(r.revision) == m.expected_revision)
        .ok_or_else(|| {
            bad("Only this project's current proposed relationship revision can be reviewed")
        })?;
    let input: ReviewInput = parse(m.input)?;
    text(&input.rationale, 4000)?;
    if matches!(
        input.status,
        ReviewStatus::SystemDerived | ReviewStatus::Stale
    ) {
        return Err(bad(
            "System-derived and stale statuses are computed, not engineer assignments",
        ));
    }
    if input.status == ReviewStatus::Approved {
        let mut g = w.assessment.graph.clone();
        g.edges.retain(|e| e.id != id);
        engine::validate_link(&g, &record.input).map_err(|e| bad(e.0))?;
    }
    let actor = crate::verification::service::actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &m.expected_fingerprint).await?;
    let rid = next(&mut tx, p, "TRREVIEW").await?;
    let review = EdgeReview {
        id: rid.clone(),
        edge_id: id.into(),
        edge_revision: record.revision,
        input,
        actor,
        created_at: now(),
    };
    sqlx::query("INSERT INTO traceability_edge_reviews VALUES (?,?,?,?)")
        .bind(p.to_string())
        .bind(&rid)
        .bind(id)
        .bind(encode(&review))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(rid)
}
pub async fn review_issue(s: &AppState, p: Uuid, m: Mutation) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    let input: IssueReviewInput = parse(m.input)?;
    text(&input.rationale, 4000)?;
    if !w.assessment.issues.iter().any(|i| i.id == input.issue_id) {
        return Err(bad("Unknown current traceability issue"));
    }
    if input.status == IssueStatus::Resolved {
        return Err(bad(
            "Resolve the source relationship and rebuild; a review cannot fabricate corrected traceability",
        ));
    }
    if input.status == IssueStatus::AcceptedRisk {
        text(input.known_risk.as_deref().unwrap_or(""), 4000)?;
        text(input.corrective_action.as_deref().unwrap_or(""), 4000)?;
    }
    let actor = crate::verification::service::actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &m.expected_fingerprint).await?;
    let id = next(&mut tx, p, "TIREVIEW").await?;
    let review = IssueReview {
        id: id.clone(),
        input,
        fingerprint: w.fingerprint,
        actor,
        created_at: now(),
    };
    sqlx::query("INSERT INTO traceability_issue_reviews VALUES (?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(encode(&review))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
pub async fn impact(s: &AppState, p: Uuid, m: Mutation) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    let input: ImpactInput = parse(m.input)?;
    let mut result = engine::impact(&w.assessment.graph, input).map_err(|e| bad(e.0))?;
    result.actor = crate::verification::service::actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &m.expected_fingerprint).await?;
    let id = next(&mut tx, p, "IMPACT").await?;
    result.id = id.clone();
    sqlx::query("INSERT INTO traceability_impacts VALUES (?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(encode(&result))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ImpactReviewInput {
    rationale: String,
}
pub async fn review_impact(
    s: &AppState,
    p: Uuid,
    id: &str,
    m: Mutation,
) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    let input: ImpactReviewInput = parse(m.input)?;
    text(&input.rationale, 4000)?;
    if !w
        .impacts
        .iter()
        .any(|i| i.id == id && i.fingerprint == w.fingerprint)
    {
        return Err(bad("Impact analysis is stale or not in this project"));
    }
    let actor = crate::verification::service::actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &m.expected_fingerprint).await?;
    let rid = next(&mut tx, p, "IMREVIEW").await?;
    let review = ImpactReview {
        id: rid.clone(),
        impact_id: id.into(),
        rationale: input.rationale,
        actor,
        created_at: now(),
    };
    sqlx::query("INSERT INTO traceability_impact_reviews VALUES (?,?,?,?)")
        .bind(p.to_string())
        .bind(&rid)
        .bind(id)
        .bind(encode(&review))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(rid)
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Approval {
    rationale: String,
    acknowledged: bool,
}
pub async fn approve(s: &AppState, p: Uuid, m: Mutation) -> Result<String, ApiError> {
    let w = workspace(s, p).await?;
    let input: Approval = parse(m.input)?;
    text(&input.rationale, 4000)?;
    if !w.prerequisite_met || !input.acknowledged {
        return Err(bad(
            "Current compatible source baselines and explicit assessment acknowledgment required",
        ));
    }
    if w.assessment.graph.edges.iter().any(|e| {
        matches!(
            e.review_status,
            ReviewStatus::PendingReview | ReviewStatus::NeedsClarification
        )
    }) {
        return Err(bad(
            "Review proposed relationships before approving traceability",
        ));
    }
    if w.assessment.issues.iter().any(|i| {
        !matches!(
            i.status,
            IssueStatus::AcceptedRisk | IssueStatus::NotApplicable | IssueStatus::Resolved
        )
    }) {
        return Err(bad(
            "Explicitly review each unresolved traceability issue and record exceptions",
        ));
    }
    let actor = crate::verification::service::actor(&m.actor)?;
    let mut tx = s.store.pool.begin().await?;
    guard(&mut tx, s, p, &m.expected_fingerprint).await?;
    let stamp = review_stamp(&mut tx, p).await?;
    if m.expected_review_stamp.as_deref() != Some(stamp.as_str()) {
        return Err(bad("Issue review history changed; refresh approval"));
    }
    let version: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(version),0)+1 FROM traceability_baselines WHERE project_id=?",
    )
    .bind(p.to_string())
    .fetch_one(&mut *tx)
    .await?;
    let id = if let Some(b) = w.baselines.first() {
        b.id.clone()
    } else {
        next(&mut tx, p, "TRACEBASE").await?
    };
    let approval_status = if w.assessment.issues.is_empty() {
        "APPROVED"
    } else {
        "APPROVED_WITH_EXCEPTIONS"
    }
    .to_string();
    let baseline = Baseline {
        id: id.clone(),
        project_id: p.to_string(),
        version,
        fingerprint: w.fingerprint,
        review_stamp: stamp,
        assessment: w.assessment,
        edge_reviews: w.edge_reviews,
        issue_reviews: w.issue_reviews,
        approval_status,
        actor,
        rationale: input.rationale,
        approved_at: now(),
    };
    sqlx::query("INSERT INTO traceability_baselines VALUES (?,?,?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(version)
        .bind(&baseline.fingerprint)
        .bind(encode(&baseline))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(id)
}
