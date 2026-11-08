use super::*;
use serde::{Serialize, de::DeserializeOwned};
use sqlx::{Column, Row, SqliteConnection, TypeInfo, ValueRef};
use std::collections::BTreeMap;
pub fn encode<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).expect("typed comparison data")
}
pub fn token<T: Serialize>(v: T) -> String {
    serde_json::to_value(v)
        .expect("enum")
        .as_str()
        .expect("enum string")
        .into()
}
pub fn decode<T: DeserializeOwned>(v: Value) -> Result<T, ApiError> {
    serde_json::from_value(v).map_err(|_| {
        ApiError(
            StatusCode::INTERNAL_SERVER_ERROR,
            "COMPARISON_STORAGE",
            "Stored comparison data could not be read".into(),
        )
    })
}
pub fn missing() -> ApiError {
    ApiError(
        StatusCode::NOT_FOUND,
        "COMPARISON_NOT_FOUND",
        "Comparison record not found in this project".into(),
    )
}
pub async fn next(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    p: Uuid,
    kind: &str,
) -> Result<String, ApiError> {
    crate::research::store::next(tx, p, kind).await
}
async fn rows(conn: &mut SqliteConnection, p: Uuid, table: &str) -> Result<Vec<Value>, ApiError> {
    let rows = sqlx::query(&format!(
        "SELECT * FROM {table} WHERE project_id=? ORDER BY rowid"
    ))
    .bind(p.to_string())
    .fetch_all(conn)
    .await?;
    rows.iter()
        .map(|r| {
            let mut o = serde_json::Map::new();
            for c in r.columns() {
                let raw = r.try_get_raw(c.name())?;
                let v = if raw.is_null() {
                    Value::Null
                } else {
                    match raw.type_info().name() {
                        "INTEGER" => json!(r.try_get::<i64, _>(c.name())?),
                        "REAL" => json!(r.try_get::<f64, _>(c.name())?),
                        _ => json!(r.try_get::<String, _>(c.name())?),
                    }
                };
                o.insert(c.name().into(), v);
            }
            Ok(Value::Object(o))
        })
        .collect()
}
fn list(
    tables: &BTreeMap<&str, Vec<Value>>,
    table: &str,
    parent: &str,
    id: &str,
    child: &str,
) -> Vec<String> {
    tables[table]
        .iter()
        .filter(|r| r[parent] == id)
        .filter_map(|r| r[child].as_str().map(str::to_owned))
        .collect()
}
fn json_fields(v: &mut Value, keys: &[&str]) -> Result<(), ApiError> {
    for k in keys {
        v[*k] = serde_json::from_str(v[*k].as_str().ok_or_else(missing)?).map_err(|_| missing())?;
    }
    Ok(())
}
pub async fn stamp(conn: &mut SqliteConnection, p: Uuid) -> Result<String, ApiError> {
    let mut state = Vec::new();
    for (table, columns) in [
        (
            "engineering_requirements",
            "id,content_revision,review_status,deleted_at",
        ),
        ("engineering_sources", "id,revision,status,content_hash"),
        ("engineering_evidence", "id,revision,review_status"),
        ("reference_architectures", "id,revision,status"),
        ("system_architectures", "id,revision,status"),
        ("architecture_risks", "id,revision,status"),
        ("risk_settings", "medium,high,critical,revision"),
        (
            "comparison_criteria",
            "comparison_id,id,name,category,description,weight,direction,evaluation_method,enabled,normalization,minimum,maximum,target,unit",
        ),
        (
            "comparison_ratings",
            "comparison_id,architecture_id,criterion_id,value,rationale,timestamp",
        ),
        ("system_notes", "architecture_id,id,status"),
        (
            "rating_evidence",
            "comparison_id,architecture_id,criterion_id,evidence_id",
        ),
    ] {
        // Unrelated research discoveries are not comparison inputs. Track only
        // sources/evidence reachable from candidate capabilities, risks, ratings
        // or explicitly linked reference architectures.
        let evidence = "SELECT evidence_id FROM capability_evidence WHERE project_id=t.project_id UNION SELECT evidence_id FROM risk_evidence WHERE project_id=t.project_id UNION SELECT evidence_id FROM rating_evidence WHERE project_id=t.project_id UNION SELECT evidence_id FROM reference_architecture_evidence WHERE project_id=t.project_id AND architecture_id IN (SELECT reference_id FROM system_reference_links WHERE project_id=t.project_id)";
        let scope = match table {
            "engineering_evidence" => format!(" AND id IN ({evidence})"),
            "engineering_sources" => format!(" AND (id IN (SELECT source_id FROM engineering_evidence WHERE project_id=t.project_id AND id IN ({evidence})) OR id IN (SELECT source_id FROM reference_architecture_sources WHERE project_id=t.project_id AND architecture_id IN (SELECT reference_id FROM system_reference_links WHERE project_id=t.project_id)))"),
            "reference_architectures" => " AND id IN (SELECT reference_id FROM system_reference_links WHERE project_id=t.project_id)".into(),
            _ => String::new(),
        };
        let rows = sqlx::query(&format!(
            "SELECT {columns} FROM {table} AS t WHERE project_id=?{scope} ORDER BY rowid"
        ))
        .bind(p.to_string())
        .fetch_all(&mut *conn)
        .await?;
        for r in rows {
            state.extend_from_slice(table.as_bytes());
            for c in r.columns() {
                let raw = r.try_get_raw(c.name())?;
                let v = if raw.is_null() {
                    "null".into()
                } else {
                    match raw.type_info().name() {
                        "INTEGER" => r.try_get::<i64, _>(c.name())?.to_string(),
                        "REAL" => r.try_get::<f64, _>(c.name())?.to_string(),
                        _ => r.try_get::<String, _>(c.name())?,
                    }
                };
                state.extend_from_slice(&(v.len() as u64).to_le_bytes());
                state.extend_from_slice(v.as_bytes());
            }
        }
    }
    Ok(format!("{:x}", sha2::Sha256::digest(state)))
}
pub async fn guard(conn: &mut SqliteConnection, p: Uuid, expected: &str) -> Result<(), ApiError> {
    if stamp(conn, p).await? != expected {
        return Err(ApiError(
            StatusCode::CONFLICT,
            "COMPARISON_STALE",
            "Project inputs changed. Reload and reevaluate before continuing".into(),
        ));
    }
    Ok(())
}
impl crate::store::ProjectStore {
    pub async fn comparison_stamp(&self, p: Uuid) -> Result<String, ApiError> {
        let mut conn = self.pool.acquire().await?;
        stamp(&mut conn, p).await
    }
    pub async fn comparison_workspace(&self, p: Uuid) -> Result<ComparisonWorkspace, ApiError> {
        if self.get(p).await?.is_none() {
            return Err(missing());
        }
        let mut tx = self.pool.begin().await?;
        let fingerprint = stamp(&mut tx, p).await?;
        let mut t = BTreeMap::new();
        for table in [
            "system_architectures",
            "system_reference_links",
            "system_capabilities",
            "capability_requirements",
            "capability_evidence",
            "system_notes",
            "architecture_risks",
            "risk_evidence",
            "risk_settings",
            "comparison_sessions",
            "comparison_members",
            "comparison_criteria",
            "comparison_ratings",
            "rating_evidence",
            "comparison_evaluations",
            "comparison_results",
            "architecture_recommendations",
            "architecture_selections",
            "selection_requirements",
            "selection_evidence",
        ] {
            t.insert(table, rows(&mut tx, p, table).await?);
        }
        tx.commit().await?;
        let bands = if let Some(r) = t["risk_settings"].first() {
            decode::<SeverityBands>(
                json!({"medium":r["medium"],"high":r["high"],"critical":r["critical"]}),
            )?
        } else {
            SeverityBands::default()
        };
        let mut architectures = vec![];
        for row in &t["system_architectures"] {
            let mut v = row.clone();
            let id = row["id"].as_str().unwrap();
            v["reference_ids"] = json!(list(
                &t,
                "system_reference_links",
                "architecture_id",
                id,
                "reference_id"
            ));
            let mut capabilities = vec![];
            for c in t["system_capabilities"]
                .iter()
                .filter(|c| c["architecture_id"] == id)
            {
                let mut c = c.clone();
                c.as_object_mut().unwrap().remove("project_id");
                c.as_object_mut().unwrap().remove("architecture_id");
                let cid = c["id"].as_str().unwrap().to_owned();
                for (key, table, child) in [
                    (
                        "requirement_ids",
                        "capability_requirements",
                        "requirement_id",
                    ),
                    ("evidence_ids", "capability_evidence", "evidence_id"),
                ] {
                    c[key] = json!(
                        t[table]
                            .iter()
                            .filter(|r| r["architecture_id"] == id && r["capability_id"] == cid)
                            .map(|r| r[child].clone())
                            .collect::<Vec<_>>()
                    );
                }
                json_fields(&mut c, &["assumptions", "limitations"])?;
                c["coverage_status"] = json!("UNKNOWN");
                capabilities.push(decode::<Capability>(c)?);
            }
            v["capabilities"] = json!(capabilities);
            v["assumptions"]=json!(t["system_notes"].iter().filter(|r|r["architecture_id"]==id&&r["kind"]=="ASSUMPTION").map(|r|json!({"id":r["id"],"text":r["text"],"status":r["status"],"verification_status":"NOT_VERIFIED"})).collect::<Vec<_>>());
            v["limitations"] = json!(
                t["system_notes"]
                    .iter()
                    .filter(|r| r["architecture_id"] == id && r["kind"] == "LIMITATION")
                    .map(|r| r["text"].clone())
                    .collect::<Vec<_>>()
            );
            v["integration_compatibility"] = json!("NOT_VERIFIED");
            v["verification_status"] = json!("UNVERIFIED");
            architectures.push(decode::<SystemArchitecture>(v)?);
        }
        let mut risks = vec![];
        for row in &t["architecture_risks"] {
            let mut v = row.clone();
            v.as_object_mut().unwrap().remove("project_id");
            v["evidence_ids"] = json!(list(
                &t,
                "risk_evidence",
                "risk_id",
                row["id"].as_str().unwrap(),
                "evidence_id"
            ));
            let input: RiskInput = decode(
                json!({"category":v["category"],"description":v["description"],"likelihood":v["likelihood"],"impact":v["impact"],"mitigation":v["mitigation"],"evidence_ids":v["evidence_ids"]}),
            )?;
            v["score"] = json!(input.score());
            v["severity"] = json!(bands.severity(input.score()));
            risks.push(decode::<ArchitectureRisk>(v)?);
        }
        let mut comparisons = vec![];
        for row in &t["comparison_sessions"] {
            let mut v = row.clone();
            let id = row["id"].as_str().unwrap();
            v["architecture_ids"] = json!(list(
                &t,
                "comparison_members",
                "comparison_id",
                id,
                "architecture_id"
            ));
            let mut criteria = vec![];
            for c in t["comparison_criteria"]
                .iter()
                .filter(|c| c["comparison_id"] == id)
            {
                let mut c = c.clone();
                c.as_object_mut().unwrap().remove("project_id");
                c.as_object_mut().unwrap().remove("comparison_id");
                c["enabled"] = json!(c["enabled"] == 1);
                criteria.push(decode::<Criterion>(c)?);
            }
            v["criteria"] = json!(criteria);
            let mut ratings = vec![];
            for r in t["comparison_ratings"]
                .iter()
                .filter(|r| r["comparison_id"] == id)
            {
                let mut r = r.clone();
                r.as_object_mut().unwrap().remove("project_id");
                r.as_object_mut().unwrap().remove("comparison_id");
                r["evidence_ids"] = json!(
                    t["rating_evidence"]
                        .iter()
                        .filter(|e| e["comparison_id"] == id
                            && e["architecture_id"] == r["architecture_id"]
                            && e["criterion_id"] == r["criterion_id"])
                        .map(|r| r["evidence_id"].clone())
                        .collect::<Vec<_>>()
                );
                ratings.push(decode::<Rating>(r)?);
            }
            v["ratings"] = json!(ratings);
            let mut evaluations = vec![];
            for e in t["comparison_evaluations"]
                .iter()
                .filter(|e| e["comparison_id"] == id)
            {
                let mut e = e.clone();
                json_fields(&mut e, &["inputs"])?;
                e["results"] = json!(
                    t["comparison_results"]
                        .iter()
                        .filter(|r| r["evaluation_id"] == e["id"])
                        .map(|r| serde_json::from_str::<Value>(r["result"].as_str().unwrap()))
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(|_| missing())?
                );
                e["status"] = json!(if e["fingerprint"] == fingerprint {
                    "CURRENT"
                } else {
                    "STALE_REVIEW_REQUIRED"
                });
                evaluations.push(decode::<EvaluationRun>(e)?);
            }
            if evaluations.last().is_some_and(|e| e.status != "CURRENT") {
                v["status"] = json!("STALE_REVIEW_REQUIRED");
            }
            v["evaluations"] = json!(evaluations);
            let mut recommendations = vec![];
            for r in t["architecture_recommendations"]
                .iter()
                .filter(|r| r["comparison_id"] == id)
            {
                let mut v: Value =
                    serde_json::from_str(r["result"].as_str().unwrap()).map_err(|_| missing())?;
                for key in [
                    "id",
                    "comparison_id",
                    "evaluation_id",
                    "provider",
                    "model",
                    "created_at",
                    "review_status",
                ] {
                    v[key] = r[key].clone();
                }
                recommendations.push(decode::<Recommendation>(v)?);
            }
            v["recommendations"] = json!(recommendations);
            comparisons.push(decode::<ComparisonSession>(v)?);
        }
        let mut selections = vec![];
        for row in &t["architecture_selections"] {
            let mut v = row.clone();
            json_fields(
                &mut v,
                &["known_risks", "unverified_requirements", "baseline"],
            )?;
            v["acknowledged"] = json!(v["acknowledged"] == 1);
            for (field, table, col, rev) in [
                (
                    "requirement_revisions",
                    "selection_requirements",
                    "requirement_id",
                    "content_revision",
                ),
                (
                    "evidence_revisions",
                    "selection_evidence",
                    "evidence_id",
                    "revision",
                ),
            ] {
                v[field] = json!(
                    t[table]
                        .iter()
                        .filter(|r| r["selection_id"] == v["id"])
                        .map(|r| json!([r[col], r[rev]]))
                        .collect::<Vec<_>>()
                );
            }
            if v["status"] == "CURRENT" && v["fingerprint"] != fingerprint {
                v["status"] = json!("STALE_REVIEW_REQUIRED");
            }
            selections.push(decode::<Selection>(v)?);
        }
        for a in &mut architectures {
            if selections
                .iter()
                .any(|s| s.architecture_id == a.id && s.status == "CURRENT")
            {
                a.status = SystemStatus::SelectedByEngineer;
            }
        }
        Ok(ComparisonWorkspace {
            architectures,
            risks,
            comparisons,
            selections,
            severity_bands: bands,
            fingerprint,
        })
    }
    pub async fn save_system(
        &self,
        p: Uuid,
        input: &ArchitectureInput,
        origin: SystemOrigin,
        edit: Option<(&str, i64, SystemStatus)>,
        fingerprint: &str,
    ) -> Result<String, ApiError> {
        let mut tx = self.pool.begin().await?;
        guard(&mut tx, p, fingerprint).await?;
        let id = if let Some((id, revision, status)) = edit {
            let n=sqlx::query("UPDATE system_architectures SET name=?,description=?,architecture_type=?,status=?,revision=revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND id=? AND revision=?").bind(&input.name).bind(&input.description).bind(token(input.architecture_type)).bind(token(status)).bind(p.to_string()).bind(id).bind(revision).execute(&mut *tx).await?.rows_affected();
            if n != 1 {
                return Err(ApiError::bad_request("Architecture revision changed"));
            }
            for table in [
                "capability_requirements",
                "capability_evidence",
                "system_capabilities",
                "system_reference_links",
                "system_notes",
            ] {
                sqlx::query(&format!(
                    "DELETE FROM {table} WHERE project_id=? AND architecture_id=?"
                ))
                .bind(p.to_string())
                .bind(id)
                .execute(&mut *tx)
                .await?;
            }
            id.to_owned()
        } else {
            let id = next(&mut tx, p, "SYSARCH").await?;
            sqlx::query("INSERT INTO system_architectures(project_id,id,name,description,architecture_type,origin) VALUES (?,?,?,?,?,?)").bind(p.to_string()).bind(&id).bind(&input.name).bind(&input.description).bind(token(input.architecture_type)).bind(token(origin)).execute(&mut *tx).await?;
            id
        };
        for r in &input.reference_ids {
            sqlx::query("INSERT OR IGNORE INTO system_reference_links VALUES (?,?,?)")
                .bind(p.to_string())
                .bind(&id)
                .bind(r)
                .execute(&mut *tx)
                .await?;
        }
        for c in &input.capabilities {
            let cid = next(&mut tx, p, "CAP").await?;
            sqlx::query("INSERT INTO system_capabilities VALUES (?,?,?,?,?,?,?,?)")
                .bind(p.to_string())
                .bind(&id)
                .bind(&cid)
                .bind(token(c.kind))
                .bind(&c.name)
                .bind(&c.description)
                .bind(encode(&c.assumptions))
                .bind(encode(&c.limitations))
                .execute(&mut *tx)
                .await?;
            for (table, values) in [
                ("capability_requirements", &c.requirement_ids),
                ("capability_evidence", &c.evidence_ids),
            ] {
                for value in values {
                    sqlx::query(&format!("INSERT OR IGNORE INTO {table} VALUES (?,?,?,?)"))
                        .bind(p.to_string())
                        .bind(&id)
                        .bind(&cid)
                        .bind(value)
                        .execute(&mut *tx)
                        .await?;
                }
            }
        }
        for (kind, values) in [
            ("ASSUMPTION", &input.assumptions),
            ("LIMITATION", &input.limitations),
        ] {
            for value in values {
                let note = next(&mut tx, p, "ASSUM").await?;
                sqlx::query("INSERT INTO system_notes(project_id,architecture_id,id,kind,text) VALUES (?,?,?,?,?)").bind(p.to_string()).bind(&id).bind(note).bind(kind).bind(value).execute(&mut *tx).await?;
            }
        }
        if edit.is_none() && input.reference_ids.len() > 1 {
            let risk = next(&mut tx, p, "RISK").await?;
            sqlx::query("INSERT INTO architecture_risks(project_id,architecture_id,id,category,description,mitigation,origin) VALUES (?,?,?,'INTEGRATION','Composite interfaces, power domains and RF coexistence have not been verified','Investigate interface compatibility and power/RF interactions','RULE_DETECTED')").bind(p.to_string()).bind(&id).bind(risk).execute(&mut *tx).await?;
        }
        tx.commit().await?;
        Ok(id)
    }
}
