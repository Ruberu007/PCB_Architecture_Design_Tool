use super::*;
use serde_json::{Value, json};

const ENGINEERING_PROMPT: &str = "You assist an electronics engineer. All output is UNVERIFIED. Never invent specifications, ratings, part numbers, datasheet values, references, URLs or availability. Mark unknowns NOT_AVAILABLE. Never make final engineering decisions.";
pub(super) struct TransportResponse {
    pub(super) status: u16,
    pub(super) bytes: Vec<u8>,
    pub(super) truncated: bool,
    pub(super) read_error: Option<ProviderError>,
}

impl OpenAiCompatible {
    pub(super) fn body(
        &self,
        prompt: &str,
        probe: bool,
        structured: Option<StructuredRequest<'_>>,
    ) -> Result<Value, ProviderError> {
        let instruction = if let Some(request) = &structured {
            format!(
                "{}\nJSON schema:\n{}",
                request.system_prompt, request.schema
            )
        } else if probe {
            "This is a plain-text connectivity test. Reply OK.".into()
        } else {
            ENGINEERING_PROMPT.into()
        };
        let mut body = match self.api_mode {
            ApiMode::Responses => {
                json!({"model":self.model,"instructions":instruction,"input":prompt,"stream":false,"store":false})
            }
            ApiMode::ChatCompletions => {
                json!({"model":self.model,"messages":[{"role":"system","content":instruction},{"role":"user","content":prompt}],"stream":false})
            }
        };
        if let Some(request) = structured {
            let mut schema = request.schema.clone();
            if self.kind == ProviderKind::Anthropic {
                drop_size_limits(&mut schema);
            }
            let format = match self.structured_output {
                StructuredOutputMode::JsonSchema => {
                    json!({"type":"json_schema","name":"engineering_requirements_v1","strict":true,"schema":schema})
                }
                StructuredOutputMode::JsonObject => json!({"type":"json_object"}),
                StructuredOutputMode::Unsupported => {
                    return Err(ProviderError::StructuredUnsupported);
                }
            };
            match self.api_mode {
                ApiMode::Responses => body["text"] = json!({"format":format}),
                ApiMode::ChatCompletions => {
                    body["response_format"] = if matches!(
                        self.structured_output,
                        StructuredOutputMode::JsonSchema
                    ) {
                        json!({"type":"json_schema","json_schema":{"name":"engineering_requirements_v1","strict":true,"schema":schema}})
                    } else {
                        format
                    }
                }
            }
        }
        // Legacy compatible endpoints disagree about max_tokens vs
        // max_completion_tokens. A minimal chat test sends neither parameter.
        if probe && self.api_mode == ApiMode::Responses {
            body["max_output_tokens"] = self.probe_tokens.into();
        }
        Ok(body)
    }

    pub(super) async fn send(
        &self,
        url: Url,
        body: Option<Value>,
    ) -> Result<TransportResponse, ProviderError> {
        let mut request = match body {
            Some(value) => self.client.post(url).json(&value),
            None => self.client.get(url),
        };
        if !self.key.is_empty() {
            let mut header = HeaderValue::from_str(&format!("Bearer {}", self.key.0.as_str()))
                .map_err(|_| ProviderError::InvalidConfig("Invalid API key format"))?;
            header.set_sensitive(true);
            request = request.header(reqwest::header::AUTHORIZATION, header);
        }
        let mut response = request.send().await.map_err(network_error)?;
        let status = response.status().as_u16();
        let limit = if (200..300).contains(&status) {
            1_048_576
        } else {
            16_384
        };
        let mut bytes = Vec::new();
        let mut truncated = false;
        loop {
            let chunk = match response.chunk().await {
                Ok(Some(chunk)) => chunk,
                Ok(None) => break,
                Err(error) => {
                    return Ok(TransportResponse {
                        status,
                        bytes,
                        truncated: true,
                        read_error: Some(network_error(error)),
                    });
                }
            };
            let remaining = limit - bytes.len();
            bytes.extend_from_slice(&chunk[..chunk.len().min(remaining)]);
            if chunk.len() > remaining {
                truncated = true;
                break;
            }
        }
        Ok(TransportResponse {
            status,
            bytes,
            truncated,
            read_error: None,
        })
    }

    pub(super) fn decode(
        &self,
        value: &Value,
    ) -> Result<(String, Option<TokenUsage>), ProviderError> {
        let (text, usage) = match self.api_mode {
            ApiMode::ChatCompletions => {
                if value
                    .pointer("/choices/0/finish_reason")
                    .and_then(Value::as_str)
                    == Some("length")
                {
                    return Err(ProviderError::IncompleteResponse);
                }
                if value
                    .pointer("/choices/0/message/refusal")
                    .and_then(Value::as_str)
                    .is_some_and(|s| !s.is_empty())
                    || value
                        .pointer("/choices/0/finish_reason")
                        .and_then(Value::as_str)
                        == Some("content_filter")
                {
                    return Err(ProviderError::RefusedResponse);
                }
                (
                    value
                        .pointer("/choices/0/message/content")
                        .and_then(Value::as_str)
                        .ok_or(ProviderError::InvalidResponse)?
                        .to_string(),
                    value
                        .get("usage")
                        .filter(|v| !v.is_null())
                        .and_then(|v| serde_json::from_value(v.clone()).ok()),
                )
            }
            ApiMode::Responses => {
                if value.get("status").and_then(Value::as_str) == Some("incomplete") {
                    return Err(ProviderError::IncompleteResponse);
                }
                if value
                    .get("status")
                    .and_then(Value::as_str)
                    .is_some_and(|s| s != "completed")
                    || value.get("error").is_some_and(|v| !v.is_null())
                {
                    return Err(ProviderError::InvalidResponse);
                }
                let output = value
                    .get("output")
                    .and_then(Value::as_array)
                    .ok_or(ProviderError::InvalidResponse)?;
                let mut text = String::new();
                for item in output {
                    if item.get("type").and_then(Value::as_str) != Some("message") {
                        continue;
                    }
                    if let Some(content) = item.get("content").and_then(Value::as_array) {
                        for part in content {
                            if part.get("type").and_then(Value::as_str) == Some("refusal") {
                                return Err(ProviderError::RefusedResponse);
                            }
                            if part.get("type").and_then(Value::as_str) == Some("output_text")
                                && let Some(chunk) = part.get("text").and_then(Value::as_str)
                            {
                                text.push_str(chunk);
                            }
                        }
                    }
                }
                let usage = value
                    .get("usage")
                    .filter(|v| v.is_object())
                    .map(|v| TokenUsage {
                        prompt_tokens: v.get("input_tokens").and_then(Value::as_u64),
                        completion_tokens: v.get("output_tokens").and_then(Value::as_u64),
                        total_tokens: v.get("total_tokens").and_then(Value::as_u64),
                    });
                (text, usage)
            }
        };
        if text.trim().is_empty() {
            return Err(ProviderError::InvalidResponse);
        }
        Ok((text, usage))
    }

    fn redact(&self, text: &str) -> String {
        // Decode ASCII JSON escapes even in malformed/truncated error bodies, so
        // escaped credential echoes cannot bypass exact-key redaction.
        let mut normalized = String::new();
        let mut chars = text.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\\' && chars.peek() == Some(&'u') {
                let mut lookahead = chars.clone();
                lookahead.next();
                let digits: String = lookahead.by_ref().take(4).collect();
                if digits.len() == 4
                    && let Ok(number) = u32::from_str_radix(&digits, 16)
                    && number < 128
                {
                    normalized.push(char::from_u32(number).unwrap());
                    chars = lookahead;
                    continue;
                }
            }
            normalized.push(c);
        }
        let safe = if self.key.is_empty() {
            normalized
        } else {
            normalized.replace(self.key.0.as_str(), "[REDACTED]")
        };
        safe.chars()
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
            .collect()
    }

    fn redact_json(&self, value: Value, depth: usize) -> Value {
        match value {
            Value::String(text) => {
                if depth < 16
                    && let Ok(inner) = serde_json::from_str::<Value>(&text)
                {
                    Value::String(
                        serde_json::to_string(&self.redact_json(inner, depth + 1))
                            .unwrap_or_default(),
                    )
                } else {
                    Value::String(self.redact(&text))
                }
            }
            Value::Array(values) => Value::Array(
                values
                    .into_iter()
                    .map(|v| self.redact_json(v, depth + 1))
                    .collect(),
            ),
            Value::Object(values) => Value::Object(
                values
                    .into_iter()
                    .map(|(k, v)| (self.redact(&k), self.redact_json(v, depth + 1)))
                    .collect(),
            ),
            other => other,
        }
    }

    fn diagnostic_body(&self, bytes: &[u8]) -> String {
        match serde_json::from_slice::<Value>(bytes) {
            Ok(value) => {
                serde_json::to_string_pretty(&self.redact_json(value, 0)).unwrap_or_default()
            }
            Err(_) => self.redact(&String::from_utf8_lossy(bytes)),
        }
    }

    pub(super) async fn probe(&self, kind: ProbeKind) -> Result<ProbeResult, ProviderError> {
        let url = if kind == ProbeKind::Models {
            self.models_endpoint.clone()
        } else {
            self.endpoint.clone()
        };
        let mut result = ProbeResult {
            connected: false,
            message: String::new(),
            kind,
            request_url: Some(self.redact(url.as_str())),
            method: Some(if kind == ProbeKind::Models {
                "GET"
            } else {
                "POST"
            }),
            status_code: None,
            response_body: None,
            body_truncated: false,
            error_code: None,
            model_available: None,
            models: vec![],
        };
        let schema = json!({"type":"object","properties":{"ok":{"type":"boolean"}},"required":["ok"],"additionalProperties":false});
        let body = if kind == ProbeKind::Models {
            Ok(None)
        } else {
            self.body(
                if kind == ProbeKind::Structured {
                    "Return JSON with only ok: true."
                } else {
                    "Reply OK."
                },
                true,
                (kind == ProbeKind::Structured).then_some(StructuredRequest {
                    system_prompt: "Connectivity test only. Return JSON with a boolean ok field.",
                    prompt: "Return JSON with only ok: true.",
                    schema: &schema,
                }),
            )
            .map(Some)
        };
        let response = match body {
            Ok(body) => self.send(url, body).await,
            Err(error) => Err(error),
        };
        match response {
            Err(error) => {
                result.message = error.to_string();
                result.error_code = Some(
                    match error {
                        ProviderError::Timeout => "PROVIDER_TIMEOUT",
                        ProviderError::StructuredUnsupported => "STRUCTURED_OUTPUT_UNSUPPORTED",
                        _ => "PROVIDER_CONNECTION",
                    }
                    .into(),
                );
            }
            Ok(response) => {
                result.status_code = Some(response.status);
                let parsed: Value = serde_json::from_slice(&response.bytes).unwrap_or_default();
                if let Some(error) = &response.read_error {
                    result.message =
                        format!("HTTP response body could not be read completely: {error}");
                    result.error_code = Some("PROVIDER_RESPONSE_READ".into());
                } else if !(200..300).contains(&response.status) {
                    result.message = http_error(response.status, &response.bytes).to_string();
                    result.error_code = Some("PROVIDER_HTTP_ERROR".into());
                } else if response.truncated {
                    result.message = "Provider response exceeded the maximum size.".into();
                    result.error_code = Some("INVALID_RESPONSE".into());
                } else if kind == ProbeKind::Models {
                    if let Some(data) =
                        parsed.get("data").and_then(Value::as_array).filter(|data| {
                            data.iter()
                                .all(|v| v.get("id").and_then(Value::as_str).is_some())
                        })
                    {
                        let listed = data
                            .iter()
                            .any(|v| v["id"].as_str() == Some(self.model.as_str()));
                        result.model_available = if !listed
                            && parsed.get("has_more").and_then(Value::as_bool) == Some(true)
                        {
                            None
                        } else {
                            Some(listed)
                        };
                        result.models = data
                            .iter()
                            .take(512)
                            .filter_map(|v| v["id"].as_str())
                            .map(|s| self.redact(s))
                            .collect();
                        result.connected = true;
                        result.message = if listed { "Model catalog reachable; configured model is listed. This does not prove generation or endpoint support." } else { "Model catalog reachable; configured model was not found in this page. This does not prove the model is unavailable." }.into();
                    } else {
                        result.message = "Provider returned an invalid model catalog.".into();
                        result.error_code = Some("INVALID_RESPONSE".into());
                    }
                } else {
                    match self.decode(&parsed) {
                        Ok((text, usage)) => {
                            let valid = kind != ProbeKind::Structured
                                || serde_json::from_str::<Value>(unfence(&text))
                                    .ok()
                                    .is_some_and(|v| {
                                        v.as_object().is_some_and(|o| {
                                            o.len() == 1
                                                && o.get("ok").is_some_and(Value::is_boolean)
                                        })
                                    });
                            result.connected = valid;
                            result.message = if valid { "The configured model accepted the test. Engineering information remains unverified." } else { "Structured probe did not satisfy the test JSON schema." }.into();
                            if !valid {
                                result.error_code = Some("INVALID_STRUCTURED_RESPONSE".into());
                            }
                            if let Ok(mut state) = self.telemetry.lock() {
                                *state = Some(UsageTelemetry {
                                    model: self.redact(&self.model),
                                    request_status: if valid { "SUCCEEDED" } else { "FAILED" },
                                    usage,
                                });
                            }
                        }
                        Err(_) => {
                            result.message = if parsed.get("status").and_then(Value::as_str)==Some("incomplete") { "Response is incomplete. Review the body and output/reasoning token budget before retrying." } else { "Provider returned no completed text response. Review refusal, response format and model endpoint support." }.into();
                            result.error_code = Some("INVALID_RESPONSE".into());
                        }
                    }
                }
                if !result.connected {
                    let mut safe = self.diagnostic_body(&response.bytes);
                    result.body_truncated = response.truncated || safe.len() > 16_384;
                    let mut end = safe.len().min(16_384);
                    while !safe.is_char_boundary(end) {
                        end -= 1;
                    }
                    safe.truncate(end);
                    result.response_body = Some(safe);
                }
            }
        }
        if !result.connected
            && kind != ProbeKind::Models
            && let Ok(mut state) = self.telemetry.lock()
        {
            *state = Some(UsageTelemetry {
                model: self.redact(&self.model),
                request_status: "FAILED",
                usage: None,
            });
        }
        Ok(result)
    }
}
