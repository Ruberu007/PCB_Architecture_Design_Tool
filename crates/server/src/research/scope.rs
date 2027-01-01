//! Conservative engineering dependency scope. Discovery alone is not a design input.
use crate::{error::ApiError, store::ProjectStore};
use pcb_domain::research::ResearchWorkspace;
use serde_json::Value;
use sqlx::SqliteConnection;
use std::collections::BTreeSet;
use uuid::Uuid;
fn strings(v: &Value, ids: &mut BTreeSet<String>) {
    match v {
        Value::String(s) => {
            ids.insert(s.clone());
        }
        Value::Array(a) => {
            for v in a {
                strings(v, ids);
            }
        }
        Value::Object(o) => {
            for v in o.values() {
                strings(v, ids);
            }
        }
        _ => {}
    }
}
pub async fn ids(c: &mut SqliteConnection, p: Uuid) -> Result<BTreeSet<String>, ApiError> {
    let mut ids = BTreeSet::new();
    for table in [
        "capability_evidence",
        "risk_evidence",
        "rating_evidence",
        "functional_block_evidence",
        "functional_allocation_evidence",
        "functional_dependency_evidence",
        "functional_interface_evidence",
    ] {
        ids.extend(
            sqlx::query_scalar::<_, String>(&format!(
                "SELECT evidence_id FROM {table} WHERE project_id=?"
            ))
            .bind(p.to_string())
            .fetch_all(&mut *c)
            .await?,
        );
    }
    let refs = sqlx::query_scalar::<_, String>(
        "SELECT reference_id FROM system_reference_links WHERE project_id=?",
    )
    .bind(p.to_string())
    .fetch_all(&mut *c)
    .await?;
    for id in refs {
        ids.insert(id.clone());
        for (table, field) in [
            ("reference_architecture_sources", "source_id"),
            ("reference_architecture_evidence", "evidence_id"),
        ] {
            ids.extend(
                sqlx::query_scalar::<_, String>(&format!(
                    "SELECT {field} FROM {table} WHERE project_id=? AND architecture_id=?"
                ))
                .bind(p.to_string())
                .bind(&id)
                .fetch_all(&mut *c)
                .await?,
            );
        }
    }
    // Frozen and editable engineering records both count. Unknown relationships
    // remain conservatively included; research sessions/discovery do not count.
    for table in [
        "functional_baseline_records",
        "power_records",
        "component_baseline_items",
        "verification_plans",
        "requirement_implementation_links",
        "verification_manual_evidence",
        "verification_assumptions",
    ] {
        for raw in sqlx::query_scalar::<_, String>(&format!(
            "SELECT snapshot FROM {table} WHERE project_id=?"
        ))
        .bind(p.to_string())
        .fetch_all(&mut *c)
        .await?
        {
            let v: Value = serde_json::from_str(&raw)
                .map_err(|_| ApiError::bad_request("Invalid engineering dependency snapshot"))?;
            strings(&v, &mut ids);
        }
    }
    Ok(ids)
}
pub async fn workspace(store: &ProjectStore, p: Uuid) -> Result<ResearchWorkspace, ApiError> {
    let mut w = store.research_workspace(p).await?;
    let mut connection = store.pool.acquire().await?;
    let mut ids = ids(&mut connection, p).await?;
    for raw in sqlx::query_scalar::<_, String>(
        "SELECT snapshot FROM completeness_dependencies WHERE project_id=?",
    )
    .bind(p.to_string())
    .fetch_all(&mut *connection)
    .await?
    {
        strings(
            &serde_json::from_str(&raw)
                .map_err(|_| ApiError::bad_request("Invalid completeness dependency"))?,
            &mut ids,
        );
    }
    drop(connection);
    w.evidence.retain(|e| ids.contains(&e.id));
    w.sources
        .retain(|s| ids.contains(&s.id) || w.evidence.iter().any(|e| e.source_id == s.id));
    w.architectures.retain(|a| ids.contains(&a.id));
    Ok(w)
}
pub async fn fingerprint(c: &mut SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    let ids = ids(c, p).await?;
    let mut values = vec![];
    let evidence = sqlx::query_as::<_,(String,String,String)>("SELECT id,source_id,id||':'||revision||':'||review_status||':'||source_hash FROM engineering_evidence WHERE project_id=? ORDER BY id")
        .bind(p.to_string()).fetch_all(&mut *c).await?;
    let source_ids = evidence
        .iter()
        .filter(|e| ids.contains(&e.0))
        .map(|e| e.1.clone())
        .collect::<BTreeSet<_>>();
    for (id, _, value) in evidence {
        if ids.contains(&id) {
            values.push(value);
        }
    }
    for (id,value) in sqlx::query_as::<_,(String,String)>("SELECT id,id||':'||revision||':'||status||':'||COALESCE(content_hash,'') FROM engineering_sources WHERE project_id=? ORDER BY id")
        .bind(p.to_string()).fetch_all(&mut *c).await? {
        if ids.contains(&id)||source_ids.contains(&id) {values.push(value);}
    }
    Ok(crate::verification::store::digest(&values))
}
