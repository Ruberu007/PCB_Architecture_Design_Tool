use super::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportQuery {
    pub format: Option<String>,
    pub report: Option<String>,
    pub baseline_version: Option<i64>,
}
/// RFC-style cell quoting plus spreadsheet-formula neutralization.
pub fn cell(value: &str) -> String {
    let neutral = if value.trim_start().starts_with(['=', '+', '-', '@'])
        || value.starts_with(['\t', '\r'])
    {
        format!("'{value}")
    } else {
        value.into()
    };
    format!("\"{}\"", neutral.replace('"', "\"\""))
}
pub fn csv(rows: &[Value], metadata: &Value) -> String {
    let mut keys = std::collections::BTreeSet::new();
    for row in rows {
        if let Some(map) = row.as_object() {
            keys.extend(map.keys().cloned());
        }
    }
    let meta_keys = [
        "project_id",
        "project_name",
        "baseline_version",
        "export_timestamp",
        "source_baselines",
        "traceability_status",
        "fingerprint",
        "export_scope",
        "baseline_approval_status",
    ];
    let mut out = meta_keys
        .iter()
        .map(|s| cell(s))
        .chain(keys.iter().map(|s| cell(s)))
        .collect::<Vec<_>>()
        .join(",");
    out.push_str("\r\n");
    let value = |v: &Value| {
        if let Some(s) = v.as_str() {
            s.into()
        } else if v.is_null() {
            String::new()
        } else {
            v.to_string()
        }
    };
    if rows.is_empty() {
        out.push_str(
            &meta_keys
                .iter()
                .map(|k| cell(&value(&metadata[*k])))
                .chain(keys.iter().map(|_| cell("")))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push_str("\r\n");
    }
    for row in rows {
        out.push_str(
            &meta_keys
                .iter()
                .map(|k| cell(&value(&metadata[*k])))
                .chain(keys.iter().map(|k| cell(&value(&row[k]))))
                .collect::<Vec<_>>()
                .join(","),
        );
        out.push_str("\r\n");
    }
    out
}
pub async fn generate(s: &AppState, p: Uuid, q: ExportQuery) -> Result<Value, ApiError> {
    let w = service::workspace(s, p).await?;
    let format = q.format.unwrap_or_else(|| "json".into());
    let report = q.report.unwrap_or_else(|| "matrix".into());
    if !["json", "csv"].contains(&format.as_str()) {
        return Err(bad("Export format must be csv or json"));
    }
    let selected_baseline = if let Some(version) = q.baseline_version {
        Some(
            w.baselines
                .iter()
                .find(|b| b.version == version)
                .ok_or_else(|| bad("Traceability baseline version not found in this project"))?,
        )
    } else {
        None
    };
    let assessment = selected_baseline
        .map(|b| &b.assessment)
        .unwrap_or(&w.assessment);
    let baseline_version = selected_baseline.map(|b| b.version).or_else(|| {
        w.baselines
            .last()
            .filter(|b| b.fingerprint == w.fingerprint && b.approval_status.starts_with("APPROVED"))
            .map(|b| b.version)
    });
    let values = match report.as_str() {
        "matrix" => json!(assessment.matrix),
        "components" => json!(assessment.justifications),
        "verification" => json!(
            assessment
                .graph
                .nodes
                .iter()
                .filter(|n| matches!(
                    n.artifact_type,
                    ArtifactType::VerificationPlan
                        | ArtifactType::VerificationCheck
                        | ArtifactType::VerificationResult
                        | ArtifactType::VerificationCalculation
                        | ArtifactType::VerificationIssue
                ))
                .collect::<Vec<_>>()
        ),
        "completeness" => json!(
            assessment
                .graph
                .nodes
                .iter()
                .filter(|n| matches!(
                    n.artifact_type,
                    ArtifactType::CompletenessFinding | ArtifactType::CompletenessResolutionPlan
                ))
                .collect::<Vec<_>>()
        ),
        "impact" => json!(
            w.impacts
                .iter()
                .filter(|i| selected_baseline.is_none()
                    || i.fingerprint == assessment.graph.fingerprint)
                .collect::<Vec<_>>()
        ),
        "coverage" => json!([assessment.coverage]),
        _ => return Err(bad("Unknown traceability report")),
    };
    let timestamp = now();
    let metadata = json!({"project_id":p,"project_name":w.project_name,"baseline_version":baseline_version,"export_timestamp":timestamp,"source_baselines":assessment.graph.baseline_context,"traceability_status":assessment.graph.status,"fingerprint":assessment.graph.fingerprint,"export_scope":if selected_baseline.is_some(){"IMMUTABLE_BASELINE_SNAPSHOT"}else{"LIVE_GRAPH_PROJECTION"},"interpretation":"Traceability coverage is not engineering correctness; verification outcomes are preserved from M9","baseline_approval_status":selected_baseline.map(|b|b.approval_status.as_str()).or_else(||w.baselines.last().filter(|b|Some(b.version)==baseline_version).map(|b|b.approval_status.as_str()))});
    let content = if format == "csv" {
        csv(values.as_array().unwrap_or(&vec![]), &metadata)
    } else {
        serde_json::to_string_pretty(&json!({"metadata":metadata,"report":report,"records":values}))
            .map_err(|_| bad("Export serialization failed"))?
    };
    let mut tx = s.store.pool.begin().await?;
    service::guard(&mut tx, s, p, &w.fingerprint).await?;
    let id = next(&mut tx, p, "TEXPORT").await?;
    let record = ExportRecord {
        id: id.clone(),
        project_id: p.to_string(),
        format: format.clone(),
        report: report.clone(),
        fingerprint: assessment.graph.fingerprint.clone(),
        baseline_version,
        generated_at: timestamp,
        content_hash: format!("{:x}", Sha256::digest(content.as_bytes())),
    };
    sqlx::query("INSERT INTO traceability_exports VALUES (?,?,?)")
        .bind(p.to_string())
        .bind(&id)
        .bind(encode(&record))
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(
        json!({"record":record,"filename":format!("traceability-{report}-{p}.{format}"),"mime":if format=="csv"{"text/csv;charset=utf-8"}else{"application/json"},"content":content}),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn csv_quotes_newlines_and_neutralizes_formulas() {
        assert_eq!(cell("=1+1"), "\"'=1+1\"");
        assert_eq!(cell("a,\"b\"\nc"), "\"a,\"\"b\"\"\nc\"");
    }
}
