# PCB Architect AI
## How to Create and Configure an OpenAI API Key

Version 0.1.0 | Prepared 8 November 2026 | Creator: M. L. Ruberu

Official public documentation checked on 8 November 2026. Authenticated OpenAI Platform pages were not available for screenshot capture. The account steps below are written instructions, not fabricated screenshots; labels/permissions can vary by account. Application screenshots are new current-frontend captures with no real key.

## Contents

1. What an API key does
2. Sign in and choose the correct project
3. Billing and cost awareness
4. Create a secret key
5. Configure PCB Architect AI
6. Usage monitoring and budgets
7. Troubleshooting
8. Security checklist and sources

## What an API key does

An API key authorizes software to make requests to your OpenAI project. Treat it like a password. PCB Architect AI sends requests to the configured provider on your behalf. API usage may incur charges. A ChatGPT subscription and OpenAI API billing are separate products; do not assume Plus or Pro supplies API credits. Check your actual API account and current terms.

## Sign in and choose the correct project

1. Open https://platform.openai.com/ in your browser and sign in or create an account.
2. Complete the required account/organization setup.
3. Select the organization and project intended for PCB Architect AI. Use a dedicated project to separate usage and access from unrelated work.
4. If you do not see billing or key controls, check your role or ask the organization's administrator. Do not use someone else's key.

The official quickstart links to the dashboard's API-key controls. Direct key management: https://platform.openai.com/api-keys . Access may redirect to a project-specific settings page. No authenticated OpenAI dashboard screenshot is included because no authorized account session was available.

## Billing and cost awareness

Open the Platform settings and locate your organization's billing overview: https://platform.openai.com/settings/organization/billing/overview . Add/configure payment or prepaid credit only after reviewing current terms and costs. Available billing options depend on the account. Verify available credit/usage limits before testing the provider. Do not assume an API key alone provides quota, or that requests are free.

Read official pricing instead of relying on fixed prices in a PDF: https://developers.openai.com/api/docs/pricing . Billing depends on the selected model and token categories, including input/output and any supported caching or additional services. This guide deliberately does not invent model prices.

## Create a secret key

1. In the correct project, open API keys and choose the current create-secret-key action.
2. Give the key a clear name, such as PCB Architect AI on my laptop.
3. Select appropriate restricted permissions where available. The application's existing adapter needs access to the configured Chat Completions endpoint; do not grant unrelated organization administration privileges.
4. Create the key and securely copy the displayed secret. Store it in a trusted password manager or paste directly into the application's masked field. Follow the dashboard's instructions; do not expect to retrieve a secret later.
5. Never paste it into source code, GitHub, chat, a document, an email or a screenshot.

Keys, service accounts and project roles are described in official documentation: https://developers.openai.com/api/docs/guides/api-keys . Project-specific key availability and permission options depend on your role.

## Configure PCB Architect AI

![AI Provider Settings](../Screenshots/ai-settings.png)
Figure 1. Current settings workspace; no real API key is displayed.

1. Open PCB Architect AI and choose Settings → AI Provider Settings (or Configure AI provider in the desktop welcome).
2. Select OpenAI. The application does not silently switch providers.
3. Set the OpenAI API base URL to https://api.openai.com/v1 unless current official documentation requires another supported endpoint.
4. Enter the exact model ID available to your account. This application currently uses non-streaming Chat Completions with structured-output modes and a small max_tokens connection probe. Choose a compatible model/endpoint; do not assume every model supports the existing adapter. A model needing different request fields is not fixed by renaming it.
5. Paste your secret in the password-masked API-key field. Do not take a screenshot of the key.
6. Save settings. The field is cleared after submission and the API never returns the secret. Re-enter the key when replacing settings.
7. Explicitly choose Test connection. It sends a small completion to the saved model and **may incur charges**; product requirements are not sent by the connectivity probe. Installation and onboarding do not automatically run this request.
8. After success, create or open a project and start the requirements workflow. A connection success proves connectivity for that session, not engineering accuracy.

Desktop settings/credentials are stored in the OS credential store. Unlock your login keychain/Secret Service if saving fails; there is no plaintext fallback. The web/standalone UI stores credentials in backend memory for the running session, unless an operator uses managed startup secrets. Keys are never stored in browser localStorage. Use Remove saved provider to clear stored credentials; changing provider/host requires explicit replacement. Never enter a key into an untrusted hosted instance.

## Usage monitoring and budgets

Review https://platform.openai.com/usage and the organization's/project's current limits and billing controls. Enable available alerts and set a budget appropriate to your own use. Do not assume a notification threshold is a guaranteed hard spending cutoff; read the current dashboard description. Watch actual usage and revoke a key if unexpected requests appear.

Choose a compatible model that fits the task and your budget. Avoid repeatedly regenerating identical inputs without reviewing the prior result. The application reports provider token telemetry when available but does not calculate or guarantee billing amounts. Official rate limits and usage tiers can differ by organization/project/model: https://developers.openai.com/api/docs/guides/rate-limits .

## Troubleshooting

| Problem | Action |
| --- | --- |
| Invalid API key / 401 | Check the current project, key, endpoint and permissions. Replace a revoked/incorrect key; do not expose it in a support ticket. |
| Insufficient quota / billing-related 429 | Check credits, billing setup and organization usage limits. Waiting/retrying does not add credit. |
| Rate limit / 429 | Reduce request frequency and use appropriate backoff; check model/project limits. Distinguish rate limiting from quota errors. |
| Unsupported model or request field | Verify the exact model ID and Chat Completions/structured-output/probe compatibility. The adapter does not support every API/model. |
| Network error | Check connectivity, DNS, proxy/firewall policy and the API base URL. Never disable TLS verification. |
| Timeout / provider unavailable | Retry only after reviewing the status and possible billing impact; avoid repeated concurrent generation. |
| Credential store locked | Unlock the OS credential store and retry Save. Use manual engineering while AI is unavailable. |
| Settings lost after server restart | Standalone/hosted UI credentials are session-only; re-enter them or ask the operator about a managed startup secret. Desktop uses OS storage. |

Official error reference: https://developers.openai.com/api/docs/guides/error-codes . Application messages intentionally omit provider response bodies that could expose secrets; use error category, time and model when asking for help.

## Security checklist

Never publish keys on GitHub, include them in screenshots, bundle them into a web app or share them between users. Use separate appropriately restricted project keys, remove unused keys and monitor usage. If a key is compromised, revoke/rotate it immediately in the OpenAI dashboard, replace it in the app, and review usage/billing. Removing it from the latest Git commit is insufficient if it remains in history. Keep keys out of logs, exported reports, screenshots and public QA evidence. Do not supply a shared organization key to a public multi-user instance without a reviewed account/authorization architecture.

## Official sources

- Platform sign-in: https://platform.openai.com/
- API key management: https://platform.openai.com/api-keys
- Quickstart: https://developers.openai.com/api/docs/quickstart
- Keys/service accounts: https://developers.openai.com/api/docs/guides/api-keys
- Pricing: https://developers.openai.com/api/docs/pricing
- Rate limits: https://developers.openai.com/api/docs/guides/rate-limits
- Error codes: https://developers.openai.com/api/docs/guides/error-codes

No real key or authenticated account screenshot appears in this guide. No paid provider test was performed during release preparation.
