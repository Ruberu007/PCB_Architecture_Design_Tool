use crate::{error::ApiError, store::ProjectStore};
use pcb_domain::{requirements::EngineeringRequirement, research::*};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use sqlx::{Row, Sqlite, Transaction, sqlite::SqliteRow};
use uuid::Uuid;
fn encoded<T: Serialize>(v: &T) -> String {
    serde_json::to_string(v).expect("validated research DTO")
}
pub(super) fn token<T: Serialize>(v: T) -> String {
    serde_json::to_value(v)
        .expect("enum")
        .as_str()
        .expect("enum string")
        .into()
}
fn decode<T: DeserializeOwned>(v: Value) -> Result<T, ApiError> {
    serde_json::from_value(v).map_err(|_| {
        ApiError(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "RESEARCH_STORAGE_ERROR",
            "Stored research data could not be decoded".into(),
        )
    })
}
fn text(r: &SqliteRow, k: &str) -> Result<String, sqlx::Error> {
    r.try_get(k)
}
fn number(r: &SqliteRow, k: &str) -> Result<i64, sqlx::Error> {
    r.try_get(k)
}
fn parsed(r: &SqliteRow, k: &str) -> Result<Value, ApiError> {
    let s: String = r.try_get(k)?;
    serde_json::from_str(&s).map_err(|_| ApiError::bad_request("Invalid stored research field"))
}
pub(crate) async fn next(
    tx: &mut sqlx::SqliteConnection,
    project: Uuid,
    kind: &str,
) -> Result<String, ApiError> {
    sqlx::query(
        "INSERT INTO research_counters(project_id,kind) VALUES (?,?) ON CONFLICT DO NOTHING",
    )
    .bind(project.to_string())
    .bind(kind)
    .execute(&mut *tx)
    .await?;
    let n:i64=sqlx::query_scalar("UPDATE research_counters SET next_sequence=next_sequence+1 WHERE project_id=? AND kind=? RETURNING next_sequence-1").bind(project.to_string()).bind(kind).fetch_one(&mut *tx).await?;
    Ok(format!("{kind}-{n:03}"))
}
pub fn missing() -> ApiError {
    ApiError(
        axum::http::StatusCode::NOT_FOUND,
        "RESEARCH_NOT_FOUND",
        "Research record not found in this project".into(),
    )
}
impl ProjectStore {
    pub async fn begin_research(
        &self,
        p: Uuid,
        requirements: &[EngineeringRequirement],
        search: &str,
        provider: Option<&str>,
        model: Option<&str>,
    ) -> Result<String, ApiError> {
        let mut tx = self.pool.begin().await?;
        let id = next(&mut tx, p, "RS").await?;
        // A write transaction prevents a baseline edit racing this selection snapshot.
        for r in requirements {
            let current:Option<i64>=sqlx::query_scalar("SELECT content_revision FROM engineering_requirements WHERE project_id=? AND id=? AND review_status='APPROVED' AND deleted_at IS NULL").bind(p.to_string()).bind(&r.id).fetch_optional(&mut *tx).await?;
            if current != Some(r.content_revision) {
                return Err(ApiError::bad_request(
                    "Approved baseline changed; reload before researching",
                ));
            }
        }
        let active:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM research_sessions WHERE project_id=? AND status IN ('QUEUED','PLANNING','SEARCHING','PROCESSING'))").bind(p.to_string()).fetch_one(&mut *tx).await?;
        if active {
            return Err(ApiError(
                axum::http::StatusCode::CONFLICT,
                "RESEARCH_IN_PROGRESS",
                "This project already has active research".into(),
            ));
        }
        sqlx::query("INSERT INTO research_sessions(project_id,id,status,search_provider,provider,model) VALUES (?,?,'QUEUED',?,?,?)").bind(p.to_string()).bind(&id).bind(search).bind(provider).bind(model).execute(&mut *tx).await?;
        for r in requirements {
            sqlx::query("INSERT INTO research_session_requirements VALUES (?,?,?,?,?)")
                .bind(p.to_string())
                .bind(&id)
                .bind(&r.id)
                .bind(r.content_revision)
                .bind(encoded(&r.content))
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(id)
    }
    pub async fn research_status(
        &self,
        p: Uuid,
        s: &str,
        status: ResearchStatus,
        error: Option<&str>,
    ) -> Result<(), ApiError> {
        let terminal = matches!(
            status,
            ResearchStatus::ReviewRequired
                | ResearchStatus::Completed
                | ResearchStatus::Partial
                | ResearchStatus::Failed
                | ResearchStatus::Cancelled
        );
        sqlx::query("UPDATE research_sessions SET status=?,error_summary=?,completed_at=CASE WHEN ? THEN strftime('%Y-%m-%dT%H:%M:%fZ','now') ELSE completed_at END WHERE project_id=? AND id=?").bind(token(status)).bind(error).bind(terminal).bind(p.to_string()).bind(s).execute(&self.pool).await?;
        Ok(())
    }
    pub async fn research_counts(
        &self,
        p: Uuid,
        s: &str,
        searches: usize,
        discovered: usize,
        accepted: usize,
        calls: usize,
    ) -> Result<(), ApiError> {
        sqlx::query("UPDATE research_sessions SET query_count=?,sources_discovered=?,sources_accepted=?,extraction_calls=? WHERE project_id=? AND id=?").bind(searches as i64).bind(discovered as i64).bind(accepted as i64).bind(calls as i64).bind(p.to_string()).bind(s).execute(&self.pool).await?;
        Ok(())
    }
    pub async fn save_query(
        &self,
        p: Uuid,
        session: &str,
        requirement: &EngineeringRequirement,
        query: &str,
        domains: &[String],
    ) -> Result<ResearchQuery, ApiError> {
        let mut tx = self.pool.begin().await?;
        let id = next(&mut tx, p, "QUERY").await?;
        let types = vec![
            SourceType::ReferenceDesign,
            SourceType::HardwareDesignGuide,
            SourceType::Datasheet,
        ];
        sqlx::query("INSERT INTO research_queries(project_id,session_id,id,topic,query,preferred_domains,source_types,status) VALUES (?,?,?,?,?,?,?,'QUEUED')").bind(p.to_string()).bind(session).bind(&id).bind(&requirement.content.title).bind(query).bind(encoded(&domains)).bind(encoded(&types)).execute(&mut *tx).await?;
        sqlx::query("INSERT INTO research_query_requirements VALUES (?,?,?)")
            .bind(p.to_string())
            .bind(&id)
            .bind(&requirement.id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        Ok(ResearchQuery {
            id,
            session_id: session.into(),
            requirement_ids: vec![requirement.id.clone()],
            topic: requirement.content.title.clone(),
            query: query.into(),
            preferred_domains: domains.to_vec(),
            source_types: types,
            status: QueryStatus::Queued,
            result_count: 0,
            error_summary: None,
        })
    }
    pub async fn finish_query(
        &self,
        p: Uuid,
        id: &str,
        count: usize,
        error: Option<&str>,
    ) -> Result<(), ApiError> {
        sqlx::query("UPDATE research_queries SET status=?,result_count=?,error_summary=? WHERE project_id=? AND id=?").bind(if error.is_some(){"FAILED"}else{"COMPLETED"}).bind(count as i64).bind(error).bind(p.to_string()).bind(id).execute(&self.pool).await?;
        Ok(())
    }
    pub async fn register_source(
        &self,
        p: Uuid,
        session: &str,
        discovery: &super::search::SearchResult,
        registry: &super::policy::TrustedSourceRegistry,
        requirements: &[EngineeringRequirement],
    ) -> Result<(String, bool), ApiError> {
        let url = discovery.url.as_str();
        let title = discovery.title.as_str();
        let canonical = super::policy::canonicalize(url).map_err(ApiError::bad_request)?;
        let (tier, publisher, manufacturer) = registry.classify(canonical.host_str().unwrap());
        let domain = canonical.host_str().unwrap().to_owned();
        let mut tx = self.pool.begin().await?;
        let found: Option<String> = sqlx::query_scalar(
            "SELECT id FROM engineering_sources WHERE project_id=? AND canonical_url=?",
        )
        .bind(p.to_string())
        .bind(canonical.as_str())
        .fetch_optional(&mut *tx)
        .await?;
        let new = found.is_none();
        let id = match found {
            Some(id) => id,
            None => {
                let id = next(&mut tx, p, "SRC").await?;
                sqlx::query("INSERT INTO engineering_sources(project_id,id,title,publisher,manufacturer,url,canonical_url,domain,source_type,trust_tier,status) VALUES (?,?,?,?,?,?,?,?,?,?,'DISCOVERED')").bind(p.to_string()).bind(&id).bind(title.chars().take(200).collect::<String>()).bind(publisher.as_deref()).bind(manufacturer.as_deref()).bind(url).bind(canonical.as_str()).bind(domain).bind(token(super::policy::classify_document(title,url,tier))).bind(token(tier)).execute(&mut *tx).await?;
                id
            }
        };
        sqlx::query("INSERT OR IGNORE INTO research_session_sources VALUES (?,?,?,?)")
            .bind(p.to_string())
            .bind(session)
            .bind(&id)
            .bind(url)
            .execute(&mut *tx)
            .await?;
        for r in requirements {
            sqlx::query("INSERT OR IGNORE INTO source_requirement_links VALUES (?,?,?)")
                .bind(p.to_string())
                .bind(&id)
                .bind(&r.id)
                .execute(&mut *tx)
                .await?;
        }
        let retry:bool=sqlx::query_scalar("SELECT status IN ('DISCOVERED','UNAVAILABLE','ERROR','STALE') FROM engineering_sources WHERE project_id=? AND id=?").bind(p.to_string()).bind(&id).fetch_one(&mut *tx).await?;
        tx.commit().await?;
        Ok((id, new || retry))
    }
    pub async fn source_failure(&self, p: Uuid, id: &str, error: &str) -> Result<(), ApiError> {
        sqlx::query("UPDATE engineering_sources SET status='UNAVAILABLE',error_summary=?,revision=revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND id=? AND status!='REJECTED'").bind(error).bind(p.to_string()).bind(id).execute(&self.pool).await?;
        Ok(())
    }
    pub async fn save_document(
        &self,
        p: Uuid,
        id: &str,
        document: &super::documents::FetchedDocument,
        parsed: &super::documents::ParsedDocument,
        hash: &str,
        registry: &super::policy::TrustedSourceRegistry,
    ) -> Result<String, ApiError> {
        let canonical =
            super::policy::canonicalize(&document.canonical_url).map_err(ApiError::bad_request)?;
        let domain = canonical.host_str().unwrap();
        let (tier, publisher, manufacturer) = registry.classify(domain);
        let mut tx = self.pool.begin().await?;
        // A redirected destination may already exist as an unavailable discovery.
        // Merge its discovery links before updating that canonical record.
        let redirect_target:Option<String>=sqlx::query_scalar("SELECT id FROM engineering_sources WHERE project_id=? AND id!=? AND canonical_url=? AND content_hash IS NULL").bind(p.to_string()).bind(id).bind(canonical.as_str()).fetch_optional(&mut *tx).await?;
        if let Some(target) = &redirect_target {
            sqlx::query("INSERT OR IGNORE INTO research_session_sources SELECT project_id,session_id,?,discovery_url FROM research_session_sources WHERE project_id=? AND source_id=?").bind(target).bind(p.to_string()).bind(id).execute(&mut *tx).await?;
            sqlx::query("INSERT OR IGNORE INTO source_requirement_links SELECT project_id,?,requirement_id FROM source_requirement_links WHERE project_id=? AND source_id=?").bind(target).bind(p.to_string()).bind(id).execute(&mut *tx).await?;
            sqlx::query("UPDATE engineering_sources SET status='STALE',error_summary=?,revision=revision+1 WHERE project_id=? AND id=? AND status!='REJECTED'").bind(format!("Redirected document merged into {target}")).bind(p.to_string()).bind(id).execute(&mut *tx).await?;
        }
        let id = redirect_target.as_deref().unwrap_or(id);
        let existing:Option<String>=sqlx::query_scalar("SELECT id FROM engineering_sources WHERE project_id=? AND id!=? AND ( (content_hash=? AND domain=?) OR canonical_url=?) AND content_hash IS NOT NULL ORDER BY created_at LIMIT 1").bind(p.to_string()).bind(id).bind(hash).bind(domain).bind(canonical.as_str()).fetch_optional(&mut *tx).await?;
        if let Some(existing) = existing {
            // Link this discovery to the existing document; keep the discovered alias auditable.
            sqlx::query("INSERT OR IGNORE INTO research_session_sources SELECT project_id,session_id,?,discovery_url FROM research_session_sources WHERE project_id=? AND source_id=?").bind(&existing).bind(p.to_string()).bind(id).execute(&mut *tx).await?;
            sqlx::query("INSERT OR IGNORE INTO source_requirement_links SELECT project_id,?,requirement_id FROM source_requirement_links WHERE project_id=? AND source_id=?").bind(&existing).bind(p.to_string()).bind(id).execute(&mut *tx).await?;
            sqlx::query("UPDATE engineering_sources SET status='STALE',error_summary='Duplicate content or redirected URL; use the linked existing source' WHERE project_id=? AND id=?").bind(p.to_string()).bind(id).execute(&mut *tx).await?;
            tx.commit().await?;
            return Ok(existing);
        }
        let title = parsed.title.clone().unwrap_or_else(|| domain.to_owned());
        let kind = super::policy::classify_document(&title, canonical.as_str(), tier);
        sqlx::query("UPDATE engineering_sources SET title=?,publisher=?,manufacturer=?,canonical_url=?,domain=?,source_type=?,trust_tier=?,document_number=?,document_revision=?,publication_date=?,retrieved_at=strftime('%Y-%m-%dT%H:%M:%fZ','now'),content_hash=?,status='REVIEW_REQUIRED',revision=revision+1,error_summary=NULL,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND id=? AND status!='REJECTED'").bind(title).bind(publisher).bind(manufacturer).bind(canonical.as_str()).bind(domain).bind(token(kind)).bind(token(tier)).bind(&parsed.document_number).bind(&parsed.document_revision).bind(&parsed.publication_date).bind(hash).bind(p.to_string()).bind(id).execute(&mut *tx).await?;
        sqlx::query("DELETE FROM source_chunks WHERE project_id=? AND source_id=?")
            .bind(p.to_string())
            .bind(id)
            .execute(&mut *tx)
            .await?;
        for c in &parsed.chunks {
            sqlx::query("INSERT INTO source_chunks VALUES (?,?,?,?,?)")
                .bind(p.to_string())
                .bind(id)
                .bind(c.index as i64)
                .bind(&c.text)
                .bind(encoded(&c.locator))
                .execute(&mut *tx)
                .await?;
        }
        tx.commit().await?;
        Ok(id.into())
    }
    pub async fn chunks(&self, p: Uuid, id: &str) -> Result<Vec<DocumentChunk>, ApiError> {
        let rows=sqlx::query("SELECT chunk_index,text,locator FROM source_chunks WHERE project_id=? AND source_id=? ORDER BY chunk_index").bind(p.to_string()).bind(id).fetch_all(&self.pool).await?;
        rows.iter().map(|r|decode(json!({"index":number(r,"chunk_index")?,"text":text(r,"text")?,"locator":parsed(r,"locator")?}))).collect()
    }
    pub async fn extraction_exists(
        &self,
        p: Uuid,
        s: &str,
        fingerprint: &str,
    ) -> Result<bool, ApiError> {
        Ok(sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM source_extraction_runs WHERE project_id=? AND source_id=? AND requirement_fingerprint=? AND status='COMPLETED')").bind(p.to_string()).bind(s).bind(fingerprint).fetch_one(&self.pool).await?)
    }
    pub async fn save_extraction_failure(
        &self,
        p: Uuid,
        source: &str,
        audit: super::ExtractionContext<'_>,
        message: &str,
    ) -> Result<(), ApiError> {
        sqlx::query("INSERT OR REPLACE INTO source_extraction_runs VALUES (?,?,?,?,?,'evidence-v1','FAILED','[]','[]',?)").bind(p.to_string()).bind(source).bind(audit.fingerprint).bind(audit.provider).bind(audit.model).bind(message).execute(&self.pool).await?;
        Ok(())
    }
    pub async fn save_extraction(
        &self,
        p: Uuid,
        source: &EngineeringSource,
        requirements: &[EngineeringRequirement],
        audit: super::ExtractionContext<'_>,
        result: &EvidenceExtraction,
    ) -> Result<(), ApiError> {
        let super::ExtractionContext {
            fingerprint,
            provider,
            model,
        } = audit;
        let mut tx = self.pool.begin().await?;
        let rejected: bool = sqlx::query_scalar(
            "SELECT status='REJECTED' FROM engineering_sources WHERE project_id=? AND id=?",
        )
        .bind(p.to_string())
        .bind(&source.id)
        .fetch_one(&mut *tx)
        .await?;
        if rejected {
            return Ok(());
        }
        let mut evidence_ids = Vec::new();
        for e in &result.evidence_candidates {
            let id = next(&mut tx, p, "EVID").await?;
            sqlx::query("INSERT INTO engineering_evidence(project_id,id,source_id,claim,claim_type,support_level,extracted_value,unit,evidence_text,locator,extraction_method,confidence,source_hash,source_chunk_index) VALUES (?,?,?,?,?,?,?,?,?,?,'AI_EXTRACTED',?,?,?)").bind(p.to_string()).bind(&id).bind(&source.id).bind(&e.claim).bind(token(e.claim_type)).bind(token(e.support_level)).bind(e.extracted_value.as_ref().map(encoded)).bind(&e.unit).bind(&e.evidence_text).bind(encoded(&e.locator)).bind(token(e.confidence)).bind(source.content_hash.as_deref().unwrap_or("")).bind(e.chunk_index as i64).execute(&mut *tx).await?;
            for rid in &e.requirement_ids {
                let r = requirements
                    .iter()
                    .find(|r| r.id == *rid)
                    .ok_or_else(|| ApiError::bad_request("Invalid evidence requirement"))?;
                sqlx::query("INSERT OR IGNORE INTO requirement_evidence_links VALUES (?,?,?,?)")
                    .bind(p.to_string())
                    .bind(&id)
                    .bind(rid)
                    .bind(r.content_revision)
                    .execute(&mut *tx)
                    .await?;
            }
            evidence_ids.push(id);
        }
        // Only a recognized manufacturer architecture document can yield a reference-architecture candidate.
        if source.trust_tier == TrustTier::Tier1Manufacturer
            && matches!(
                source.source_type,
                SourceType::ReferenceDesign
                    | SourceType::EvaluationBoard
                    | SourceType::Schematic
                    | SourceType::HardwareDesignGuide
                    | SourceType::ApplicationNote
            )
        {
            for a in &result.architectures {
                if !a
                    .evidence_indices
                    .iter()
                    .any(|i| result.evidence_candidates[*i].claim_type == ClaimType::Architecture)
                {
                    continue;
                }
                let id = next(&mut tx, p, "ARCH").await?;
                sqlx::query("INSERT INTO reference_architectures(project_id,id,name,manufacturer,description,functional_blocks,architecture_type,status,confidence) VALUES (?,?,?,?,?,?,?,'AI_IDENTIFIED',?)").bind(p.to_string()).bind(&id).bind(&a.name).bind(&source.manufacturer).bind(&a.description).bind(encoded(&a.functional_blocks)).bind(token(a.architecture_type)).bind(token(a.confidence)).execute(&mut *tx).await?;
                sqlx::query("INSERT INTO reference_architecture_sources VALUES (?,?,?)")
                    .bind(p.to_string())
                    .bind(&id)
                    .bind(&source.id)
                    .execute(&mut *tx)
                    .await?;
                for i in &a.evidence_indices {
                    sqlx::query(
                        "INSERT OR IGNORE INTO reference_architecture_evidence VALUES (?,?,?)",
                    )
                    .bind(p.to_string())
                    .bind(&id)
                    .bind(&evidence_ids[*i])
                    .execute(&mut *tx)
                    .await?;
                    for rid in &result.evidence_candidates[*i].requirement_ids {
                        sqlx::query("INSERT OR IGNORE INTO reference_architecture_requirements VALUES (?,?,?)").bind(p.to_string()).bind(&id).bind(rid).execute(&mut *tx).await?;
                    }
                }
            }
        }
        sqlx::query(
            "INSERT OR REPLACE INTO source_extraction_runs VALUES (?,?,?,?,?,'evidence-v1','COMPLETED',?,?,?)",
        )
        .bind(p.to_string())
        .bind(&source.id)
        .bind(fingerprint)
        .bind(provider)
        .bind(model)
        .bind(encoded(&result.unsupported))
        .bind(encoded(&result.conflicts))
        .bind(&result.notes)
        .execute(&mut *tx)
        .await?;
        tx.commit().await?;
        Ok(())
    }
}
impl ProjectStore {
    async fn research_rows(
        tx: &mut Transaction<'_, Sqlite>,
        p: Uuid,
        table: &str,
    ) -> Result<Vec<Value>, ApiError> {
        // Table names are compile-time call sites, never request values.
        use sqlx::{Column, TypeInfo, ValueRef};
        let rows = sqlx::query(&format!(
            "SELECT * FROM {table} WHERE project_id=? ORDER BY rowid"
        ))
        .bind(p.to_string())
        .fetch_all(&mut **tx)
        .await?;
        rows.iter()
            .map(|r| {
                let mut object = serde_json::Map::new();
                for c in r.columns() {
                    let key = c.name();
                    let raw = r.try_get_raw(key)?;
                    let value = if raw.is_null() {
                        Value::Null
                    } else if raw.type_info().name() == "INTEGER" {
                        json!(r.try_get::<i64, _>(key)?)
                    } else {
                        json!(r.try_get::<String, _>(key)?)
                    };
                    object.insert(key.into(), value);
                }
                Ok(Value::Object(object))
            })
            .collect()
    }
    async fn related(
        tx: &mut Transaction<'_, Sqlite>,
        p: Uuid,
        table: &str,
        parent: &str,
        id: &str,
        child: &str,
    ) -> Result<Vec<String>, ApiError> {
        Ok(sqlx::query_scalar(&format!(
            "SELECT {child} FROM {table} WHERE project_id=? AND {parent}=? ORDER BY {child}"
        ))
        .bind(p.to_string())
        .bind(id)
        .fetch_all(&mut **tx)
        .await?)
    }
    pub async fn research_workspace(&self, p: Uuid) -> Result<ResearchWorkspace, ApiError> {
        if self.get(p).await?.is_none() {
            return Err(missing());
        }
        let mut tx = self.pool.begin().await?;
        let mut sources = vec![];
        for mut v in Self::research_rows(&mut tx, p, "engineering_sources").await? {
            let id = v["id"].as_str().unwrap().to_owned();
            v["requirement_ids"] = json!(
                Self::related(
                    &mut tx,
                    p,
                    "source_requirement_links",
                    "source_id",
                    &id,
                    "requirement_id"
                )
                .await?
            );
            sources.push(decode::<EngineeringSource>(v)?);
        }
        let mut evidence = vec![];
        for mut v in Self::research_rows(&mut tx, p, "engineering_evidence").await? {
            let id = v["id"].as_str().unwrap().to_owned();
            for key in ["extracted_value", "locator"] {
                if let Some(s) = v[key].as_str() {
                    v[key] = serde_json::from_str(s).map_err(|_| missing())?;
                }
            }
            let links=sqlx::query("SELECT requirement_id,content_revision FROM requirement_evidence_links WHERE project_id=? AND evidence_id=?").bind(p.to_string()).bind(&id).fetch_all(&mut *tx).await?;
            v["requirement_links"]=json!(links.iter().map(|r|Ok(json!({"requirement_id":text(r,"requirement_id")?,"content_revision":number(r,"content_revision")?}))).collect::<Result<Vec<_>,sqlx::Error>>()?);
            evidence.push(decode::<EngineeringEvidence>(v)?);
        }
        let mut architectures = vec![];
        for mut v in Self::research_rows(&mut tx, p, "reference_architectures").await? {
            let id = v["id"].as_str().unwrap().to_owned();
            v["functional_blocks"] = serde_json::from_str(v["functional_blocks"].as_str().unwrap())
                .map_err(|_| missing())?;
            for (field, table, col) in [
                ("source_ids", "reference_architecture_sources", "source_id"),
                (
                    "related_requirement_ids",
                    "reference_architecture_requirements",
                    "requirement_id",
                ),
                (
                    "evidence_ids",
                    "reference_architecture_evidence",
                    "evidence_id",
                ),
            ] {
                v[field] =
                    json!(Self::related(&mut tx, p, table, "architecture_id", &id, col).await?);
            }
            architectures.push(decode::<ReferenceArchitecture>(v)?);
        }
        let mut queries = vec![];
        for mut v in Self::research_rows(&mut tx, p, "research_queries").await? {
            let id = v["id"].as_str().unwrap().to_owned();
            for key in ["preferred_domains", "source_types"] {
                v[key] = serde_json::from_str(v[key].as_str().unwrap()).map_err(|_| missing())?;
            }
            v["requirement_ids"] = json!(
                Self::related(
                    &mut tx,
                    p,
                    "research_query_requirements",
                    "query_id",
                    &id,
                    "requirement_id"
                )
                .await?
            );
            queries.push(decode::<ResearchQuery>(v)?);
        }
        let mut sessions = vec![];
        for mut v in Self::research_rows(&mut tx, p, "research_sessions").await? {
            let id = v["id"].as_str().unwrap().to_owned();
            v["requirement_ids"] = json!(
                Self::related(
                    &mut tx,
                    p,
                    "research_session_requirements",
                    "session_id",
                    &id,
                    "requirement_id"
                )
                .await?
            );
            v["queries"] = json!(
                queries
                    .iter()
                    .filter(|q| q.session_id == id)
                    .collect::<Vec<_>>()
            );
            sessions.push(decode::<ResearchSession>(v)?);
        }
        let rows=sqlx::query("SELECT * FROM engineering_requirements WHERE project_id=? AND deleted_at IS NULL ORDER BY sequence").bind(p.to_string()).fetch_all(&mut *tx).await?;
        let requirements = rows
            .iter()
            .map(crate::requirement_store::decode_requirement)
            .collect::<Result<Vec<_>, _>>()?;
        let mut coverage = vec![];
        for r in &requirements {
            let mut c = RequirementCoverage {
                requirement_id: r.id.clone(),
                status: CoverageStatus::NoEvidence,
                tier_1_evidence: 0,
                lower_tier_evidence: 0,
                approved_evidence: 0,
                conflicting_evidence: 0,
            };
            for e in &evidence {
                let Some(s) = sources.iter().find(|s| s.id == e.source_id) else {
                    continue;
                };
                if !current_evidence(e, s, r) {
                    continue;
                }
                if e.support_level == SupportLevel::Contradicts {
                    c.conflicting_evidence += 1;
                    continue;
                }
                if !matches!(
                    e.support_level,
                    SupportLevel::Supports | SupportLevel::PartiallySupports
                ) {
                    continue;
                }
                if authoritative(s.trust_tier, e.claim_type)
                    && s.trust_tier == TrustTier::Tier1Manufacturer
                    && e.support_level == SupportLevel::Supports
                {
                    c.tier_1_evidence += 1;
                } else {
                    c.lower_tier_evidence += 1;
                }
                if e.review_status == EvidenceReview::Approved
                    && s.status == SourceStatus::Approved
                    && authoritative(s.trust_tier, e.claim_type)
                {
                    c.approved_evidence += 1;
                }
            }
            c.status = if c.approved_evidence > 0 && c.conflicting_evidence == 0 {
                CoverageStatus::ReviewedEvidence
            } else if c.tier_1_evidence > 0 {
                CoverageStatus::EvidenceFound
            } else if c.lower_tier_evidence + c.conflicting_evidence > 0 {
                CoverageStatus::PartialEvidence
            } else {
                CoverageStatus::NoEvidence
            };
            coverage.push(c);
        }
        // A changed baseline or rejected source/evidence invalidates comparison readiness.
        for a in &mut architectures {
            if a.status == ArchitectureStatus::EngineerApproved
                && !architecture_ready(a, &sources, &evidence, &requirements)
            {
                a.status = ArchitectureStatus::ReviewRequired;
            }
        }
        let mut extraction_reports = vec![];
        for mut v in Self::research_rows(&mut tx, p, "source_extraction_runs").await? {
            for key in ["unsupported", "conflicts"] {
                v[key] = serde_json::from_str(v[key].as_str().unwrap()).map_err(|_| missing())?;
            }
            extraction_reports.push(decode::<ResearchExtractionReport>(v)?);
        }
        tx.commit().await?;
        Ok(ResearchWorkspace {
            extraction_reports,
            sessions,
            sources,
            evidence,
            architectures,
            coverage,
        })
    }
    pub async fn research_review(
        &self,
        p: Uuid,
        kind: &str,
        id: &str,
        revision: i64,
        status: &str,
        claim: Option<&str>,
    ) -> Result<(), ApiError> {
        let w = self.research_workspace(p).await?;
        let table = match kind {
            "source" => {
                let s = w.sources.iter().find(|s| s.id == id).ok_or_else(missing)?;
                if !["APPROVED", "REJECTED", "STALE"].contains(&status) {
                    return Err(ApiError::bad_request("Invalid source review"));
                }
                if status == "APPROVED" && s.content_hash.is_none() {
                    return Err(ApiError::bad_request(
                        "Fetch and parse the source before approving",
                    ));
                }
                "engineering_sources"
            }
            "evidence" => {
                let e = w.evidence.iter().find(|e| e.id == id).ok_or_else(missing)?;
                if ![
                    "APPROVED",
                    "REJECTED",
                    "PENDING_REVIEW",
                    "NEEDS_CLARIFICATION",
                ]
                .contains(&status)
                {
                    return Err(ApiError::bad_request("Invalid evidence review"));
                }
                if let Some(c) = claim
                    && (c.trim().is_empty()
                        || c.chars().count() > 1000
                        || status != "PENDING_REVIEW")
                {
                    return Err(ApiError::bad_request(
                        "Editing a claim requires pending review and at most 1000 characters",
                    ));
                }
                if status == "APPROVED" {
                    let s = w
                        .sources
                        .iter()
                        .find(|s| s.id == e.source_id)
                        .ok_or_else(missing)?;
                    let reqs = self.requirement_workspace(p).await?.requirements;
                    if s.status != SourceStatus::Approved
                        || !authoritative(s.trust_tier, e.claim_type)
                        || !e.requirement_links.iter().all(|l| {
                            reqs.iter()
                                .any(|r| r.id == l.requirement_id && current_evidence(e, s, r))
                        })
                    {
                        return Err(ApiError::bad_request(
                            "Approval requires a current approved source, approved baseline, and authoritative claim provenance",
                        ));
                    }
                }
                "engineering_evidence"
            }
            "architecture" => {
                let a = w
                    .architectures
                    .iter()
                    .find(|a| a.id == id)
                    .ok_or_else(missing)?;
                if !["ENGINEER_APPROVED", "ENGINEER_REJECTED"].contains(&status) {
                    return Err(ApiError::bad_request("Invalid architecture review"));
                }
                if status == "ENGINEER_APPROVED"
                    && !architecture_ready(
                        a,
                        &w.sources,
                        &w.evidence,
                        &self.requirement_workspace(p).await?.requirements,
                    )
                {
                    return Err(ApiError::bad_request(
                        "Approve current supporting sources and evidence before comparison approval",
                    ));
                }
                "reference_architectures"
            }
            _ => return Err(missing()),
        };
        let status_col = if kind == "evidence" {
            "review_status"
        } else {
            "status"
        };
        let mut tx = self.pool.begin().await?;
        // Recheck baseline/source/evidence under this same serialized database connection before mutation.
        if status == "APPROVED" || status == "ENGINEER_APPROVED" {
            let active:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM research_sessions WHERE project_id=? AND status IN ('QUEUED','PLANNING','SEARCHING','PROCESSING'))").bind(p.to_string()).fetch_one(&mut *tx).await?;
            if active {
                return Err(ApiError::bad_request(
                    "Wait for research to finish before approving",
                ));
            }
        }
        if kind == "evidence" && status == "APPROVED" {
            let valid:bool=sqlx::query_scalar("SELECT NOT EXISTS(SELECT 1 FROM requirement_evidence_links l LEFT JOIN engineering_requirements r ON r.project_id=l.project_id AND r.id=l.requirement_id WHERE l.project_id=? AND l.evidence_id=? AND (r.review_status!='APPROVED' OR r.deleted_at IS NOT NULL OR r.content_revision!=l.content_revision)) AND EXISTS(SELECT 1 FROM engineering_evidence e JOIN engineering_sources s ON s.project_id=e.project_id AND s.id=e.source_id WHERE e.project_id=? AND e.id=? AND s.status='APPROVED' AND s.content_hash=e.source_hash)").bind(p.to_string()).bind(id).bind(p.to_string()).bind(id).fetch_one(&mut *tx).await?;
            if !valid {
                return Err(ApiError::bad_request(
                    "Baseline or source changed; reload evidence",
                ));
            }
        }
        if kind == "architecture" && status == "ENGINEER_APPROVED" {
            let invalid:bool=sqlx::query_scalar("SELECT EXISTS(SELECT 1 FROM reference_architecture_evidence a JOIN engineering_evidence e ON e.project_id=a.project_id AND e.id=a.evidence_id JOIN engineering_sources s ON s.project_id=e.project_id AND s.id=e.source_id JOIN requirement_evidence_links l ON l.project_id=e.project_id AND l.evidence_id=e.id JOIN engineering_requirements r ON r.project_id=l.project_id AND r.id=l.requirement_id WHERE a.project_id=? AND a.architecture_id=? AND (e.review_status!='APPROVED' OR s.status!='APPROVED' OR e.source_hash!=s.content_hash OR r.review_status!='APPROVED' OR r.deleted_at IS NOT NULL OR r.content_revision!=l.content_revision))").bind(p.to_string()).bind(id).fetch_one(&mut *tx).await?;
            if invalid {
                return Err(ApiError::bad_request(
                    "Architecture provenance changed; reload research",
                ));
            }
        }
        let sql = if kind == "evidence" {
            format!(
                "UPDATE {table} SET {status_col}=?,claim=COALESCE(?,claim),revision=revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND id=? AND revision=?"
            )
        } else {
            format!(
                "UPDATE {table} SET {status_col}=?,revision=revision+1,updated_at=strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE project_id=? AND id=? AND revision=?"
            )
        };
        let mut q = sqlx::query(&sql).bind(status);
        if kind == "evidence" {
            q = q.bind(claim);
        }
        let changed = q
            .bind(p.to_string())
            .bind(id)
            .bind(revision)
            .execute(&mut *tx)
            .await?
            .rows_affected();
        if changed != 1 {
            return Err(ApiError(
                axum::http::StatusCode::CONFLICT,
                "RESEARCH_CHANGED",
                "Reload the research record before reviewing".into(),
            ));
        }
        tx.commit().await?;
        Ok(())
    }
}
fn current_evidence(
    e: &EngineeringEvidence,
    s: &EngineeringSource,
    r: &EngineeringRequirement,
) -> bool {
    r.review_status == pcb_domain::requirements::ReviewStatus::Approved
        && e.review_status != EvidenceReview::Rejected
        && !matches!(
            s.status,
            SourceStatus::Rejected
                | SourceStatus::Unavailable
                | SourceStatus::Stale
                | SourceStatus::Error
        )
        && s.content_hash.as_deref() == Some(&e.source_hash)
        && e.requirement_links
            .iter()
            .any(|l| l.requirement_id == r.id && l.content_revision == r.content_revision)
}
fn architecture_ready(
    a: &ReferenceArchitecture,
    sources: &[EngineeringSource],
    evidence: &[EngineeringEvidence],
    requirements: &[EngineeringRequirement],
) -> bool {
    !a.evidence_ids.is_empty()
        && a.source_ids.iter().all(|id| {
            sources.iter().any(|s| {
                s.id == *id
                    && s.status == SourceStatus::Approved
                    && s.trust_tier == TrustTier::Tier1Manufacturer
            })
        })
        && a.evidence_ids.iter().all(|id| {
            evidence.iter().any(|e| {
                e.id == *id
                    && e.review_status == EvidenceReview::Approved
                    && sources.iter().any(|s| {
                        s.id == e.source_id
                            && e.requirement_links.iter().all(|l| {
                                requirements
                                    .iter()
                                    .any(|r| r.id == l.requirement_id && current_evidence(e, s, r))
                            })
                    })
            })
        })
}
