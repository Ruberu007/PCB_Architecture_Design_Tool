# QA3 Security Review (non-destructive)

Dummy credential used for negative tests: `qa3-dummy-credential-NOT-A-SECRET-9X3` (not a real key). No real key was introduced or stored; the application's configured provider for the user's environment was never touched (all tests ran against separate QA3 processes and disposable DBs).

| Check | Method | Result |
|---|---|---|
| API key backend-only / write-only | PUT config then GET config / response bodies (QA3-AI-13, -14) | PASS — only `has_api_key` returned |
| Key absent from every API response | 100 % of live requests scanned (`any_response_contained_dummy_key: false`) | PASS |
| Provider echoing the key | mock returns key in structured output/summary (QA3-SEC-08) | PASS — 502, not stored |
| Key absent from frontend bundle | grep production `dist/` for dummy key, `sk-…`, `Bearer`, `api_key":"…`, `PCB_AI_API_KEY` | PASS — 0 matches |
| Key absent from logs | all QA3 server logs + mock log (mock records header presence only) | PASS — 0 occurrences |
| Key absent from browser storage/DOM | AI Settings save of dummy key in Chromium; localStorage, sessionStorage, outerHTML; password field cleared | PASS |
| Key absent from screenshots | AI settings captured after save show empty password field | PASS |
| Key absent from exports | package ZIP/PDF/CSV scanned | PASS |
| Empty key clears credential | QA3-AI-25 | PASS |
| Upstream error detail not leaked | model/500 errors containing internal URLs/details (QA3-AI-20/21) | PASS |
| Browser-origin protection | missing `X-PCB-Client` 403; foreign Origin 403; non-loopback Host rejected (QA3-SEC-02..04) | PASS |
| SSRF | loopback/HTTP source URL rejected (QA3-SEC-05); repository test for redirects/unsafe URLs passes | PASS |
| Project isolation | unknown/other project ID → 4xx (QA3-SEC-01); repository isolation tests pass | PASS |
| Input validation | unknown fields (e.g. injected `review_status`) rejected 4xx; empty names 400; invalid UUID 400 | PASS |
| Markup handling | `<script>` title stored verbatim as data (QA3-SEC-06); React renders text (no page errors in audit) | PASS (rendering not separately asserted for this record) |
| External source content | documents treated as untrusted data; extraction prompt states untrusted DATA (mock log `system_prompt_untrusted_notice`) | PASS |

Not performed: authenticated multi-user tests (the app is single-user local, actor `LOCAL_UNAUTHENTICATED`), fuzzing, DoS/load tests (out of scope / destructive).
