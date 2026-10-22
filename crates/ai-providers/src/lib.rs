//! Provider-neutral contract and the first protocol adapter.
use async_trait::async_trait;
use pcb_domain::VerificationState;
use reqwest::{Client, Url, header::HeaderValue};
use serde::{Deserialize, Serialize};
use std::{sync::Arc, time::Duration};
use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProviderKind {
    #[serde(rename = "OPENAI")]
    OpenAi,
    Anthropic,
    GoogleGemini,
    #[serde(rename = "OPENROUTER")]
    OpenRouter,
    Ollama,
    #[serde(rename = "OPENAI_COMPATIBLE")]
    OpenAiCompatible,
    Custom,
}

impl ProviderKind {
    pub fn supported(self) -> bool {
        matches!(
            self,
            Self::OpenAi | Self::OpenRouter | Self::Ollama | Self::OpenAiCompatible
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProviderConfig {
    pub provider: ProviderKind,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub structured_output: StructuredOutputMode,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StructuredOutputMode {
    #[default]
    JsonSchema,
    JsonObject,
    Unsupported,
}
pub struct StructuredRequest<'a> {
    pub system_prompt: &'a str,
    pub prompt: &'a str,
    pub schema: &'a serde_json::Value,
}

// Deliberately neither Serialize nor Debug: never put credentials into a response or log.
pub struct ApiKey(Zeroizing<String>);

impl ApiKey {
    pub fn new(value: String) -> Result<Self, ProviderError> {
        let value = Zeroizing::new(value);
        if value.len() > 4096 || value.chars().any(char::is_control) {
            return Err(ProviderError::InvalidConfig("Invalid API key format"));
        }
        Ok(Self(value))
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("{0}")]
    InvalidConfig(&'static str),
    #[error("This provider requires an adapter that is not implemented")]
    Unsupported,
    #[error("Structured extraction is unsupported by this provider configuration")]
    StructuredUnsupported,
    #[error("Provider request timed out")]
    Timeout,
    #[error("Could not connect to the provider")]
    Connection,
    #[error("Provider rejected the API key")]
    Authentication,
    #[error("Provider rate limit reached")]
    RateLimited,
    #[error("Provider returned an unsuccessful HTTP status ({0})")]
    Http(u16),
    #[error("Provider returned an invalid or oversized response")]
    InvalidResponse,
}

#[derive(Debug, Serialize)]
pub struct AiResponse {
    pub text: String,
    pub verification_state: VerificationState,
}

#[derive(Debug, Serialize)]
pub struct ConnectionTest {
    pub connected: bool,
    pub message: &'static str,
}

#[async_trait]
pub trait AiProvider: Send + Sync {
    async fn complete(&self, prompt: &str) -> Result<AiResponse, ProviderError>;
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError>;
    async fn structured(
        &self,
        _request: StructuredRequest<'_>,
    ) -> Result<AiResponse, ProviderError> {
        Err(ProviderError::StructuredUnsupported)
    }
}

/// New native protocols register here; domain/application consumers use only the trait.
pub fn build_provider(
    config: &ProviderConfig,
    key: ApiKey,
) -> Result<Arc<dyn AiProvider>, ProviderError> {
    if !config.provider.supported() {
        return Err(ProviderError::Unsupported);
    }
    Ok(Arc::new(OpenAiCompatible::new(config, key)?))
}

struct OpenAiCompatible {
    client: Client,
    endpoint: Url,
    model: String,
    key: ApiKey,
    structured_output: StructuredOutputMode,
}

impl OpenAiCompatible {
    fn new(config: &ProviderConfig, key: ApiKey) -> Result<Self, ProviderError> {
        if config.model.trim().is_empty() || config.model.len() > 256 {
            return Err(ProviderError::InvalidConfig(
                "Model name must contain 1–256 bytes",
            ));
        }
        let mut url = Url::parse(&config.base_url).map_err(|_| {
            ProviderError::InvalidConfig("Base URL must be an absolute HTTP(S) URL")
        })?;
        let local = matches!(url.host_str(), Some("localhost" | "127.0.0.1" | "[::1]"));
        if url.scheme() != "https" && !(url.scheme() == "http" && local) {
            return Err(ProviderError::InvalidConfig(
                "Use HTTPS, or HTTP for a loopback provider",
            ));
        }
        if url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(ProviderError::InvalidConfig(
                "Base URL cannot contain credentials, query parameters, or fragments",
            ));
        }
        if matches!(
            config.provider,
            ProviderKind::OpenAi | ProviderKind::OpenRouter
        ) && key.is_empty()
        {
            return Err(ProviderError::InvalidConfig(
                "This provider requires an API key",
            ));
        }
        let path = format!("{}/chat/completions", url.path().trim_end_matches('/'));
        url.set_path(&path);
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| ProviderError::Connection)?;
        Ok(Self {
            client,
            endpoint: url,
            model: config.model.trim().into(),
            key,
            structured_output: config.structured_output,
        })
    }

    async fn request(
        &self,
        prompt: &str,
        probe: bool,
        structured: Option<StructuredRequest<'_>>,
    ) -> Result<String, ProviderError> {
        let is_structured = structured.is_some();
        let mut body = serde_json::json!({
            "model": self.model,
            "messages": [
                {"role": "system", "content": "You assist an electronics engineer. All output is UNVERIFIED. Never invent specifications, ratings, part numbers, datasheet values, references, URLs or availability. Mark unknowns NOT_AVAILABLE. Never make final engineering decisions."},
                {"role": "user", "content": prompt}
            ],
            "stream": false
        });
        if let Some(request) = structured {
            body["messages"][0]["content"] = format!(
                "{}\nJSON schema:\n{}",
                request.system_prompt, request.schema
            )
            .into();
            body["response_format"] = match self.structured_output {
                StructuredOutputMode::JsonSchema => {
                    serde_json::json!({"type":"json_schema", "json_schema":{"name":"engineering_requirements_v1","strict":true,"schema":request.schema}})
                }
                StructuredOutputMode::JsonObject => serde_json::json!({"type":"json_object"}),
                StructuredOutputMode::Unsupported => {
                    return Err(ProviderError::StructuredUnsupported);
                }
            };
        }
        if probe {
            body["max_tokens"] = 8.into();
        }
        let mut request = self.client.post(self.endpoint.clone()).json(&body);
        if !self.key.is_empty() {
            let mut header = HeaderValue::from_str(&format!("Bearer {}", self.key.0.as_str()))
                .map_err(|_| ProviderError::InvalidConfig("Invalid API key format"))?;
            header.set_sensitive(true);
            request = request.header(reqwest::header::AUTHORIZATION, header);
        }
        let mut response = request.send().await.map_err(network_error)?;
        match response.status().as_u16() {
            200..=299 => {}
            401 | 403 => return Err(ProviderError::Authentication),
            429 => return Err(ProviderError::RateLimited),
            status => return Err(ProviderError::Http(status)),
        }
        // Bound even chunked responses. Never forward upstream error bodies or reqwest URLs.
        const LIMIT: usize = 1_048_576;
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(network_error)? {
            if bytes.len() + chunk.len() > LIMIT {
                return Err(ProviderError::InvalidResponse);
            }
            bytes.extend_from_slice(&chunk);
        }
        let value: Completion =
            serde_json::from_slice(&bytes).map_err(|_| ProviderError::InvalidResponse)?;
        let text = value
            .choices
            .into_iter()
            .next()
            .and_then(|v| v.message.content)
            .filter(|v| !v.trim().is_empty())
            .ok_or(ProviderError::InvalidResponse)?;
        if is_structured && !self.key.is_empty() {
            let decoded: serde_json::Value =
                serde_json::from_str(&text).map_err(|_| ProviderError::InvalidResponse)?;
            // Check decoded strings/keys too: Unicode JSON escapes must not bypass credential protection.
            if contains_secret(&decoded, self.key.0.as_str()) {
                return Err(ProviderError::InvalidResponse);
            }
        }
        // A provider must not be able to echo the configured credential to the frontend.
        Ok(if self.key.is_empty() {
            text
        } else {
            text.replace(self.key.0.as_str(), "[REDACTED]")
        })
    }
}

fn contains_secret(value: &serde_json::Value, key: &str) -> bool {
    match value {
        serde_json::Value::String(s) => s.contains(key),
        serde_json::Value::Array(values) => values.iter().any(|v| contains_secret(v, key)),
        serde_json::Value::Object(values) => values
            .iter()
            .any(|(name, v)| name.contains(key) || contains_secret(v, key)),
        _ => false,
    }
}

fn network_error(error: reqwest::Error) -> ProviderError {
    if error.is_timeout() {
        ProviderError::Timeout
    } else {
        ProviderError::Connection
    }
}

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
}
#[derive(Deserialize)]
struct Choice {
    message: Message,
}
#[derive(Deserialize)]
struct Message {
    content: Option<String>,
}

#[async_trait]
impl AiProvider for OpenAiCompatible {
    async fn structured(
        &self,
        request: StructuredRequest<'_>,
    ) -> Result<AiResponse, ProviderError> {
        Ok(AiResponse {
            text: self.request(request.prompt, false, Some(request)).await?,
            verification_state: VerificationState::Unverified,
        })
    }
    async fn complete(&self, prompt: &str) -> Result<AiResponse, ProviderError> {
        Ok(AiResponse {
            text: self.request(prompt, false, None).await?,
            verification_state: VerificationState::Unverified,
        })
    }

    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        self.request("Connection test only. Reply OK.", true, None)
            .await?;
        Ok(ConnectionTest {
            connected: true,
            message: "The configured model accepted a test completion. This does not verify engineering information.",
        })
    }
}
