use super::*;
use sha2::{Digest, Sha256};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;
fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn bounds(d: &Diagram) -> (f64, f64, f64, f64) {
    let mut minx = 0.0_f64;
    let mut miny = 0.0_f64;
    let mut maxx = 800.0_f64;
    let mut maxy = 500.0_f64;
    for p in d
        .layout
        .positions
        .values()
        .chain(d.layout.annotations.iter().map(|a| &a.position))
    {
        minx = minx.min(p.x - 30.0);
        miny = miny.min(p.y - 30.0);
        maxx = maxx.max(p.x + p.width + 40.0);
        maxy = maxy.max(p.y + p.height + 50.0);
    }
    (minx, miny, maxx - minx, maxy - miny)
}
fn lines(s: &str, width: usize) -> Vec<String> {
    let mut out = vec![];
    let mut current = String::new();
    for word in s.split_whitespace() {
        if !current.is_empty() && current.chars().count() + 1 + word.chars().count() > width {
            out.push(std::mem::take(&mut current));
        }
        if word.chars().count() > width {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
            let chars: Vec<_> = word.chars().collect();
            for c in chars.chunks(width.max(1)) {
                out.push(c.iter().collect());
            }
        } else {
            if !current.is_empty() {
                current.push(' ');
            }
            current.push_str(word);
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}
pub(super) fn svg(d: &Diagram) -> String {
    let (x, y, w, h) = bounds(d);
    let mut s = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}"><defs><marker id="arrow" markerWidth="8" markerHeight="8" refX="7" refY="4" orient="auto"><path d="M0 0L8 4L0 8" fill="#52677d"/></marker></defs><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="white"/><g font-family="Arial, sans-serif" fill="#152c43"><text x="{}" y="{}" font-size="16">{} | revision {}</text><text x="{}" y="{}" font-size="11">Functional associations only. Not verified electrical nets. Unknown does not mean PASS.</text>"##,
        x + 20.0,
        y + 25.0,
        xml(&d.name),
        d.revision,
        x + 20.0,
        y + 47.0
    );
    for e in &d.edges {
        if let (Some(a), Some(b)) = (
            d.layout.positions.get(&e.source_node_id),
            d.layout.positions.get(&e.target_node_id),
        ) {
            let (ax, ay, bx, by) = (
                a.x + a.width,
                a.y + a.height / 2.0,
                b.x,
                b.y + b.height / 2.0,
            );
            s += &format!(
                r##"<path d="M{ax} {ay} C{} {ay},{} {by},{bx} {by}" fill="none" stroke="#52677d" stroke-width="1.5" marker-end="url(#arrow)"/><text x="{}" y="{}" font-size="10" text-anchor="middle">{}</text>"##,
                (ax + bx) / 2.0,
                (ax + bx) / 2.0,
                (ax + bx) / 2.0,
                (ay + by) / 2.0 - 5.0,
                xml(&e.label)
            );
        }
    }
    for n in &d.nodes {
        if let Some(p) = d.layout.positions.get(&n.id) {
            s += &format!(
                r##"<rect x="{}" y="{}" width="{}" height="{}" rx="8" fill="#edf4fa" stroke="#284963"/><text x="{}" y="{}" font-size="10">{}</text>"##,
                p.x,
                p.y,
                p.width,
                p.height,
                p.x + 10.0,
                p.y + 17.0,
                xml(&n.node_type)
            );
            for (i, line) in lines(&n.artifact.title, ((p.width - 20.0) / 7.0) as usize)
                .into_iter()
                .take(((p.height - 48.0) / 16.0).max(1.0) as usize)
                .enumerate()
            {
                s += &format!(
                    r#"<text x="{}" y="{}" font-size="12">{}</text>"#,
                    p.x + 10.0,
                    p.y + 36.0 + i as f64 * 16.0,
                    xml(&line)
                );
            }
            s += &format!(
                r#"<text x="{}" y="{}" font-size="9">{} | {}</text>"#,
                p.x + 10.0,
                p.y + p.height - 10.0,
                xml(&n.artifact.artifact_id),
                xml(&n.artifact.lifecycle_status)
            );
        }
    }
    for a in &d.layout.annotations {
        s += &format!(
            r##"<text x="{}" y="{}" font-size="12" fill="#754b13">NOTE: {}</text>"##,
            a.position.x,
            a.position.y + 15.0,
            xml(&a.text)
        );
    }
    s += "</g></svg>";
    s
}
pub(super) fn diagram(
    d: &Diagram,
    format: &str,
    scale: f32,
) -> Result<(&'static str, Vec<u8>), ApiError> {
    match format {
        "svg" => Ok(("image/svg+xml", svg(d).into_bytes())),
        "json" => Ok((
            "application/json",
            encode(&json!({"schema_version":"diagram-v1","diagram":d})).into_bytes(),
        )),
        "csv" => {
            let mut out =
                String::from("node_id,artifact_type,artifact_id,artifact_version,label\r\n");
            for n in &d.nodes {
                out += &[
                    &n.id,
                    &pcb_domain::traceability::token(&n.artifact.artifact_type),
                    &n.artifact.artifact_id,
                    &n.artifact.artifact_version,
                    &n.artifact.title,
                ]
                .iter()
                .map(|s| csv(s))
                .collect::<Vec<_>>()
                .join(",");
                out += "\r\n";
            }
            Ok(("text/csv", out.into_bytes()))
        }
        "png" => {
            if !(0.25..=4.0).contains(&scale) {
                return Err(bad("PNG scale must be 0.25–4"));
            }
            let mut options = resvg::usvg::Options::default();
            options.fontdb_mut().load_system_fonts();
            let tree = resvg::usvg::Tree::from_str(&svg(d), &options)
                .map_err(|_| bad("SVG render failed"))?;
            let size = tree.size();
            let (w, h) = (
                (size.width() * scale).ceil() as u32,
                (size.height() * scale).ceil() as u32,
            );
            if w as u64 * h as u64 > 32_000_000 {
                return Err(bad(
                    "PNG exceeds 32 megapixels; reduce resolution or use SVG",
                ));
            }
            let mut pixmap =
                resvg::tiny_skia::Pixmap::new(w, h).ok_or_else(|| bad("PNG allocation failed"))?;
            resvg::render(
                &tree,
                resvg::tiny_skia::Transform::from_scale(scale, scale),
                &mut pixmap.as_mut(),
            );
            Ok((
                "image/png",
                pixmap
                    .encode_png()
                    .map_err(|_| bad("PNG encoding failed"))?,
            ))
        }
        _ => Err(bad("Supported diagram formats: svg, png, json, csv")),
    }
}
fn csv(s: &str) -> String {
    let prefix = if s.trim_start().starts_with(['=', '+', '-', '@']) {
        "'"
    } else {
        ""
    };
    format!("\"{}{}\"", prefix, s.replace('"', "\"\""))
}
fn ascii(s: &str) -> Vec<u8> {
    s.replace('×', " x ")
        .replace('≠', " != ")
        .chars()
        .map(|c| {
            if c.is_ascii() && !c.is_control() {
                c as u8
            } else {
                b'?'
            }
        })
        .collect()
}
fn pdf_text(c: &mut pdf_writer::Content, x: f32, y: f32, size: f32, s: &str) {
    c.begin_text()
        .set_font(pdf_writer::Name(b"F1"), size)
        .next_line(x, y)
        .show(pdf_writer::Str(&ascii(s)))
        .end_text();
}
pub(super) fn report(b: &Value) -> Result<Vec<u8>, ApiError> {
    use pdf_writer::{Content, Name, Pdf, Rect, Ref};
    let mut contents: Vec<(f32, f32, Vec<u8>)> = vec![];
    let nodes = b["assessment"]["graph"]["nodes"]
        .as_array()
        .ok_or_else(|| bad("Missing report source artifacts"))?;
    let mut sections: Vec<(String, Vec<String>)> = vec![];
    sections.push(("ENGINEERING ARCHITECTURE HANDOFF".into(),vec![
      format!("Project: {}",b["project_name"].as_str().unwrap_or("Unknown")),
      format!("Document revision: {} | Approved: {}",b["version"],b["approved_at"].as_str().unwrap_or("Unknown")),
      format!("Approval: {}",b["approval_status"].as_str().unwrap_or("Unknown")),
      format!("Engineer: {}",b["approved_by"].as_str().unwrap_or("Unknown")),
      "Architecture handoff for schematic development; not a verified schematic or production BOM.".into(),
      "Selected components are not verified PCB implementations. Functional links are not electrical nets.".into(),
      "Power budgets are estimates, not measured consumption. Traceability does not mean requirements passed.".into(),
      "Complete source records, Unicode text, parameters, provenance and decisions are in architecture.json.".into()]));
    let mut context = vec![];
    if let Some(obj) = b["source_baseline_context"].as_object() {
        for (k, v) in obj {
            if k == "traceability" {
                context.push(format!(
                    "Traceability: {} version {} | {}",
                    v["id"], v["version"], v["approval_status"]
                ));
            } else {
                context.push(format!("{}: {}", k, encode(v)));
            }
        }
    }
    sections.push(("DOCUMENT CONTROL AND SOURCE BASELINES".into(), context));
    sections.push(("HARDWARE IMPLEMENTATION COVERAGE".into(),vec![encode(&b["assessment"]["graph"]["baseline_context"]["completeness"]["metrics"]),"Unallocated implementation, missing evidence and confirmed missing hardware are distinct determinations.".into()]));
    // Identity history remains in architecture.json. The selected summary only
    // describes parts actually selected in this frozen engineering snapshot.
    let selections = nodes
        .iter()
        .filter(|n| {
            n["artifact_type"] == "COMPONENT_SELECTION"
                && n["data"]["deleted"] != true
                && n["data"]["input"]["status"] == "SELECTED"
        })
        .collect::<Vec<_>>();
    let selected_ids = selections
        .iter()
        .filter_map(|n| n["artifact_id"].as_str())
        .collect::<std::collections::BTreeSet<_>>();
    let component_ids = selections
        .iter()
        .filter_map(|n| n["data"]["input"]["component_id"].as_str())
        .collect::<std::collections::BTreeSet<_>>();
    for (title, kinds) in [
        (
            "EXECUTIVE SUMMARY AND SELECTED ARCHITECTURE",
            vec!["SYSTEM_ARCHITECTURE"],
        ),
        (
            "FUNCTIONAL ARCHITECTURE",
            vec!["FUNCTIONAL_BLOCK", "FUNCTIONAL_DEPENDENCY"],
        ),
        (
            "SELECTED COMPONENT SUMMARY",
            vec![
                "COMPONENT_SELECTION",
                "COMPONENT_IDENTITY",
                "COMPONENT_ALLOCATION",
            ],
        ),
        (
            "POWER ARCHITECTURE",
            vec![
                "POWER_SOURCE",
                "POWER_CONVERSION_STAGE",
                "POWER_RAIL",
                "POWER_LOAD",
                "VERIFICATION_CALCULATION",
            ],
        ),
        ("INTERFACE ARCHITECTURE", vec!["INTER_BLOCK_INTERFACE"]),
        (
            "MANUFACTURER EVIDENCE",
            vec!["ENGINEERING_EVIDENCE", "MANUFACTURER_SOURCE"],
        ),
        (
            "ENGINEERING VERIFICATION",
            vec![
                "VERIFICATION_PLAN",
                "VERIFICATION_CHECK",
                "VERIFICATION_RESULT",
                "VERIFICATION_ISSUE",
            ],
        ),
        (
            "HARDWARE COMPLETENESS",
            vec!["COMPLETENESS_FINDING", "COMPLETENESS_RESOLUTION_PLAN"],
        ),
    ] {
        let mut rows = vec!["Artifact ID | Description | Source status".into()];
        for n in nodes
            .iter()
            .filter(|n| kinds.contains(&n["artifact_type"].as_str().unwrap_or("")))
        {
            if title == "SELECTED COMPONENT SUMMARY" {
                let included = match n["artifact_type"].as_str().unwrap_or("") {
                    "COMPONENT_SELECTION" => {
                        selected_ids.contains(n["artifact_id"].as_str().unwrap_or(""))
                    }
                    "COMPONENT_IDENTITY" => {
                        component_ids.contains(n["artifact_id"].as_str().unwrap_or(""))
                    }
                    "COMPONENT_ALLOCATION" => {
                        n["data"]["deleted"] != true
                            && selected_ids
                                .contains(n["data"]["input"]["selection_id"].as_str().unwrap_or(""))
                    }
                    _ => false,
                };
                if !included {
                    continue;
                }
            }
            rows.push(format!(
                "{} | {} | {}",
                n["artifact_id"].as_str().unwrap_or(""),
                n["title"].as_str().unwrap_or(""),
                n["lifecycle_status"].as_str().unwrap_or("UNKNOWN")
            ));
            if let Some(input) = n["data"].get("input") {
                rows.push(format!("  Recorded parameters: {}", encode(input)));
            }
            for key in [
                "outcome",
                "state",
                "severity",
                "excerpt",
                "locator",
                "url",
                "revision",
                "description",
            ] {
                if let Some(v) = n["data"].get(key) {
                    rows.push(format!("  {key}: {v}"));
                }
            }
        }
        if rows.len() == 1 {
            rows.push("No source artifacts recorded for this section. This is not a verification success.".into());
        }
        sections.push((title.into(), rows));
    }
    let mut matrix = vec!["Requirement | Requirement status | Verification outcomes".into()];
    if let Some(rows) = b["assessment"]["matrix"].as_array() {
        for r in rows {
            matrix.push(format!(
                "{} {} | {} | {}",
                r["requirement_id"].as_str().unwrap_or(""),
                r["requirement_title"].as_str().unwrap_or(""),
                r["traceability_status"],
                r["verification_outcomes"]
            ));
        }
    }
    sections.push(("SYSTEM REQUIREMENTS AND TRACEABILITY".into(), matrix));
    sections.push((
        "TRACEABILITY COVERAGE".into(),
        vec![encode(&b["assessment"]["coverage"])],
    ));
    let mut issues = vec!["Issue ID | Severity | Status | Recommended action".into()];
    if let Some(rows) = b["open_engineering_items"].as_array() {
        for r in rows {
            issues.push(format!(
                "{} | {} | {} | {} {}",
                r["id"], r["severity"], r["status"], r["description"], r["recommended_action"]
            ));
        }
    }
    sections.push(("OPEN ENGINEERING ISSUES AND ACCEPTED RISKS".into(), issues));
    let mut approvals = vec![format!("Final baseline {}: {}", b["id"], b["rationale"])];
    if let Some(rows) = b["reviews"].as_array() {
        for r in rows {
            approvals.push(format!(
                "{} revision {} | {} | {} | {} | {}",
                r["diagram_id"],
                r["diagram_revision"],
                r["stage"],
                r["decision"],
                r["reviewer"],
                r["rationale"]
            ));
        }
    }
    sections.push(("ENGINEERING APPROVAL".into(), approvals));
    sections.push((
        "NEXT ENGINEERING ACTIVITIES".into(),
        vec![
            "Review unresolved actions and obtain missing manufacturer evidence.".into(),
            "Develop and review schematics, pin-level electrical connections and PCB layout."
                .into(),
            "Perform electrical, power, RF, thermal, regulatory and physical validation.".into(),
            "Manufacturing readiness requires a separate engineering review.".into(),
        ],
    ));
    for (title, rows) in sections {
        let ls: Vec<_> = rows.iter().flat_map(|s| lines(s, 98)).collect();
        for chunk in ls.chunks(43) {
            let mut c = Content::new();
            pdf_text(&mut c, 42.0, 795.0, 13.0, &title);
            c.move_to(42.0, 783.0).line_to(550.0, 783.0).stroke();
            for (i, line) in chunk.iter().enumerate() {
                pdf_text(&mut c, 42.0, 762.0 - i as f32 * 16.0, 9.0, line);
            }
            pdf_text(
                &mut c,
                42.0,
                35.0,
                9.0,
                &format!(
                    "PCB ARCHITECT AI | Architecture handoff | page {}",
                    contents.len() + 1
                ),
            );
            contents.push((595.0, 842.0, c.finish()));
        }
    }
    let ds: Vec<Diagram> = serde_json::from_value(b["diagrams"].clone())
        .map_err(|_| bad("Missing diagram snapshots"))?;
    for d in ds {
        let (x, y, w, h) = bounds(&d);
        let max_width = d
            .layout
            .positions
            .values()
            .map(|p| p.width)
            .fold(260.0_f64, f64::max);
        let max_height = d
            .layout
            .positions
            .values()
            .map(|p| p.height)
            .fold(110.0_f64, f64::max);
        if max_width > 850.0 || max_height > 500.0 {
            return Err(bad(
                "A node exceeds readable PDF sheet bounds; reduce its presentation dimensions or export SVG",
            ));
        }
        let stride_x = 1000.0 - max_width - 20.0;
        let stride_y = 600.0 - max_height - 20.0;
        let cols = if w <= 1000.0 {
            1
        } else {
            ((w - 1000.0) / stride_x).ceil() as usize + 1
        };
        let rows = if h <= 600.0 {
            1
        } else {
            ((h - 600.0) / stride_y).ceil() as usize + 1
        };
        if cols * rows > 100 {
            return Err(bad("Diagram exceeds 100 PDF sheets; use a focused diagram"));
        }
        for row in 0..rows {
            for col in 0..cols {
                let mut c = Content::new();
                pdf_text(
                    &mut c,
                    30.0,
                    565.0,
                    14.0,
                    &format!(
                        "{} revision {} | sheet {},{}",
                        d.name,
                        d.revision,
                        col + 1,
                        row + 1
                    ),
                );
                pdf_text(
                    &mut c,
                    30.0,
                    545.0,
                    9.0,
                    "Functional connections are not verified electrical nets. See JSON for complete source records.",
                );
                let ox = x + col as f64 * stride_x;
                let oy = y + row as f64 * stride_y;
                let visible: std::collections::BTreeSet<_> = d
                    .nodes
                    .iter()
                    .filter(|n| {
                        d.layout.positions.get(&n.id).is_some_and(|p| {
                            p.x >= ox
                                && p.y >= oy
                                && p.x + p.width <= ox + 1000.0
                                && p.y + p.height <= oy + 600.0
                        })
                    })
                    .map(|n| n.id.as_str())
                    .collect();
                if visible.is_empty() {
                    continue;
                }
                c.save_state()
                    .rect(25.0, 60.0, 790.0, 475.0)
                    .clip_nonzero()
                    .end_path();
                for e in d.edges.iter().filter(|e| {
                    visible.contains(e.source_node_id.as_str())
                        && visible.contains(e.target_node_id.as_str())
                }) {
                    if let (Some(a), Some(z)) = (
                        d.layout.positions.get(&e.source_node_id),
                        d.layout.positions.get(&e.target_node_id),
                    ) {
                        c.move_to(
                            30.0 + ((a.x + a.width - ox) * 0.77) as f32,
                            525.0 - ((a.y + a.height / 2.0 - oy) * 0.77) as f32,
                        )
                        .line_to(
                            30.0 + ((z.x - ox) * 0.77) as f32,
                            525.0 - ((z.y + z.height / 2.0 - oy) * 0.77) as f32,
                        )
                        .stroke();
                        let (sx, sy, tx, ty) = (
                            30.0 + ((a.x + a.width - ox) * 0.77) as f32,
                            525.0 - ((a.y + a.height / 2.0 - oy) * 0.77) as f32,
                            30.0 + ((z.x - ox) * 0.77) as f32,
                            525.0 - ((z.y + z.height / 2.0 - oy) * 0.77) as f32,
                        );
                        let angle = (ty - sy).atan2(tx - sx);
                        for offset in [-0.45_f32, 0.45] {
                            c.move_to(tx, ty)
                                .line_to(
                                    tx - 7.0 * (angle + offset).cos(),
                                    ty - 7.0 * (angle + offset).sin(),
                                )
                                .stroke();
                        }
                        pdf_text(
                            &mut c,
                            (sx + tx) / 2.0 - e.label.len() as f32 * 1.6,
                            (sy + ty) / 2.0 + 6.0,
                            6.5,
                            &e.label,
                        );
                    }
                }
                for n in d.nodes.iter().filter(|n| visible.contains(n.id.as_str())) {
                    if let Some(p) = d.layout.positions.get(&n.id) {
                        let px = 30.0 + ((p.x - ox) * 0.77) as f32;
                        let py = 525.0 - ((p.y + p.height - oy) * 0.77) as f32;
                        c.rect(px, py, (p.width * 0.77) as f32, (p.height * 0.77) as f32)
                            .stroke();
                        pdf_text(
                            &mut c,
                            px + 6.0,
                            py + (p.height * 0.77) as f32 - 13.0,
                            8.0,
                            &n.node_type,
                        );
                        for (i, l) in lines(&n.artifact.title, 32).iter().take(3).enumerate() {
                            pdf_text(
                                &mut c,
                                px + 6.0,
                                py + (p.height * 0.77) as f32 - 28.0 - i as f32 * 12.0,
                                9.0,
                                l,
                            );
                        }
                    }
                }
                c.restore_state();
                let cross: Vec<_> = d
                    .edges
                    .iter()
                    .filter(|e| {
                        visible.contains(e.source_node_id.as_str())
                            != visible.contains(e.target_node_id.as_str())
                    })
                    .map(|e| format!("{}: {} -> {}", e.label, e.source_node_id, e.target_node_id))
                    .collect();
                let continuation = if cross.is_empty() {
                    "All shown relationships are source-backed; no electrical verification implied."
                        .to_owned()
                } else {
                    format!(
                        "Continues on another sheet / full SVG: {}",
                        cross.join("; ")
                    )
                };
                for (i, line) in lines(&continuation, 120).iter().take(2).enumerate() {
                    pdf_text(&mut c, 30.0, 55.0 - i as f32 * 10.0, 7.0, line);
                }
                pdf_text(
                    &mut c,
                    30.0,
                    30.0,
                    9.0,
                    &format!(
                        "{} | page {} | supplied layout at fixed readable scale",
                        b["project_name"].as_str().unwrap_or("Project"),
                        contents.len() + 1
                    ),
                );
                contents.push((842.0, 595.0, c.finish()));
            }
        }
    }
    let mut pdf = Pdf::new();
    let catalog = Ref::new(1);
    let pages = Ref::new(2);
    let font = Ref::new(3);
    pdf.catalog(catalog).pages(pages);
    pdf.type1_font(font).base_font(Name(b"Helvetica"));
    let refs: Vec<_> = (0..contents.len())
        .map(|i| Ref::new(4 + i as i32 * 2))
        .collect();
    pdf.pages(pages)
        .kids(refs.iter().copied())
        .count(refs.len() as i32);
    for (i, (w, h, c)) in contents.into_iter().enumerate() {
        let page = refs[i];
        let stream = Ref::new(5 + i as i32 * 2);
        let mut p = pdf.page(page);
        p.parent(pages)
            .media_box(Rect::new(0.0, 0.0, w, h))
            .contents(stream);
        p.resources().fonts().pair(Name(b"F1"), font);
        drop(p);
        pdf.stream(stream, &c);
    }
    Ok(pdf.finish())
}
pub(super) fn package_files(b: &Value) -> Result<BTreeMap<String, Vec<u8>>, ApiError> {
    let mut files = BTreeMap::new();
    let ds: Vec<Diagram> = serde_json::from_value(b["diagrams"].clone())
        .map_err(|_| bad("Package requires diagram snapshots"))?;
    for d in ds {
        let name = pcb_domain::traceability::token(&d.diagram_type).to_lowercase();
        files.insert(format!("diagrams/{name}.svg"), svg(&d).into_bytes());
    }
    files.insert("reports/engineering_architecture.pdf".into(), report(b)?);
    let mut architecture = b.clone();
    architecture["export_schema_version"] = json!("engineering-architecture-v2");
    architecture["selected_component_baseline"] = json!({"authoritative":true,"context":b["source_baseline_context"],"selections":b["assessment"]["graph"]["nodes"].as_array().into_iter().flatten().filter(|n|n["artifact_type"]=="COMPONENT_SELECTION" && n["data"]["deleted"]!=true && n["data"]["input"]["status"]=="SELECTED").map(|n|n["data"].clone()).collect::<Vec<_>>()});
    architecture["hardware_completeness_metrics"] =
        b["assessment"]["graph"]["baseline_context"]["completeness"]["metrics"].clone();
    files.insert(
        "data/architecture.json".into(),
        encode(&architecture).into_bytes(),
    );
    files.insert(
        "approvals/approval_summary.json".into(),
        encode(&b["reviews"]).into_bytes(),
    );
    let nodes = b["assessment"]["graph"]["nodes"]
        .as_array()
        .ok_or_else(|| bad("Missing source artifacts"))?;
    let selected_ids = nodes
        .iter()
        .filter(|n| {
            n["artifact_type"] == "COMPONENT_SELECTION"
                && n["data"]["deleted"] != true
                && n["data"]["input"]["status"] == "SELECTED"
        })
        .filter_map(|n| n["artifact_id"].as_str())
        .collect::<std::collections::BTreeSet<_>>();
    for (name, kind) in [
        ("selected_components", "COMPONENT_SELECTION"),
        ("functional_allocations", "COMPONENT_ALLOCATION"),
        ("interfaces", "INTER_BLOCK_INTERFACE"),
        ("power_rails", "POWER_RAIL"),
        ("verification_summary", "VERIFICATION_RESULT"),
    ] {
        let mut content = String::from("id,version,title,source_record_json\r\n");
        for n in nodes.iter().filter(|n| n["artifact_type"] == kind) {
            if (kind == "COMPONENT_SELECTION"
                && !selected_ids.contains(n["artifact_id"].as_str().unwrap_or("")))
                || (kind == "COMPONENT_ALLOCATION"
                    && (n["data"]["deleted"] == true
                        || !selected_ids
                            .contains(n["data"]["input"]["selection_id"].as_str().unwrap_or(""))))
            {
                continue;
            }
            content += &[
                n["artifact_id"].as_str().unwrap_or(""),
                n["artifact_version"].as_str().unwrap_or(""),
                n["title"].as_str().unwrap_or(""),
                &encode(&n["data"]),
            ]
            .iter()
            .map(|v| csv(v))
            .collect::<Vec<_>>()
            .join(",");
            content += "\r\n";
        }
        files.insert(format!("data/{name}.csv"), content.into_bytes());
    }
    for (name, key) in [
        ("requirements_traceability", "matrix"),
        ("open_engineering_items", "issues"),
    ] {
        let mut content = String::from("record_json\r\n");
        let data = if key == "issues" {
            &b["open_engineering_items"]
        } else {
            &b["assessment"][key]
        };
        if let Some(rows) = data.as_array() {
            for r in rows {
                content += &csv(&encode(r));
                content += "\r\n";
            }
        }
        files.insert(format!("data/{name}.csv"), content.into_bytes());
    }
    files.insert(
        "evidence/evidence_index.json".into(),
        encode(
            &nodes
                .iter()
                .filter(|n| {
                    matches!(
                        n["artifact_type"].as_str(),
                        Some("ENGINEERING_EVIDENCE" | "MANUFACTURER_SOURCE")
                    )
                })
                .collect::<Vec<_>>(),
        )
        .into_bytes(),
    );
    Ok(files)
}
pub(super) fn manifest(b: &Value, files: &BTreeMap<String, Vec<u8>>, version: usize) -> Value {
    json!({"schema_version":"engineering-package-v2","project_id":b["project_id"],"project_name":b["project_name"],"package_version":version,"generation_timestamp":b["approved_at"],"timestamp_basis":"Package job generation time; final approval time is frozen in architecture.json","source_baseline_context":b["source_baseline_context"],"final_architecture_baseline_id":b["id"],"software_version":env!("CARGO_PKG_VERSION"),"diagram_projection_version":"diagram-v1","diagram_revisions":b["diagrams"].as_array().map(|ds|ds.iter().map(|d|json!({"id":d["id"],"revision":d["revision"],"diagram_type":d["diagram_type"]})).collect::<Vec<_>>()),"export_settings":{"diagram_format":"svg","pdf_diagram_scale":0.77,"text_encoding":"PDF core Helvetica ASCII; complete Unicode source preserved in JSON"},"approval_status":b["approval_status"],"files":files.iter().map(|(name,bytes)|json!({"path":name,"bytes":bytes.len(),"sha256":format!("{:x}",Sha256::digest(bytes))})).collect::<Vec<_>>(),"known_limitations":["Architecture complete does not mean schematic complete or production ready.","Source evidence is indexed; remote documents are not bundled.","Physical validation remains required."]})
}
pub(super) fn zip_files(
    mut files: BTreeMap<String, Vec<u8>>,
    manifest: Value,
) -> Result<Vec<u8>, ApiError> {
    files.insert("manifest.json".into(), encode(&manifest).into_bytes());
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    for (name, data) in files {
        writer
            .start_file(
                format!("PCB_Architect_AI_Project/{name}"),
                SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated),
            )
            .map_err(|_| bad("ZIP entry failed"))?;
        writer
            .write_all(&data)
            .map_err(|_| bad("ZIP write failed"))?;
    }
    Ok(writer
        .finish()
        .map_err(|_| bad("ZIP finalization failed"))?
        .into_inner())
}

#[cfg(test)]
mod qa2_tests {
    use super::*;
    #[test]
    fn selected_component_pdf_excludes_rejected_identity_history() {
        let b = json!({"diagrams":[],"assessment":{"graph":{"nodes":[
            {"artifact_type":"COMPONENT_IDENTITY","artifact_id":"COMP-1","title":"SELECTED-MPN","data":{}},
            {"artifact_type":"COMPONENT_IDENTITY","artifact_id":"COMP-2","title":"REJECTED-FAKE-MPN","data":{}},
            {"artifact_type":"COMPONENT_SELECTION","artifact_id":"SEL-1","title":"Selected device","data":{"deleted":false,"input":{"component_id":"COMP-1","status":"SELECTED"}}},
            {"artifact_type":"COMPONENT_SELECTION","artifact_id":"SEL-2","title":"REJECTED-SELECTION","data":{"deleted":false,"input":{"component_id":"COMP-2","status":"REJECTED"}}}
        ]}}});
        let bytes = report(&b).unwrap();
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("SELECTED-MPN"));
        assert!(!text.contains("REJECTED-FAKE-MPN"));
        assert!(!text.contains("REJECTED-SELECTION"));
        let files = package_files(&b).unwrap();
        let csv = String::from_utf8_lossy(&files["data/selected_components.csv"]);
        assert!(csv.contains("SEL-1"));
        assert!(!csv.contains("SEL-2"));
        assert!(
            String::from_utf8_lossy(&files["data/architecture.json"]).contains("REJECTED-FAKE-MPN")
        );
        assert_eq!(
            b["assessment"]["graph"]["nodes"].as_array().unwrap().len(),
            4
        );
    }
}
