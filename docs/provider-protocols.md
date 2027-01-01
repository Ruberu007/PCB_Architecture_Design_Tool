# OpenAI-compatible protocols and connection diagnostics

Updated 11 November 2026. Provider-neutral engineering consumers still use `AiProvider`; calculations, baselines, domain validation and UNVERIFIED results are unchanged.

## Why a model list can succeed while generation returns 404

The old adapter always used `POST <base>/chat/completions`, even for Responses-only models, and used a legacy `max_tokens:8` probe. It did not duplicate `/v1` for a correctly configured `https://api.openai.com/v1` base. It discarded upstream bodies, so the UI could not distinguish model access from endpoint incompatibility. A model listed by GET `/models` does not establish support for Chat Completions.

OpenAI's model documentation lists `gpt-5.5-pro` for Responses API requests; some requests can take minutes. The integration now supports that endpoint explicitly. No live account request was made during this fix, so the exact private account's original error body is not asserted.

## Configuration

```json
{
  "provider": "OPENAI_COMPATIBLE",
  "base_url": "https://api.openai.com/v1",
  "model": "gpt-5.5-pro",
  "api_mode": "RESPONSES",
  "structured_output": "JSON_SCHEMA",
  "request_timeout_seconds": 180,
  "test_max_output_tokens": 4096
}
```

Enter the key only in the password field or the existing backend secret mechanism. It is write-only and never belongs in source, URLs or logs. The stored key is kept when the provider and address stay the same (`keep_api_key`). A new provider or address always needs the key again.

`RESPONSES` appends `/responses`; `CHAT_COMPLETIONS` appends `/chat/completions`. GET model listing appends `/models` to the same supplied root. No version, vendor prefix, model choice, retry or fallback is inserted. Custom prefixes such as `/gateway/api/v2` and escaped path segments are retained. A trailing separator does not duplicate the endpoint. Supply an API root, not a full endpoint. Existing HTTPS/loopback rules and rejection of URL credentials/query/fragment remain.

New OpenAI and OpenAI-compatible configurations in the UI choose Responses; other providers choose Chat Completions. Anthropic and Google Gemini always use Chat Completions at their official OpenAI-compatible addresses. Existing saved configurations without `api_mode` retain Chat Completions for compatibility: explicitly select Responses for a Responses-only model, re-enter the key, and save. OpenRouter/Ollama can continue using their compatible Chat endpoint; no native `/api/chat` or provider-specific route is invented.

Responses uses `input`/`instructions`; structured requests use `text.format` with the supplied schema. Chat uses `messages` and `response_format`. Decoding reads Responses `output[].content[].type=output_text`, skips reasoning/tool/refusal entries, and maps input/output token usage into existing telemetry. Empty, oversized, refused or incomplete output does not become an engineering PASS. Existing business-result credential-echo checks and downstream schema/domain validation remain.

## Testing sequence

1. **List models** saves the form, then calls GET `/models` and offers the names in the model field. It does not mark the model as connected. Display is capped at 512 IDs; absence in one page is not definitive unavailability.
2. **Save and test connection** saves the form, then asks for a plain-text answer.
3. If that works, the same button sends a tiny closed schema with one boolean field and checks the returned JSON, because every stage needs structured answers. This is a second small generation call.
4. If a test fails, **Technical details** shows the URL, method, upstream status and response body.

Generation tests may incur charges. Responses probes cap output/reasoning tokens (default 4096, range 16–32768); reasoning can consume the entire budget without visible text. An incomplete response shows HTTP 200 with `connected:false` and its body/reason. Review budget and cost before retrying. Legacy chat probes omit both competing token-limit parameters for compatibility. Timeouts are bounded (5–600 seconds); the frontend waits longer than the provider limit. No background polling/streaming is added.

## Diagnostic API

`POST /api/ai/test` takes, for example, `{"kind":"TEXT"}`; `kind` is one of `MODELS`, `TEXT`, or `STRUCTURED`. Omitted body/empty object defaults to TEXT. Upstream failures are diagnostic results, not a replacement for local authentication or engineering errors:

```json
{
  "connected": false,
  "kind": "TEXT",
  "message": "Provider rejected the configured model. Check model availability and access.",
  "method": "POST",
  "request_url": "https://api.openai.com/v1/responses",
  "status_code": 404,
  "response_body": "{\"error\":{\"message\":\"Provider explanation; [REDACTED]\"}}",
  "body_truncated": false,
  "error_code": "PROVIDER_HTTP_ERROR",
  "model_available": null,
  "models": []
}
```

The application API returns 200 for a completed diagnostic report; `status_code` is the **upstream** status. Network/configuration capability failures have null upstream status but retain the request URL. The saved key is redacted, including ASCII Unicode-escaped echoes; response content is displayed as text, never HTML. Bodies are bounded, not logged, not persisted in SQLite/telemetry and not attached to ordinary engineering errors. Redirect following remains disabled. Existing desktop bearer-session and Host/Origin/client-header checks apply.

## References

- https://developers.openai.com/api/docs/models/gpt-5.5-pro
- https://developers.openai.com/api/reference/resources/responses/methods/create
- https://developers.openai.com/api/reference/resources/models/methods/list

## Missing authentication after saving settings

An upstream 401 body saying "Missing bearer or basic authentication in header" indicates missing authentication, rather than proving that a supplied key was rejected. Previously, an empty key could be saved with OPENAI_COMPATIBLE even when targeting api.openai.com; explicit saves replace credentials and do not retain a previous key. The adapter intentionally omits Authorization for keyless compatible servers.

The official api.openai.com host now requires a nonblank key regardless of provider label. Rejected updates leave saved credentials intact. The backend rejects a blank key for this host. Other generic compatible servers may still be keyless. Regression tests assert Bearer headers on model, plain-text and structured probes for both protocols.

For an already installed build, enter the key again in the password field, then select **Save and test connection**. No credential is returned in diagnostics. If the same error persists despite a saved key, investigate any proxy that could strip Authorization; do not publish keys or raw authenticated headers.

Desktop restoration also treats invalid or obsolete saved AI settings as recoverable. It leaves OS credentials untouched, logs a generic repair message without saved values, and opens the app with AI unconfigured so projects and Settings remain accessible. Valid credentials still restore normally.

## Requirements extraction rejection diagnostics

Requirements extraction reports safe failure stages: incomplete/refused provider output, invalid JSON, schema field paths, or a specific numbered requirement that failed domain/provenance validation. Paths contain only checked-in schema names and indices, never provider-controlled field names or values. Rejected batches remain atomic: no analysis or requirements are persisted. Logs contain the same safe reason, not the generated response or key.

The source-quantity guard understands well-formed English thousands groups (1,000), common metric spelling aliases, percent RH, and explicit written counts/intervals such as one measurement and every second. Stored source excerpts remain verbatim. Values and unit dimensions must still match the source; inferred quantities, wrong values and unrelated physical counts remain rejected. Prompt version requirements-v3-source-formats documents exact range/dimension target encoding and changes the extraction cache key.
