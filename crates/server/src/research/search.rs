use async_trait::async_trait;
use pcb_domain::research::ResearchQuery;
use serde::Deserialize;
use std::time::Duration;
#[derive(Debug, Clone, Deserialize)]
pub struct SearchResult {
    pub title: String,
    pub url: String,
}
#[async_trait]
pub trait SearchProvider: Send + Sync {
    fn name(&self) -> &str;
    async fn search(
        &self,
        query: &ResearchQuery,
        limit: usize,
    ) -> Result<Vec<SearchResult>, String>;
}
pub struct NoSearchProvider;
#[async_trait]
impl SearchProvider for NoSearchProvider {
    fn name(&self) -> &str {
        "MANUAL_URLS"
    }
    async fn search(&self, _: &ResearchQuery, _: usize) -> Result<Vec<SearchResult>, String> {
        Err("Automatic search is not configured. Set PCB_SEARCH_API_KEY for Brave Search or import document URLs.".into())
    }
}
// Never Debug/Serialize the search credential. The API endpoint is fixed and cannot redirect it.
pub struct BraveSearchProvider {
    key: zeroize::Zeroizing<String>,
}
impl BraveSearchProvider {
    pub fn new(key: String) -> Result<Self, &'static str> {
        if key.is_empty() || key.len() > 4096 || key.chars().any(char::is_control) {
            return Err("Invalid search credential");
        }
        Ok(Self {
            key: zeroize::Zeroizing::new(key),
        })
    }
}
#[async_trait]
impl SearchProvider for BraveSearchProvider {
    fn name(&self) -> &str {
        "BRAVE"
    }
    async fn search(
        &self,
        query: &ResearchQuery,
        limit: usize,
    ) -> Result<Vec<SearchResult>, String> {
        let filter = if query.preferred_domains.is_empty() {
            String::new()
        } else {
            format!(
                " ({})",
                query
                    .preferred_domains
                    .iter()
                    .take(8)
                    .map(|d| format!("site:{d}"))
                    .collect::<Vec<_>>()
                    .join(" OR ")
            )
        };
        let client = reqwest::Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(12))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| "Could not initialize search")?;
        let mut key = reqwest::header::HeaderValue::from_str(&self.key)
            .map_err(|_| "Invalid search credential")?;
        key.set_sensitive(true);
        let mut response = client
            .get("https://api.search.brave.com/res/v1/web/search")
            .query(&[
                ("q", format!("{}{}", query.query, filter)),
                ("count", limit.min(10).to_string()),
            ])
            .header("X-Subscription-Token", key)
            .send()
            .await
            .map_err(|_| "Search connection or timeout failure")?;
        if !response.status().is_success() {
            return Err(format!(
                "Search returned HTTP {}",
                response.status().as_u16()
            ));
        }
        let mut bytes = Vec::new();
        while let Some(chunk) = response
            .chunk()
            .await
            .map_err(|_| "Could not read search response")?
        {
            if bytes.len() + chunk.len() > 512_000 {
                return Err("Search response exceeds limit".into());
            }
            bytes.extend_from_slice(&chunk);
        }
        #[derive(Deserialize)]
        struct Results {
            web: Option<Web>,
        }
        #[derive(Deserialize)]
        struct Web {
            results: Vec<SearchResult>,
        }
        let result: Results =
            serde_json::from_slice(&bytes).map_err(|_| "Invalid search response")?;
        Ok(result
            .web
            .map(|w| w.results.into_iter().take(limit).collect())
            .unwrap_or_default())
    }
}
