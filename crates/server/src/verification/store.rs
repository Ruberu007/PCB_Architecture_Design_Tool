use super::*;
pub use crate::selection::store::{all, decode, encode, next};
use sha2::{Digest, Sha256};
use sqlx::{Row, SqliteConnection};
pub fn digest<T: Serialize>(v: &T) -> String {
    format!("{:x}", Sha256::digest(encode(v)))
}
pub async fn fingerprint(
    c: &mut SqliteConnection,
    p: Uuid,
    s: &AppState,
) -> Result<String, ApiError> {
    let mut values = vec![
        engine::VERSION.to_string(),
        digest(&s.research.registry),
        crate::selection::store::fingerprints(c, p).await?.2,
    ];
    for table in [
        "component_baseline_revisions",
        "verification_plans",
        "requirement_implementation_links",
        "verification_manual_evidence",
        "verification_assumptions",
    ] {
        let field = if table == "component_baseline_revisions" {
            "id||':'||version||':'||fingerprint"
        } else {
            "snapshot"
        };
        for r in sqlx::query(&format!(
            "SELECT {field} AS item FROM {table} WHERE project_id=? ORDER BY rowid"
        ))
        .bind(p.to_string())
        .fetch_all(&mut *c)
        .await?
        {
            values.push(r.get("item"));
        }
    }
    for query in [
        "SELECT id||':'||revision||':'||status||':'||COALESCE(content_hash,'') AS item FROM engineering_sources WHERE project_id=? ORDER BY id",
        "SELECT id||':'||revision||':'||review_status||':'||source_hash AS item FROM engineering_evidence WHERE project_id=? ORDER BY id",
    ] {
        values.extend(
            sqlx::query_scalar::<_, String>(query)
                .bind(p.to_string())
                .fetch_all(&mut *c)
                .await?,
        );
    }
    Ok(digest(&values))
}
pub async fn review_stamp(c: &mut SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    Ok(digest(
        &sqlx::query_scalar::<_, String>(
            "SELECT snapshot FROM verification_review_records WHERE project_id=? ORDER BY rowid",
        )
        .bind(p.to_string())
        .fetch_all(c)
        .await?,
    ))
}
pub async fn guard(
    c: &mut SqliteConnection,
    p: Uuid,
    expected: &str,
    s: &AppState,
) -> Result<(), ApiError> {
    if fingerprint(c, p, s).await? != expected {
        return Err(ApiError(
            axum::http::StatusCode::CONFLICT,
            "VERIFICATION_INPUTS_CHANGED",
            "Verification inputs changed; refresh current baselines and plans".into(),
        ));
    }
    Ok(())
}
#[allow(clippy::too_many_arguments)] // Common immutable audit envelope plus typed entity.
pub async fn audit<T: Serialize>(
    c: &mut SqliteConnection,
    p: Uuid,
    kind: &str,
    id: &str,
    action: &str,
    who: &str,
    why: &str,
    value: &T,
) -> Result<(), ApiError> {
    let aid = next(c, p, "VAUDIT").await?;
    sqlx::query("INSERT INTO verification_audit_events VALUES (?,?,?,?,?,?,?,?,?)")
        .bind(p.to_string())
        .bind(aid)
        .bind(id)
        .bind(kind)
        .bind(action)
        .bind(who)
        .bind(why)
        .bind(encode(value))
        .bind(now())
        .execute(c)
        .await?;
    Ok(())
}
pub async fn run(s: &AppState, p: Uuid, id: &str) -> Result<Run, ApiError> {
    let row =
        sqlx::query("SELECT snapshot,status FROM verification_runs WHERE project_id=? AND id=?")
            .bind(p.to_string())
            .bind(id)
            .fetch_optional(&s.store.pool)
            .await?
            .ok_or_else(|| bad("Verification run not found in this project"))?;
    let mut run: Run = decode(&row.get::<String, _>("snapshot"))?;
    let status: String = row.get("status");
    if status != run.status {
        run.status = status;
        run.error_summary = Some("Run interrupted or cancelled; historical inputs retained".into());
    }
    run.results = sqlx::query_scalar::<_, String>(
        "SELECT snapshot FROM verification_results WHERE project_id=? AND run_id=? ORDER BY rowid",
    )
    .bind(p.to_string())
    .bind(id)
    .fetch_all(&s.store.pool)
    .await?
    .iter()
    .map(|v| decode(v))
    .collect::<Result<_, _>>()?;
    run.calculations=sqlx::query_scalar::<_,String>("SELECT snapshot FROM verification_calculations WHERE project_id=? AND run_id=? ORDER BY rowid").bind(p.to_string()).bind(id).fetch_all(&s.store.pool).await?.iter().map(|v|decode(v)).collect::<Result<_,_>>()?;
    run.issues = sqlx::query_scalar::<_, String>(
        "SELECT snapshot FROM verification_issues WHERE project_id=? AND run_id=? ORDER BY rowid",
    )
    .bind(p.to_string())
    .bind(id)
    .fetch_all(&s.store.pool)
    .await?
    .iter()
    .map(|v| decode(v))
    .collect::<Result<_, _>>()?;
    Ok(run)
}
pub async fn runs(s: &AppState, p: Uuid) -> Result<Vec<Run>, ApiError> {
    let ids = sqlx::query_scalar::<_, String>(
        "SELECT id FROM verification_runs WHERE project_id=? ORDER BY rowid",
    )
    .bind(p.to_string())
    .fetch_all(&s.store.pool)
    .await?;
    let mut out = vec![];
    for id in ids {
        out.push(run(s, p, &id).await?);
    }
    Ok(out)
}
pub async fn header(c: &mut SqliteConnection, p: Uuid, run: &Run) -> Result<(), ApiError> {
    let mut record = run.clone();
    record.results.clear();
    record.calculations.clear();
    record.issues.clear();
    sqlx::query("UPDATE verification_runs SET status=?,snapshot=? WHERE project_id=? AND id=?")
        .bind(&run.status)
        .bind(encode(&record))
        .bind(p.to_string())
        .bind(&run.id)
        .execute(c)
        .await?;
    Ok(())
}
pub async fn snapshot<T: Serialize>(
    c: &mut SqliteConnection,
    p: Uuid,
    run: &str,
    kind: &str,
    id: &str,
    value: &T,
) -> Result<(), ApiError> {
    sqlx::query("INSERT INTO verification_run_inputs VALUES (?,?,?,?,?)")
        .bind(p.to_string())
        .bind(run)
        .bind(kind)
        .bind(id)
        .bind(encode(value))
        .execute(c)
        .await?;
    Ok(())
}
