use super::*;
use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};
use sqlx::{Row, SqliteConnection};
pub fn encode<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).expect("typed functional record")
}
pub fn token<T: Serialize>(v: T) -> String {
    serde_json::to_value(v)
        .expect("enum")
        .as_str()
        .expect("enum string")
        .into()
}
pub fn decode<T: DeserializeOwned>(s: &str) -> Result<T, ApiError> {
    serde_json::from_str(s).map_err(|_| ApiError::bad_request("Invalid stored functional record"))
}
pub async fn next(tx: &mut SqliteConnection, p: Uuid, kind: &str) -> Result<String, ApiError> {
    crate::research::store::next(tx, p, kind).await
}
pub async fn rows(
    conn: &mut SqliteConnection,
    p: Uuid,
    table: &str,
) -> Result<Vec<Value>, ApiError> {
    sqlx::query(&format!(
        "SELECT * FROM {table} WHERE project_id=? ORDER BY rowid"
    ))
    .bind(p.to_string())
    .fetch_all(conn)
    .await?
    .iter()
    .map(|r| {
        let mut v = serde_json::Map::new();
        use sqlx::{Column, TypeInfo, ValueRef};
        for c in r.columns() {
            let raw = r.try_get_raw(c.name())?;
            let value = if raw.is_null() {
                Value::Null
            } else if raw.type_info().name() == "INTEGER" {
                json!(r.try_get::<i64, _>(c.name())?)
            } else {
                json!(r.try_get::<String, _>(c.name())?)
            };
            v.insert(c.name().into(), value);
        }
        Ok(Value::Object(v))
    })
    .collect()
}
pub fn field(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().into()
}
pub fn read<T: DeserializeOwned>(v: Value) -> Result<T, ApiError> {
    serde_json::from_value(v).map_err(|_| ApiError::bad_request("Invalid stored functional record"))
}
pub fn expand(v: &mut Value, keys: &[&str]) -> Result<(), ApiError> {
    for k in keys {
        v[*k] = serde_json::from_str(v[*k].as_str().unwrap_or("null"))
            .map_err(|_| ApiError::bad_request("Invalid functional JSON field"))?;
    }
    Ok(())
}
pub async fn stamp(conn: &mut SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    let mut state = crate::comparison::store::stamp(conn, p).await?.into_bytes();
    for table in [
        "architecture_selections",
        "functional_blocks",
        "functional_allocations",
        "functional_dependencies",
        "functional_interfaces",
        "functional_issue_reviews",
        "functional_decompositions",
    ] {
        let rows = rows(conn, p, table).await?;
        state.extend_from_slice(table.as_bytes());
        state.extend_from_slice(encode(&rows).as_bytes());
    }
    Ok(format!("{:x}", Sha256::digest(state)))
}
pub async fn guard(conn: &mut SqliteConnection, p: Uuid, expected: &str) -> Result<(), ApiError> {
    if stamp(conn, p).await? != expected {
        return Err(ApiError(
            axum::http::StatusCode::CONFLICT,
            "FUNCTIONAL_STALE",
            "Functional inputs changed; refresh, validate and review again".into(),
        ));
    }
    Ok(())
}
pub fn issue_fingerprint(i: &Issue, w: &FunctionalWorkspace) -> String {
    let blocks = w
        .blocks
        .iter()
        .filter(|b| i.block_ids.contains(&b.id))
        .map(|b| &b.input)
        .collect::<Vec<_>>();
    let interfaces = w
        .interfaces
        .iter()
        .filter(|v| {
            i.block_ids.contains(&v.input.source_block_id)
                || i.block_ids.contains(&v.input.target_block_id)
        })
        .map(|v| &v.input)
        .collect::<Vec<_>>();
    let dependencies = w
        .dependencies
        .iter()
        .filter(|v| {
            i.block_ids.contains(&v.input.source_block_id)
                || i.block_ids.contains(&v.input.target_block_id)
        })
        .map(|v| &v.input)
        .collect::<Vec<_>>();
    let requirements = w
        .approved_requirements
        .iter()
        .filter(|r| i.requirement_ids.contains(&r.id))
        .map(|r| (&r.id, &r.content))
        .collect::<Vec<_>>();
    crate::verification::store::digest(&(
        &i.category,
        &i.description,
        &i.severity,
        &i.block_ids,
        &i.requirement_ids,
        &i.evidence_ids,
        blocks,
        interfaces,
        dependencies,
        requirements,
    ))
}
pub async fn archive<T: Serialize>(
    tx: &mut SqliteConnection,
    p: Uuid,
    id: &str,
    revision: i64,
    kind: &str,
    value: &T,
) -> Result<(), ApiError> {
    archive_as(tx, p, id, revision, kind, value, "LOCAL_ENGINEER").await
}
pub async fn archive_as<T: Serialize>(
    tx: &mut SqliteConnection,
    p: Uuid,
    id: &str,
    revision: i64,
    kind: &str,
    value: &T,
    actor: &str,
) -> Result<(), ApiError> {
    sqlx::query("INSERT OR IGNORE INTO functional_revisions(project_id,entity_id,revision,entity_type,snapshot,actor) VALUES (?,?,?,?,?,?)").bind(p.to_string()).bind(id).bind(revision).bind(kind).bind(encode(value)).bind(actor).execute(tx).await?;
    Ok(())
}
pub async fn links(
    tx: &mut SqliteConnection,
    p: Uuid,
    table: &str,
    column: &str,
    id: &str,
    ids: &[String],
) -> Result<(), ApiError> {
    sqlx::query(&format!(
        "DELETE FROM {table} WHERE project_id=? AND {column}=?"
    ))
    .bind(p.to_string())
    .bind(id)
    .execute(&mut *tx)
    .await?;
    for e in ids {
        sqlx::query(&format!(
            "INSERT INTO {table}(project_id,{column},evidence_id) VALUES (?,?,?)"
        ))
        .bind(p.to_string())
        .bind(id)
        .bind(e)
        .execute(&mut *tx)
        .await?;
    }
    Ok(())
}
pub async fn load(
    store: &ProjectStore,
    p: Uuid,
    c: &crate::comparison::service::Context,
) -> Result<FunctionalWorkspace, ApiError> {
    let selection = c
        .workspace
        .selections
        .iter()
        .rev()
        .find(|s| s.status == "CURRENT")
        .or_else(|| c.workspace.selections.last())
        .cloned();
    let current = selection.as_ref().is_some_and(|s| s.status == "CURRENT");
    let sid = selection.as_ref().map(|s| s.id.clone()).unwrap_or_default();
    let mut tx = store.pool.begin().await?;
    if crate::comparison::store::stamp(&mut tx, p).await? != c.workspace.fingerprint {
        return Err(ApiError(
            axum::http::StatusCode::CONFLICT,
            "PROJECT_BUSY",
            "Selected baseline changed while reading; refresh".into(),
        ));
    }
    let latest: Option<String> = sqlx::query_scalar(
        "SELECT id FROM architecture_selections WHERE project_id=? ORDER BY rowid DESC LIMIT 1",
    )
    .bind(p.to_string())
    .fetch_optional(&mut *tx)
    .await?;
    if latest.as_deref() != c.workspace.selections.last().map(|s| s.id.as_str()) {
        return Err(ApiError::bad_request(
            "Selection changed while reading; refresh",
        ));
    }
    let mut tables = std::collections::BTreeMap::new();
    for name in [
        "functional_blocks",
        "functional_block_evidence",
        "functional_block_requirements",
        "functional_allocations",
        "functional_allocation_evidence",
        "functional_dependencies",
        "functional_dependency_evidence",
        "functional_interfaces",
        "functional_interface_evidence",
        "functional_issue_reviews",
        "functional_decompositions",
        "functional_validations",
        "functional_baselines",
        "functional_baseline_records",
    ] {
        tables.insert(name, rows(&mut tx, p, name).await?);
    }
    let fingerprint = stamp(&mut tx, p).await?;
    tx.commit().await?;
    let evidence_links = |table: &str, col: &str, id: &str| -> Value {
        json!(
            tables[table]
                .iter()
                .filter(|v| v[col] == id)
                .map(|v| field(v, "evidence_id"))
                .collect::<Vec<_>>()
        )
    };
    let mut allocations = vec![];
    for mut v in tables["functional_allocations"]
        .iter()
        .filter(|v| v["selection_id"] == sid)
        .cloned()
    {
        v["partial"] = json!(v["partial"] == 1);
        v["evidence_ids"] = evidence_links(
            "functional_allocation_evidence",
            "allocation_id",
            &field(&v, "id"),
        );
        v.as_object_mut().expect("row").remove("project_id");
        v.as_object_mut().expect("row").remove("selection_id");
        allocations.push(read::<Allocation>(v)?);
    }
    let mut blocks = vec![];
    for mut v in tables["functional_blocks"]
        .iter()
        .filter(|v| v["selection_id"] == sid && v["deleted_at"].is_null())
        .cloned()
    {
        expand(
            &mut v,
            &[
                "roles",
                "capability_ids",
                "assumptions",
                "limitations",
                "original",
            ],
        )?;
        v["requirement_ids"] = json!(
            tables["functional_block_requirements"]
                .iter()
                .filter(|r| r["block_id"] == v["id"])
                .map(|r| field(r, "requirement_id"))
                .collect::<Vec<_>>()
        );
        v["evidence_ids"] =
            evidence_links("functional_block_evidence", "block_id", &field(&v, "id"));
        v["review_required"] = json!(!current);
        v["verification_status"] = json!("NOT_VERIFIED");
        v.as_object_mut().expect("row").remove("deleted_at");
        blocks.push(read::<FunctionalBlock>(v)?);
    }
    let mut dependencies = vec![];
    for mut v in tables["functional_dependencies"]
        .iter()
        .filter(|v| v["selection_id"] == sid)
        .cloned()
    {
        v["evidence_ids"] = evidence_links(
            "functional_dependency_evidence",
            "dependency_id",
            &field(&v, "id"),
        );
        v.as_object_mut().expect("row").remove("project_id");
        v.as_object_mut().expect("row").remove("selection_id");
        dependencies.push(read(v)?);
    }
    let mut interfaces = vec![];
    for mut v in tables["functional_interfaces"]
        .iter()
        .filter(|v| v["selection_id"] == sid)
        .cloned()
    {
        expand(&mut v, &["parameters", "assumptions"])?;
        v["evidence_ids"] = evidence_links(
            "functional_interface_evidence",
            "interface_id",
            &field(&v, "id"),
        );
        v.as_object_mut().expect("row").remove("project_id");
        v.as_object_mut().expect("row").remove("selection_id");
        interfaces.push(read(v)?);
    }
    let validations = tables["functional_validations"]
        .iter()
        .filter(|v| v["selection_id"] == sid)
        .cloned()
        .map(|mut v| {
            expand(&mut v, &["issues", "allocations"])?;
            read(v)
        })
        .collect::<Result<Vec<_>, ApiError>>()?;
    let decomposition_runs = tables["functional_decompositions"]
        .iter()
        .filter(|v| v["selection_id"] == sid)
        .cloned()
        .map(|mut v| {
            expand(&mut v, &["assumptions", "risks", "missing_capabilities"])?;
            read(v)
        })
        .collect::<Result<Vec<_>, ApiError>>()?;
    let mut baselines = vec![];
    for mut v in tables["functional_baselines"].iter().cloned() {
        expand(
            &mut v,
            &["assumptions", "requirement_revisions", "evidence_revisions"],
        )?;
        v["acknowledged"] = json!(v["acknowledged"] == 1);
        if v["status"] == "CURRENT"
            && (!current || v["selection_id"] != sid || v["fingerprint"] != fingerprint)
        {
            v["status"] = json!("STALE_REVIEW_REQUIRED");
        }
        for (key, kind) in [
            ("blocks", "BLOCK"),
            ("dependencies", "DEP"),
            ("interfaces", "IF"),
            ("allocations", "ALLOC"),
            ("issues", "ISSUE"),
        ] {
            v[key] = json!(
                tables["functional_baseline_records"]
                    .iter()
                    .filter(|r| r["baseline_id"] == v["id"] && r["kind"] == kind)
                    .map(|r| decode::<Value>(&field(r, "snapshot")))
                    .collect::<Result<Vec<_>, _>>()?
            );
        }
        baselines.push(read(v)?);
    }
    let mut w = FunctionalWorkspace {
        selection,
        selection_current: current,
        fingerprint,
        blocks,
        dependencies,
        interfaces,
        allocations,
        allocation_matrix: vec![],
        issues: vec![],
        validations,
        baselines,
        approved_requirements: c
            .requirements
            .iter()
            .filter(|r| r.review_status == pcb_domain::requirements::ReviewStatus::Approved)
            .cloned()
            .collect(),
        evidence: c
            .research
            .evidence
            .iter()
            .filter(|e| {
                pcb_domain::comparison::valid_evidence(&e.id, &c.requirements, &c.research)
                    .is_some()
            })
            .cloned()
            .collect(),
        sources: c.research.sources.clone(),
        decomposition_runs,
        issue_review_history: vec![],
    };
    service::FunctionalValidationService::derive(&mut w);
    let contexts = w
        .issues
        .iter()
        .map(|i| (i.id.clone(), issue_fingerprint(i, &w)))
        .collect::<std::collections::BTreeMap<_, _>>();
    for i in &mut w.issues {
        if let Some(v) = tables["functional_issue_reviews"].iter().find(|v| {
            v["id"] == i.id && v["selection_id"] == sid && v["issue_fingerprint"] == contexts[&i.id]
        }) {
            let state: IssueStatus = read(v["status"].clone())?;
            i.status = if state == IssueStatus::Resolved && i.origin == IssueOrigin::RuleDetected {
                IssueStatus::Open
            } else {
                state
            };
            i.rationale = field(v, "rationale");
        }
    }
    // Legacy or changed-context decisions remain visible without waiving current issues.
    for row in &tables["functional_issue_reviews"] {
        w.issue_review_history.push(IssueDecisionHistory {
            issue_id: field(row, "id"),
            selection_id: field(row, "selection_id"),
            status: read(row["status"].clone())?,
            rationale: field(row, "rationale"),
            applicable: row["selection_id"] == sid
                && contexts
                    .get(&field(row, "id"))
                    .is_some_and(|fp| row["issue_fingerprint"] == *fp),
        });
    }
    for row in rows(
        &mut *store.pool.acquire().await?,
        p,
        "functional_issue_review_history",
    )
    .await?
    {
        let decision: Value = serde_json::from_str(row["snapshot"].as_str().unwrap_or("{}"))
            .map_err(|_| ApiError::bad_request("Invalid functional decision history"))?;
        w.issue_review_history.push(IssueDecisionHistory {
            issue_id: field(&row, "issue_id"),
            selection_id: field(&row, "selection_id"),
            status: read(decision["status"].clone())?,
            rationale: field(&decision, "rationale"),
            applicable: false,
        });
    }
    Ok(w)
}
