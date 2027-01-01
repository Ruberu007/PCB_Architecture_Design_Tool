//! Provider-neutral contract and the first protocol adapter.
use async_trait::async_trait;
use pcb_domain::VerificationState;
use reqwest::{Client, Url, header::HeaderValue};
use serde::{Deserialize, Serialize};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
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
        !matches!(self, Self::Custom)
    }

    fn requires_key(self) -> bool {
        matches!(
            self,
            Self::OpenAi | Self::OpenRouter | Self::Anthropic | Self::GoogleGemini
        )
    }

    /// Anthropic and Gemini offer only the Chat Completions form of this protocol.
    fn api_mode(self, configured: ApiMode) -> ApiMode {
        match self {
            Self::Anthropic | Self::GoogleGemini => ApiMode::ChatCompletions,
            _ => configured,
        }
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
    #[serde(default)]
    pub api_mode: ApiMode,
    #[serde(default = "default_timeout")]
    pub request_timeout_seconds: u64,
    #[serde(default = "default_probe_tokens")]
    pub test_max_output_tokens: u32,
}

/// Last limit for one structured answer. The configured request timeout (5-600 s) ends it first.
pub const STRUCTURED_TIMEOUT: Duration = Duration::from_secs(605);

// Preserve the protocol of existing saved configurations. New UI configurations
// explicitly select Responses; no host/model guessing or automatic paid fallback.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ApiMode {
    Responses,
    #[default]
    ChatCompletions,
}
fn default_timeout() -> u64 {
    180
}
fn default_probe_tokens() -> u32 {
    4096
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ProbeKind {
    Models,
    #[default]
    Text,
    Structured,
}

#[derive(Debug, Serialize)]
pub struct ProbeResult {
    pub connected: bool,
    pub message: String,
    pub kind: ProbeKind,
    pub request_url: Option<String>,
    pub method: Option<&'static str>,
    pub status_code: Option<u16>,
    pub response_body: Option<String>,
    pub body_truncated: bool,
    pub error_code: Option<String>,
    pub model_available: Option<bool>,
    pub models: Vec<String>,
}
impl ProbeResult {
    fn legacy(kind: ProbeKind, test: ConnectionTest) -> Self {
        Self {
            connected: test.connected,
            message: test.message.into(),
            kind,
            request_url: None,
            method: None,
            status_code: None,
            response_body: None,
            body_truncated: false,
            error_code: None,
            model_available: None,
            models: vec![],
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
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
#[derive(Clone)]
pub struct ApiKey(Zeroizing<String>);

impl ApiKey {
    pub fn new(value: String) -> Result<Self, ProviderError> {
        let value = Zeroizing::new(value);
        if value.len() > 4096 || value.chars().any(char::is_control) {
            return Err(ProviderError::InvalidConfig("Invalid API key format"));
        }
        Ok(Self(value))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Only for handing the key to the operating system's credential store.
    pub fn store_with<T>(&self, save: impl FnOnce(&str) -> T) -> T {
        save(&self.0)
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
    #[error("Provider credit is exhausted. Check provider billing and quota before retrying.")]
    InsufficientQuota,
    #[error("Provider rejected the configured model. Check model availability and access.")]
    UnsupportedModel,
    #[error(
        "The provider could not find this address or model. Check the base URL and the model name."
    )]
    NotFound,
    #[error(
        "The provider did not accept the structured output request. In AI Settings, choose another output mode or a model that supports JSON schema."
    )]
    FormatRejected,
    #[error("Provider rate limit reached")]
    RateLimited,
    #[error("Provider returned an unsuccessful HTTP status ({0})")]
    Http(u16),
    #[error("Provider returned an invalid or oversized response")]
    InvalidResponse,
    #[error("Provider output was not valid structured JSON")]
    InvalidStructuredJson,
    #[error("Provider response was incomplete or reached its output limit")]
    IncompleteResponse,
    #[error("Provider declined to generate the requested output")]
    RefusedResponse,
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenUsage {
    pub prompt_tokens: Option<u64>,
    pub completion_tokens: Option<u64>,
    pub total_tokens: Option<u64>,
}
#[derive(Debug, Clone, Serialize)]
pub struct UsageTelemetry {
    pub model: String,
    pub request_status: &'static str,
    pub usage: Option<TokenUsage>,
}

#[async_trait]
pub trait AiProvider: Send + Sync {
    fn telemetry(&self) -> Option<UsageTelemetry> {
        None
    }
    async fn complete(&self, prompt: &str) -> Result<AiResponse, ProviderError>;
    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError>;
    async fn diagnose(&self, kind: ProbeKind) -> Result<ProbeResult, ProviderError> {
        if kind != ProbeKind::Text {
            return Err(ProviderError::Unsupported);
        }
        Ok(ProbeResult::legacy(kind, self.test_connection().await?))
    }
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
    kind: ProviderKind,
    telemetry: Mutex<Option<UsageTelemetry>>,
    client: Client,
    endpoint: Url,
    models_endpoint: Url,
    api_mode: ApiMode,
    probe_tokens: u32,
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
        let url = Url::parse(&config.base_url).map_err(|_| {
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
        if (config.provider.requires_key() || url.host_str() == Some("api.openai.com"))
            && key.0.trim().is_empty()
        {
            return Err(ProviderError::InvalidConfig(
                "This provider requires an API key; re-enter the key when saving settings",
            ));
        }
        if !(5..=600).contains(&config.request_timeout_seconds)
            || !(16..=32768).contains(&config.test_max_output_tokens)
        {
            return Err(ProviderError::InvalidConfig(
                "Timeout must be 5–600 seconds and test output limit 16–32768 tokens",
            ));
        }
        if url.path().trim_end_matches('/').ends_with("/responses")
            || url
                .path()
                .trim_end_matches('/')
                .ends_with("/chat/completions")
            || url.path().trim_end_matches('/').ends_with("/models")
        {
            return Err(ProviderError::InvalidConfig(
                "Enter the API base URL, not a responses, chat/completions or models endpoint",
            ));
        }
        let api_mode = config.provider.api_mode(config.api_mode);
        let endpoint = resource_url(
            &url,
            match api_mode {
                ApiMode::Responses => "responses",
                ApiMode::ChatCompletions => "chat/completions",
            },
        )?;
        let models_endpoint = resource_url(&url, "models")?;
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(config.request_timeout_seconds))
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| ProviderError::Connection)?;
        Ok(Self {
            kind: config.provider,
            telemetry: Mutex::new(None),
            client,
            endpoint,
            models_endpoint,
            api_mode,
            probe_tokens: config.test_max_output_tokens,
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
        if let Ok(mut state) = self.telemetry.lock() {
            *state = Some(UsageTelemetry {
                model: if self.key.is_empty() {
                    self.model.clone()
                } else {
                    self.model.replace(self.key.0.as_str(), "[REDACTED]")
                },
                request_status: "IN_PROGRESS",
                usage: None,
            });
        }
        let result = self.inner_request(prompt, probe, structured).await;
        if let Ok(mut state) = self.telemetry.lock() {
            *state = Some(UsageTelemetry {
                model: if self.key.is_empty() {
                    self.model.clone()
                } else {
                    self.model.replace(self.key.0.as_str(), "[REDACTED]")
                },
                request_status: if result.is_ok() {
                    "SUCCEEDED"
                } else {
                    "FAILED"
                },
                usage: result.as_ref().ok().and_then(|(_, usage)| usage.clone()),
            });
        }
        result.map(|(text, _)| text)
    }

    async fn inner_request(
        &self,
        prompt: &str,
        probe: bool,
        structured: Option<StructuredRequest<'_>>,
    ) -> Result<(String, Option<TokenUsage>), ProviderError> {
        let is_structured = structured.is_some();
        let body = self.body(prompt, probe, structured)?;
        let response = self.send(self.endpoint.clone(), Some(body)).await?;
        if let Some(error) = response.read_error {
            return Err(error);
        }
        if !(200..300).contains(&response.status) {
            return Err(match http_error(response.status, &response.bytes) {
                ProviderError::Http(400 | 422) if is_structured => ProviderError::FormatRejected,
                error => error,
            });
        }
        if response.truncated {
            return Err(ProviderError::InvalidResponse);
        }
        let value: serde_json::Value =
            serde_json::from_slice(&response.bytes).map_err(|_| ProviderError::InvalidResponse)?;
        let (mut text, usage) = self.decode(&value)?;
        if is_structured {
            text = unfence(&text).to_owned();
        }
        if is_structured {
            let decoded: serde_json::Value =
                serde_json::from_str(&text).map_err(|_| ProviderError::InvalidStructuredJson)?;
            // Check decoded strings/keys too: Unicode JSON escapes must not bypass credential protection.
            if !self.key.is_empty() && contains_secret(&decoded, self.key.0.as_str()) {
                return Err(ProviderError::InvalidResponse);
            }
        }
        // A provider must not be able to echo the configured credential to the frontend.
        Ok((
            if self.key.is_empty() {
                text
            } else {
                text.replace(self.key.0.as_str(), "[REDACTED]")
            },
            usage,
        ))
    }
}

mod compatible_protocol;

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

#[async_trait]
impl AiProvider for OpenAiCompatible {
    fn telemetry(&self) -> Option<UsageTelemetry> {
        self.telemetry.lock().ok().and_then(|state| state.clone())
    }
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

    async fn diagnose(&self, kind: ProbeKind) -> Result<ProbeResult, ProviderError> {
        self.probe(kind).await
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

fn resource_url(base: &Url, resource: &str) -> Result<Url, ProviderError> {
    let mut url = base.clone();
    url.path_segments_mut()
        .map_err(|_| ProviderError::InvalidConfig("Base URL must support path segments"))?
        .pop_if_empty()
        .extend(resource.split('/'));
    Ok(url)
}

fn http_error(status: u16, bytes: &[u8]) -> ProviderError {
    if matches!(status, 401 | 403) {
        return ProviderError::Authentication;
    }
    let error: serde_json::Value = serde_json::from_slice(bytes).unwrap_or_default();
    // Gemini can wrap its error object in an array.
    let error = error.get(0).cloned().unwrap_or(error);
    let code = error.pointer("/error/code").and_then(|v| v.as_str());
    let kind = error.pointer("/error/type").and_then(|v| v.as_str());
    if matches!(
        code,
        Some("credit_balance_exhausted" | "insufficient_quota")
    ) || kind == Some("insufficient_quota")
    {
        return ProviderError::InsufficientQuota;
    }
    if matches!(code, Some("model_not_found" | "unsupported_model")) {
        return ProviderError::UnsupportedModel;
    }
    if status == 400 && invalid_key(&error) {
        return ProviderError::Authentication;
    }
    match status {
        429 => ProviderError::RateLimited,
        404 => ProviderError::NotFound,
        _ => ProviderError::Http(status),
    }
}

/// Gemini answers an invalid key with HTTP 400 instead of 401.
fn invalid_key(error: &serde_json::Value) -> bool {
    let reason = error
        .pointer("/error/details")
        .and_then(|v| v.as_array())
        .is_some_and(|details| details.iter().any(|d| d["reason"] == "API_KEY_INVALID"));
    reason
        || error
            .pointer("/error/message")
            .and_then(|v| v.as_str())
            .is_some_and(|v| v.starts_with("API key not valid"))
}

/// Claude's strict mode refuses size limits. The backend still validates every answer
/// against the full schema, and the prompt still contains it.
fn drop_size_limits(schema: &mut serde_json::Value) {
    match schema {
        serde_json::Value::Object(map) => {
            if map.contains_key("type") || map.contains_key("enum") {
                for key in [
                    "minLength",
                    "maxLength",
                    "minimum",
                    "maximum",
                    "minItems",
                    "maxItems",
                ] {
                    if !map.get(key).is_some_and(|v| v.is_object()) {
                        map.remove(key);
                    }
                }
            }
            map.values_mut().for_each(drop_size_limits);
        }
        serde_json::Value::Array(values) => values.iter_mut().for_each(drop_size_limits),
        _ => {}
    }
}

/// Some models put JSON inside a Markdown code block.
fn unfence(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix("```json")
        .or_else(|| text.strip_prefix("```"))
        .and_then(|v| v.strip_suffix("```"))
        .map_or(text, str::trim)
}
