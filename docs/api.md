# HTTP API — foundation and Milestone 2

Base: `http://127.0.0.1:3030/api`. Send `X-PCB-Client: desktop-v1` except for health. Bodies use `Content-Type: application/json`. Provider credentials never appear in responses. Paths/methods and invalid JSON return structured errors. Browser clients must use one of the origins declared in `ALLOWED_ORIGINS`; other origins are rejected. The server requires a loopback Host header.

| Method | Path | Behavior |
| --- | --- | --- |
| GET | `/health` | `200 {"status":"ok","milestone":1}`; liveness only |
| POST | `/projects` | Validate and persist a project; return `201` |
| GET | `/projects` | Latest 100 projects, descending creation time |
| GET | `/projects/{uuid}` | Fetch project; `404` if absent, `400` for invalid UUID |
| GET | `/ai/providers` | Provider identifiers and adapter availability |
| GET | `/ai/config` | Non-secret settings, `configured`, `has_api_key`, persistence notice |
| PUT | `/ai/config` | Replace session settings and write-only key; return redacted config |
| POST | `/ai/test` | Make a small completion with the current provider; no project data sent |

Create a project:

```sh
curl http://127.0.0.1:3030/api/projects \
  -H 'X-PCB-Client: desktop-v1' \
  -H 'Content-Type: application/json' \
  -d '{"name":"Field monitor","description":"Initial requirements","natural_language_requirements":"A battery-powered monitor with USB connectivity."}'
```

The response includes `id`, the three input fields, and `verification_state: "UNVERIFIED"`. Name and requirements are trimmed and required, with limits of 120 and 30,000 characters respectively. Description is required as a string but may be empty (maximum 4,000 characters). Unknown JSON fields are rejected. The project identity API still has no update/delete endpoint. Milestone 2 adds separate requirement create/edit/review/delete/baseline endpoints; selection and engineering verification remain future work. See [requirement API](milestone-2.md#http-api).

Configure a local compatible endpoint (example only; model must exist on your service):

```json
{
  "config": {
    "provider": "OLLAMA",
    "base_url": "http://127.0.0.1:11434/v1",
    "model": "your-installed-model"
  },
  "api_key": ""
}
```

`config.structured_output` is optional and defaults to `JSON_SCHEMA`; `JSON_OBJECT` and `UNSUPPORTED` are explicit alternatives for requirement extraction. Connection probes are unaffected.

`api_key` is a required write-only string: empty clears the existing credential; omission is an error. It is never implicitly reused when changing URLs/providers. OpenAI/OpenRouter require a nonempty key. Other compatible services may reject an empty key during testing. A valid update is not a connection test. Both malformed and unsupported updates leave the current configuration unchanged. Saved settings live in memory; restart reads environment/TOML again.

Config response:

```json
{
  "configured": true,
  "config": {"provider":"OLLAMA","base_url":"http://127.0.0.1:11434/v1","model":"your-installed-model"},
  "has_api_key": false,
  "persistence": "session; restart restores PCB_CONFIG and PCB_AI_API_KEY"
}
```

Before configuration, `configured` and `has_api_key` are false and `config` is null. Provider identifiers: `OPENAI`, `ANTHROPIC`, `GOOGLE_GEMINI`, `OPENROUTER`, `OLLAMA`, `OPENAI_COMPATIBLE`, `CUSTOM`.

`POST /api/ai/test` accepts `{"kind":"MODELS"}`, `{"kind":"TEXT"}` or `{"kind":"STRUCTURED"}`. Empty body/`{}` remains a plain-text probe for older clients. MODELS sends GET to the saved base URL plus `/models`; the other kinds POST to the explicitly selected protocol endpoint. See [complete diagnostic contract](provider-protocols.md).

Upstream and semantic probe failures return HTTP 200 **from the application API** with `connected:false`, the actual upstream `status_code` (or null for no HTTP response), `method`, `request_url`, `response_body`, `body_truncated`, and `error_code`. This preserves upstream HTTP bodies in the settings UI without changing generic engineering error responses. Credential echoes are redacted; error bodies are capped at 16 KiB. Application errors such as unconfigured provider, malformed probe options and concurrent tests still use the local error envelope; a simultaneous probe receives `429 TEST_IN_PROGRESS`. Test results refer to the saved configuration snapshot at request start.

```json
{"error":{"code":"PROVIDER_NOT_CONFIGURED","message":"Configure an AI provider first"}}
```

| Status | Representative codes |
| --- | --- |
| 400 | `INVALID_REQUEST`, `INVALID_PROVIDER_CONFIG`, `INVALID_JSON` |
| 403 | `LOCAL_ONLY`, `ORIGIN_REJECTED`, `CLIENT_HEADER_REQUIRED` |
| 404 | `PROJECT_NOT_FOUND`, `NOT_FOUND` |
| 405 | `METHOD_NOT_ALLOWED` |
| 409 | `PROVIDER_NOT_CONFIGURED` |
| 413 / 415 / 422 | `INVALID_JSON` (size / content type / schema) |
| 429 | `TEST_IN_PROGRESS` |
| 500 | `DATABASE_ERROR` |
| 502 | `PROVIDER_AUTHENTICATION`, `PROVIDER_ERROR` |
| 503 | `PROVIDER_RATE_LIMITED` |
| 504 | `PROVIDER_TIMEOUT` |

There is no general completion endpoint: project creation never calls AI or makes an engineering decision. The dedicated Milestone 2 requirement analysis endpoint uses structured output and creates unapproved, unverified drafts. See [complete requirements contract](milestone-2.md#http-api).

## Milestone 3

The research session, source, evidence and reference architecture routes are documented with request/review contracts in [Milestone 3 API reference](milestone-3.md#apis). Research starts asynchronously with 202; retrieval/AI failures retain partial results. No research endpoint selects a winning design or changes verification status.


## Milestone 4 APIs

System architecture candidates use `/api/projects/{id}/system-architectures`; existing `/architectures` continues to mean Milestone 3 references. Comparisons, risk review, ratings, evaluation, AI and explicit selection contracts are documented in [Milestone 4 API reference](milestone-4.md#apis).


## Milestone 5 APIs

Functional blocks, logical dependencies, interfaces, allocation/issue review, validation and explicit functional baseline contracts are documented in the [Milestone 5 API table](milestone-5.md#apis). They consume the existing current M4 selection and never change its approval or system verification.
