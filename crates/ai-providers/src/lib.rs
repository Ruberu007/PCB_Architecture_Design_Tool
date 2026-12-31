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
/// Longest wait for one structured answer. Reasoning models often need more than 30 seconds.
pub const STRUCTURED_TIMEOUT: Duration = Duration::from_secs(150);
const PROBE_TIMEOUT: Duration = Duration::from_secs(30);
/// Enough for a reasoning model to answer "OK"; the probe never needs more.
const PROBE_TOKENS: u32 = 1024;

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
    telemetry: Mutex<Option<UsageTelemetry>>,
    client: Client,
    endpoint: Url,
    kind: ProviderKind,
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
        if config.provider.requires_key() && key.is_empty() {
            return Err(ProviderError::InvalidConfig(
                "This provider requires an API key",
            ));
        }
        // Provider pages often show the full endpoint, so accept it as well as the API root.
        let root = url.path().trim_end_matches('/');
        let root = root.strip_suffix("/chat/completions").unwrap_or(root);
        let path = format!("{root}/chat/completions");
        url.set_path(&path);
        let client = Client::builder()
            .connect_timeout(Duration::from_secs(5))
            .timeout(STRUCTURED_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|_| ProviderError::Connection)?;
        Ok(Self {
            telemetry: Mutex::new(None),
            client,
            endpoint: url,
            kind: config.provider,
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
        let limit = probe.then_some(if self.kind == ProviderKind::OpenAi {
            "max_completion_tokens"
        } else {
            "max_tokens"
        });
        let mut result = self.inner_request(prompt, probe, limit, structured).await;
        if matches!(result, Err(Failure::TokenField)) {
            result = self.inner_request(prompt, probe, None, None).await;
        }
        let result = result.map_err(|failure| match failure {
            Failure::Provider(error) => error,
            Failure::TokenField => ProviderError::Http(400),
        });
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
        token_field: Option<&'static str>,
        structured: Option<StructuredRequest<'_>>,
    ) -> Result<(String, Option<TokenUsage>), Failure> {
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
                    let mut schema = request.schema.clone();
                    if self.kind == ProviderKind::Anthropic {
                        drop_size_limits(&mut schema);
                    }
                    serde_json::json!({"type":"json_schema", "json_schema":{"name":"engineering_requirements_v1","strict":true,"schema":schema}})
                }
                StructuredOutputMode::JsonObject => serde_json::json!({"type":"json_object"}),
                StructuredOutputMode::Unsupported => {
                    return Err(ProviderError::StructuredUnsupported.into());
                }
            };
        }
        if let Some(field) = token_field {
            body[field] = PROBE_TOKENS.into();
        }
        let mut request = self.client.post(self.endpoint.clone()).json(&body);
        if probe {
            request = request.timeout(PROBE_TIMEOUT);
        }
        if !self.key.is_empty() {
            let mut header = HeaderValue::from_str(&format!("Bearer {}", self.key.0.as_str()))
                .map_err(|_| ProviderError::InvalidConfig("Invalid API key format"))?;
            header.set_sensitive(true);
            request = request.header(reqwest::header::AUTHORIZATION, header);
        }
        let mut response = request.send().await.map_err(network_error)?;
        let status = response.status().as_u16();
        if status == 401 || status == 403 {
            return Err(ProviderError::Authentication.into());
        }
        if !(200..=299).contains(&status) {
            // Read only a bounded error envelope; never return provider messages or URLs.
            let mut bytes = Vec::new();
            while let Some(chunk) = response.chunk().await.map_err(network_error)? {
                if bytes.len() + chunk.len() > 16_384 {
                    break;
                }
                bytes.extend_from_slice(&chunk);
            }
            let error: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_default();
            // Gemini can wrap its error object in an array.
            let error = error.get(0).cloned().unwrap_or(error);
            let code = error.pointer("/error/code").and_then(|v| v.as_str());
            let kind = error.pointer("/error/type").and_then(|v| v.as_str());
            if code == Some("credit_balance_exhausted")
                || code == Some("insufficient_quota")
                || kind == Some("insufficient_quota")
            {
                return Err(ProviderError::InsufficientQuota.into());
            }
            if code == Some("model_not_found") || code == Some("unsupported_model") {
                return Err(ProviderError::UnsupportedModel.into());
            }
            if status == 400 && invalid_key(&error) {
                return Err(ProviderError::Authentication.into());
            }
            if status == 400
                && let Some(field) = token_field
                && error.pointer("/error/param").and_then(|v| v.as_str()) == Some(field)
            {
                return Err(Failure::TokenField);
            }
            return Err(match status {
                429 => ProviderError::RateLimited,
                404 => ProviderError::NotFound,
                400 | 422 if is_structured => ProviderError::FormatRejected,
                _ => ProviderError::Http(status),
            }
            .into());
        }
        // Bound even chunked responses. Never forward upstream error bodies or reqwest URLs.
        const LIMIT: usize = 1_048_576;
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(network_error)? {
            if bytes.len() + chunk.len() > LIMIT {
                return Err(ProviderError::InvalidResponse.into());
            }
            bytes.extend_from_slice(&chunk);
        }
        let value: Completion =
            serde_json::from_slice(&bytes).map_err(|_| ProviderError::InvalidResponse)?;
        let choice = value
            .choices
            .into_iter()
            .next()
            .ok_or(ProviderError::InvalidResponse)?;
        let stopped_at_limit = choice.finish_reason.as_deref() == Some("length");
        let text = match choice.message.content.filter(|v| !v.trim().is_empty()) {
            Some(text) if is_structured => unfence(&text).to_owned(),
            Some(text) => text,
            // A reasoning model can spend the whole probe limit on thinking. It still answered.
            None if probe && stopped_at_limit => String::new(),
            None => return Err(ProviderError::InvalidResponse.into()),
        };
        if is_structured && !self.key.is_empty() {
            let decoded: serde_json::Value =
                serde_json::from_str(&text).map_err(|_| ProviderError::InvalidResponse)?;
            // Check decoded strings/keys too: Unicode JSON escapes must not bypass credential protection.
            if contains_secret(&decoded, self.key.0.as_str()) {
                return Err(ProviderError::InvalidResponse.into());
            }
        }
        // A provider must not be able to echo the configured credential to the frontend.
        Ok((
            if self.key.is_empty() {
                text
            } else {
                text.replace(self.key.0.as_str(), "[REDACTED]")
            },
            value.usage,
        ))
    }
}

/// `TokenField` stays inside this adapter: the provider refused only the probe's token limit.
enum Failure {
    Provider(ProviderError),
    TokenField,
}
impl From<ProviderError> for Failure {
    fn from(error: ProviderError) -> Self {
        Self::Provider(error)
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
    #[serde(default)]
    usage: Option<TokenUsage>,
    choices: Vec<Choice>,
}
#[derive(Deserialize)]
struct Choice {
    #[serde(default)]
    finish_reason: Option<String>,
    message: Message,
}
#[derive(Deserialize)]
struct Message {
    content: Option<String>,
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

    async fn test_connection(&self) -> Result<ConnectionTest, ProviderError> {
        self.request("Connection test only. Reply OK.", true, None)
            .await?;
        Ok(ConnectionTest {
            connected: true,
            message: "The configured model accepted a test completion. This does not verify engineering information.",
        })
    }
}
