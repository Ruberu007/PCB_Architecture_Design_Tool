//! Public HTTPS retrieval with DNS pinning at every redirect; no proxy/environment escape hatch.
use super::policy::{canonicalize, public_ip};
use async_trait::async_trait;
use pcb_domain::research::{DocumentChunk, EvidenceLocator, normalize};
use scraper::{Html, Selector};
use std::{net::SocketAddr, time::Duration};
#[derive(Clone)]
pub struct FetchedDocument {
    pub canonical_url: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}
#[async_trait]
pub trait DocumentFetcher: Send + Sync {
    async fn fetch(&self, url: &str, max_bytes: usize) -> Result<FetchedDocument, String>;
}
pub struct PublicDocumentFetcher;
#[async_trait]
impl DocumentFetcher for PublicDocumentFetcher {
    async fn fetch(&self, raw: &str, max_bytes: usize) -> Result<FetchedDocument, String> {
        tokio::time::timeout(Duration::from_secs(35), async {
            let mut url = canonicalize(raw).map_err(str::to_owned)?;
            for hop in 0..=4 {
                let host = url
                    .host_str()
                    .ok_or("Invalid source host")?
                    .trim_matches(['[', ']'])
                    .to_owned();
                let addresses: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 443))
                    .await
                    .map_err(|_| "Source DNS lookup failed")?
                    .collect();
                if addresses.is_empty() || addresses.iter().any(|a| !public_ip(a.ip())) {
                    return Err("Source DNS resolves to a forbidden address".into());
                }
                let client = reqwest::Client::builder()
                    .no_proxy()
                    .redirect(reqwest::redirect::Policy::none())
                    .resolve_to_addrs(&host, &addresses)
                    .connect_timeout(Duration::from_secs(5))
                    .timeout(Duration::from_secs(20))
                    .user_agent("PCBArchitectResearch/0.3 (+engineer-initiated-document-retrieval)")
                    .build()
                    .map_err(|_| "Could not initialize source retrieval")?;
                let mut response = client
                    .get(url.clone())
                    .header("accept", "application/pdf,text/html;q=0.9")
                    .send()
                    .await
                    .map_err(|_| "Source connection, TLS, or timeout failure")?;
                if response.status().is_redirection() {
                    if hop == 4 {
                        return Err("Source redirect limit reached".into());
                    }
                    let location = response
                        .headers()
                        .get(reqwest::header::LOCATION)
                        .and_then(|h| h.to_str().ok())
                        .ok_or("Invalid source redirect")?;
                    url = canonicalize(
                        url.join(location)
                            .map_err(|_| "Invalid source redirect")?
                            .as_str(),
                    )
                    .map_err(str::to_owned)?;
                    continue;
                }
                if !response.status().is_success() {
                    return Err(format!(
                        "Source returned HTTP {}",
                        response.status().as_u16()
                    ));
                }
                let mime = response
                    .headers()
                    .get(reqwest::header::CONTENT_TYPE)
                    .and_then(|h| h.to_str().ok())
                    .unwrap_or("")
                    .split(';')
                    .next()
                    .unwrap_or("")
                    .trim()
                    .to_ascii_lowercase();
                if !matches!(
                    mime.as_str(),
                    "application/pdf" | "text/html" | "application/xhtml+xml"
                ) {
                    return Err("Source MIME type is not supported".into());
                }
                if response
                    .content_length()
                    .is_some_and(|n| n > max_bytes as u64)
                {
                    return Err("Source exceeds document size limit".into());
                }
                let mut bytes = Vec::new();
                while let Some(chunk) = response
                    .chunk()
                    .await
                    .map_err(|_| "Could not read source document")?
                {
                    if bytes.len() + chunk.len() > max_bytes {
                        return Err("Source exceeds document size limit".into());
                    }
                    bytes.extend_from_slice(&chunk);
                }
                return Ok(FetchedDocument {
                    canonical_url: url.to_string(),
                    mime,
                    bytes,
                });
            }
            Err("Source redirect limit reached".into())
        })
        .await
        .map_err(|_| "Source retrieval timed out".to_string())?
    }
}
#[derive(Clone)]
pub struct ParsedDocument {
    pub title: Option<String>,
    pub document_number: Option<String>,
    pub document_revision: Option<String>,
    pub publication_date: Option<String>,
    pub chunks: Vec<DocumentChunk>,
}
pub trait DocumentParser: Send + Sync {
    fn parse(&self, document: &FetchedDocument) -> Result<ParsedDocument, String>;
}
pub struct TechnicalDocumentParser;
fn add_chunks(chunks: &mut Vec<DocumentChunk>, text: &str, locator: EvidenceLocator) {
    let text = normalize(text);
    // Bound retained content and chunk sizes independently from download bytes.
    if chunks.len() >= 120 || text.is_empty() {
        return;
    }
    let chars: Vec<char> = text.chars().collect();
    for part in chars.chunks(2200) {
        if chunks.len() >= 120 {
            break;
        }
        chunks.push(DocumentChunk {
            index: chunks.len(),
            text: part.iter().collect(),
            locator: locator.clone(),
        });
    }
}
impl DocumentParser for TechnicalDocumentParser {
    fn parse(&self, document: &FetchedDocument) -> Result<ParsedDocument, String> {
        let mut result = ParsedDocument {
            title: None,
            document_number: None,
            document_revision: None,
            publication_date: None,
            chunks: vec![],
        };
        if document.mime == "application/pdf" {
            if !document.bytes.starts_with(b"%PDF-") {
                return Err("Invalid PDF header".into());
            }
            let pdf = pdf_extract::Document::load_mem(&document.bytes)
                .map_err(|_| "Invalid or encrypted PDF")?;
            let pages = pdf.get_pages();
            if pages.len() > 250 {
                return Err("PDF exceeds page limit".into());
            }
            if let Ok(info) = pdf
                .trailer
                .get(b"Info")
                .and_then(|o| o.as_reference())
                .and_then(|id| pdf.get_dictionary(id))
            {
                {
                    let (key, slot) = (b"Title".as_slice(), &mut result.title);
                    if let Ok(bytes) = info.get(key).and_then(|v| v.as_str()) {
                        let text = String::from_utf8_lossy(bytes)
                            .trim()
                            .chars()
                            .take(200)
                            .collect::<String>();
                        if !text.is_empty() {
                            *slot = Some(text);
                        }
                    }
                }
            }
            for page in pages.keys() {
                let mut text = String::new();
                let mut output = pdf_extract::PlainTextOutput::new(&mut text);
                pdf_extract::output_doc_page(&pdf, &mut output, *page)
                    .map_err(|_| "PDF text extraction failed")?;
                add_chunks(
                    &mut result.chunks,
                    &text,
                    EvidenceLocator {
                        page: Some(*page),
                        ..Default::default()
                    },
                );
                if result.chunks.len() >= 120 {
                    break;
                }
            }
        } else {
            let html = Html::parse_document(
                std::str::from_utf8(&document.bytes)
                    .map_err(|_| "HTML requires supported UTF-8 text encoding")?,
            );
            let select = |s: &str| Selector::parse(s).expect("static HTML selector");
            result.title = html.select(&select("title")).next().map(|e| {
                normalize(&e.text().collect::<Vec<_>>().join(" "))
                    .chars()
                    .take(200)
                    .collect()
            });
            for meta in html.select(&select("meta[name],meta[property]")) {
                let key = meta
                    .value()
                    .attr("name")
                    .or_else(|| meta.value().attr("property"))
                    .unwrap_or("")
                    .to_lowercase();
                let value = meta
                    .value()
                    .attr("content")
                    .unwrap_or("")
                    .trim()
                    .chars()
                    .take(200)
                    .collect::<String>();
                if value.is_empty() {
                    continue;
                }
                match key.as_str() {
                    "document-revision" | "revision" => result.document_revision = Some(value),
                    "document-number" | "citation_technical_report_number" => {
                        result.document_number = Some(value)
                    }
                    "article:published_time" | "date" | "citation_publication_date" => {
                        result.publication_date = Some(value)
                    }
                    _ => {}
                }
            }
            let root = html
                .select(&select("main,article,[role=main]"))
                .next()
                .unwrap_or_else(|| html.root_element());
            let mut heading = None;
            let mut section = None;
            for node in root.select(&select("h1,h2,h3,h4,p,li,tr,pre")) {
                if node
                    .ancestors()
                    .filter_map(scraper::ElementRef::wrap)
                    .any(|a| {
                        matches!(
                            a.value().name(),
                            "nav"
                                | "footer"
                                | "header"
                                | "script"
                                | "style"
                                | "noscript"
                                | "aside"
                                | "form"
                        ) || a.value().attr("role") == Some("navigation")
                            || a.value().attr("aria-hidden") == Some("true")
                            || a.value().attr("class").is_some_and(|c| {
                                c.to_lowercase().contains("cookie")
                                    || c.to_lowercase().contains("advert")
                            })
                    })
                {
                    continue;
                }
                let text = normalize(
                    &node
                        .descendants()
                        .filter(|n| {
                            !n.ancestors()
                                .filter_map(scraper::ElementRef::wrap)
                                .any(|a| {
                                    matches!(a.value().name(), "script" | "style" | "noscript")
                                })
                        })
                        .filter_map(|n| n.value().as_text().map(|s| s.to_string()))
                        .collect::<Vec<_>>()
                        .join(" "),
                );
                if matches!(node.value().name(), "h1" | "h2" | "h3" | "h4") {
                    heading = Some(text.chars().take(200).collect());
                    section = node.value().attr("id").map(str::to_owned);
                }
                let paragraph = result.chunks.len() as u32 + 1;
                if text.len() >= 15
                    || (!text.is_empty()
                        && matches!(node.value().name(), "h1" | "h2" | "h3" | "h4"))
                {
                    add_chunks(
                        &mut result.chunks,
                        &text,
                        EvidenceLocator {
                            heading: heading.clone(),
                            section: section.clone(),
                            anchor: node.value().attr("id").map(str::to_owned),
                            paragraph: Some(paragraph),
                            ..Default::default()
                        },
                    );
                }
            }
        }
        if result.chunks.iter().map(|c| c.text.len()).sum::<usize>() < 40 {
            return Err(
                "No usable technical text; scanned, empty, or JavaScript-only document".into(),
            );
        }
        Ok(result)
    }
}
