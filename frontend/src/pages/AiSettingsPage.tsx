import { useEffect, useState, type FormEvent } from 'react';
import { Save, PlugZap, RefreshCw, KeyRound, ShieldCheck } from 'lucide-react';
import { ApiError } from '../api/client';
import { aiApi } from '../api/ai';
import type { UsageTelemetry, ProbeKind, ApiMode } from '../types/ai';
import { useAi } from '../hooks/ai-context';
import { useWorkspace } from '../hooks/workspace-context';
import { runtime } from '../config';
import {
  providerNames,
  type ConfigView,
  type ProviderConfig,
  type ProviderInfo,
  type ProviderKind,
} from '../types/ai';
import { Panel } from '../components/common/Panel';
import { Button } from '../components/common/Button';
import { StatusBadge } from '../components/common/StatusBadge';
const architectureProviders: ProviderInfo[] = Object.keys(providerNames).map((provider) => ({
  provider: provider as ProviderKind,
  available: ['OPENAI', 'OPENROUTER', 'OLLAMA', 'OPENAI_COMPATIBLE'].includes(provider),
}));
export function AiSettingsPage() {
  const ai = useAi();
  const [usage, setUsage] = useState<UsageTelemetry | null>(null);
  const [usageError, setUsageError] = useState('');
  const refreshUsage = () => {
    if (!runtime.demoMode)
      void aiApi
        .usage()
        .then(setUsage)
        .catch((e: unknown) =>
          setUsageError(e instanceof Error ? e.message : 'Telemetry unavailable'),
        );
  };
  useEffect(() => {
    if (runtime.demoMode) return;
    let active = true;
    void aiApi
      .usage()
      .then((value) => {
        if (active) setUsage(value);
      })
      .catch(() => {
        if (active) setUsageError('Telemetry unavailable');
      });
    return () => {
      active = false;
    };
  }, [ai.busy]);
  return (
    <>
      <div className="settings-layout">
        <Panel
          title="Provider configuration"
          description="Reuse the existing backend provider abstraction. Credentials are write-only."
          actions={<StatusBadge status={ai.connection} />}
        >
          {runtime.demoMode && (
            <div className="demo-banner">
              <strong>FRONTEND PREVIEW</strong>
              <span>
                AI configuration and testing are disabled. No fake connection result is returned.
              </span>
            </div>
          )}
          {ai.error && (
            <div className="error-banner" role="alert">
              <span>{ai.error}</span>
              <Button size="small" onClick={() => void ai.refresh()}>
                <RefreshCw size={13} />
                Retry
              </Button>
            </div>
          )}
          {ai.loading ? (
            <p role="status" className="muted">
              Loading saved provider settings…
            </p>
          ) : (
            <ProviderForm
              key={JSON.stringify(ai.config?.config || null)}
              saved={ai.config}
              providers={runtime.demoMode ? architectureProviders : ai.providers}
            />
          )}
        </Panel>
        <div>
          <Panel
            title="Latest provider request"
            actions={
              <Button onClick={refreshUsage} disabled={runtime.demoMode}>
                Refresh usage
              </Button>
            }
          >
            {usageError && <p role="alert">{usageError}</p>}
            <dl className="detail-dl">
              <div>
                <dt>Model</dt>
                <dd className="mono">{usage?.model || 'NOT_AVAILABLE'}</dd>
              </div>
              <div>
                <dt>Request status</dt>
                <dd>{usage?.request_status || 'NOT_AVAILABLE'}</dd>
              </div>
              <div>
                <dt>Input tokens</dt>
                <dd>{usage?.usage?.prompt_tokens ?? 'NOT_AVAILABLE'}</dd>
              </div>
              <div>
                <dt>Output tokens</dt>
                <dd>{usage?.usage?.completion_tokens ?? 'NOT_AVAILABLE'}</dd>
              </div>
              <div>
                <dt>Total tokens</dt>
                <dd>{usage?.usage?.total_tokens ?? 'NOT_AVAILABLE'}</dd>
              </div>
            </dl>
            <p className="muted">
              Latest request in this provider session; concurrent requests may finish out of order.
              Token counts are provider-reported. Cost and billing charges are not calculated.
            </p>
          </Panel>
          <Panel title="Credential handling" actions={<KeyRound size={17} />}>
            <ul className="guidance-list">
              <li>API keys are password-masked and write-only.</li>
              <li>Keys are not returned by the backend.</li>
              <li>No key is stored in browser storage.</li>
              <li>
                Re-enter the key whenever saving. Use Remove saved provider to remove credentials.
              </li>
              <li>
                {window.__PCB_DESKTOP__
                  ? 'Desktop settings and credentials use your OS credential store; unlock it before restarting.'
                  : 'Provider settings remain in backend memory for this session.'}
              </li>
            </ul>
          </Panel>
          <Button
            disabled={runtime.demoMode || ai.busy || ai.loading}
            onClick={() => {
              if (
                window.confirm(
                  'Remove this instance’s saved provider settings and API key? Projects are kept.',
                )
              ) {
                void aiApi
                  .remove()
                  .then(() => ai.refresh())
                  .catch(() =>
                    setUsageError(
                      'Could not remove credentials. Unlock your credential store and retry.',
                    ),
                  );
              }
            }}
          >
            Remove saved provider
          </Button>
          <Panel title="Provider compatibility" className="mt-4">
            <p className="muted">
              OpenAI, OpenRouter, Ollama and custom OpenAI-compatible endpoints can use the selected
              Responses or Chat Completions protocol. Your API base path is preserved; the app never
              inserts /v1 or provider-specific path segments.
            </p>
            <p className="muted">
              Anthropic, Google Gemini and custom native adapters are recognized but not
              implemented. Their options are unavailable.
            </p>
          </Panel>
          <Panel title="Connection tests" className="mt-4" actions={<ShieldCheck size={17} />}>
            <p className="muted">
              List models uses GET /models without generating text. Plain-text and structured tests
              send only test prompts and may incur charges, including reasoning tokens. Product
              requirements are not sent.
            </p>
            <p className="muted">
              Connection success does not verify engineering output. The top-bar indicator reflects
              only a successful test in this session.
            </p>
          </Panel>
        </div>
      </div>
    </>
  );
}
function ProviderForm({
  saved,
  providers,
}: {
  saved: ConfigView | null;
  providers: ProviderInfo[];
}) {
  const ai = useAi();
  const { notify } = useWorkspace();
  const [config, setConfig] = useState<ProviderConfig>(
    saved?.config || {
      provider: 'OPENAI_COMPATIBLE',
      base_url: '',
      model: '',
      api_mode: 'RESPONSES',
      request_timeout_seconds: 180,
      test_max_output_tokens: 4096,
    },
  );
  const [key, setKey] = useState('');
  const [error, setError] = useState('');
  const changed =
    !saved?.config || JSON.stringify(config) !== JSON.stringify(saved.config) || key !== '';
  async function save(event: FormEvent) {
    event.preventDefault();
    let openAiHost = false;
    try {
      openAiHost = new URL(config.base_url).hostname === 'api.openai.com';
    } catch {
      // The backend validates malformed URLs.
    }
    if ((openAiHost || ['OPENAI', 'OPENROUTER'].includes(config.provider)) && !key.trim()) {
      setError('Re-enter the API key before saving. A blank field replaces the saved key.');
      return;
    }
    const submittedKey = key;
    setKey('');
    setError('');
    try {
      await ai.save(config, submittedKey);
      notify(
        window.__PCB_DESKTOP__
          ? 'AI settings saved in the OS credential store. Test the connection when ready; charges may apply.'
          : 'AI settings saved for this backend session. Test the connection next.',
      );
    } catch (cause) {
      setError(
        cause instanceof ApiError
          ? `${cause.message} (${cause.code})`
          : cause instanceof Error
            ? cause.message
            : 'Configuration error.',
      );
    }
  }
  async function test(kind: ProbeKind = 'TEXT') {
    setError('');
    try {
      notify(await ai.test(kind));
    } catch (cause) {
      setError(
        cause instanceof ApiError
          ? `${cause.message} (${cause.code})`
          : cause instanceof Error
            ? cause.message
            : 'Connection test failed.',
      );
    }
  }
  return (
    <form onSubmit={save} className="form-grid">
      <fieldset disabled={runtime.demoMode || ai.busy || !providers.length} className="form-grid">
        <label className="form-field">
          Provider
          <select
            value={config.provider}
            onChange={(e) => {
              setConfig({
                provider: e.target.value as ProviderKind,
                base_url: '',
                model: '',
                api_mode: ['OPENROUTER', 'OLLAMA'].includes(e.target.value)
                  ? 'CHAT_COMPLETIONS'
                  : 'RESPONSES',
                request_timeout_seconds: 180,
                test_max_output_tokens: 4096,
              });
              setKey('');
            }}
          >
            {providers.map((p) => (
              <option key={p.provider} value={p.provider} disabled={!p.available}>
                {providerNames[p.provider]}
                {!p.available ? ' — adapter planned' : ''}
              </option>
            ))}
          </select>
        </label>
        <label className="form-field">
          API base URL
          <input
            required
            type="url"
            value={config.base_url}
            onChange={(e) => setConfig({ ...config, base_url: e.target.value })}
            placeholder="Full HTTPS API root, including /v1 if required"
          />
          <small>Remote providers require HTTPS. Local providers can use loopback HTTP.</small>
        </label>
        <label className="form-field">
          Model name
          <input
            required
            maxLength={256}
            value={config.model}
            onChange={(e) => setConfig({ ...config, model: e.target.value })}
            placeholder="Exact model identifier supplied by your provider"
          />
        </label>
        <label className="form-field">
          API protocol
          <select
            value={config.api_mode || 'CHAT_COMPLETIONS'}
            onChange={(e) => setConfig({ ...config, api_mode: e.target.value as ApiMode })}
          >
            <option value="RESPONSES">Responses — POST /responses</option>
            <option value="CHAT_COMPLETIONS">Chat Completions — POST /chat/completions</option>
          </select>
          <small>
            Select the protocol supported by your model and provider. GPT-5.5 Pro uses Responses.
            Existing settings keep Chat Completions until changed. No automatic fallback requests.
          </small>
        </label>
        <label className="form-field">
          Request timeout (seconds)
          <input
            type="number"
            min={5}
            max={600}
            required
            value={config.request_timeout_seconds ?? 180}
            onChange={(e) =>
              setConfig({ ...config, request_timeout_seconds: Number(e.target.value) })
            }
          />
          <small>
            Reasoning models may take several minutes. A timeout does not prove that a model is
            unavailable.
          </small>
        </label>
        <label className="form-field">
          Responses test output token limit
          <input
            type="number"
            min={16}
            max={32768}
            required
            value={config.test_max_output_tokens ?? 4096}
            onChange={(e) =>
              setConfig({ ...config, test_max_output_tokens: Number(e.target.value) })
            }
          />
          <small>
            Includes reasoning tokens. Applies to Responses probes; legacy chat probes send no
            token-limit parameter. Generation tests may incur charges.
          </small>
        </label>
        <label className="form-field">
          Structured extraction output
          <select
            value={config.structured_output || 'JSON_SCHEMA'}
            onChange={(e) =>
              setConfig({
                ...config,
                structured_output: e.target.value as ProviderConfig['structured_output'],
              })
            }
          >
            <option value="JSON_SCHEMA">Strict JSON schema (preferred)</option>
            <option value="JSON_OBJECT">JSON object (for providers without schema support)</option>
            <option value="UNSUPPORTED">Unavailable</option>
          </select>
          <small>
            Use the strongest mode supported by your endpoint. Both modes are validated by the
            backend; unsupported responses fail without saving.
          </small>
        </label>
        <div className="form-field">
          <label htmlFor="provider-api-key">API key</label>
          <input
            id="provider-api-key"
            type="password"
            autoComplete="off"
            maxLength={4096}
            value={key}
            onChange={(e) => setKey(e.target.value)}
            aria-describedby="credential-help"
          />
          <small id="credential-help">
            Stored key: {saved?.has_api_key ? 'set (never displayed)' : 'not set'}. Re-enter the key
            when saving. A blank field replaces the saved key; it does not keep it. Use Remove saved
            provider to remove the configuration.
          </small>
        </div>
        <div className="form-actions">
          <Button type="submit" variant="primary">
            <Save size={15} />
            {ai.busy && ai.connection !== 'TESTING' ? 'Saving…' : 'Save configuration'}
          </Button>
          <Button
            onClick={() => void test('MODELS')}
            disabled={!saved?.configured || changed || ai.busy}
          >
            List models (GET /models)
          </Button>
          <Button onClick={() => void test()} disabled={!saved?.configured || changed || ai.busy}>
            <PlugZap size={15} />
            {ai.connection === 'TESTING' ? 'Testing…' : 'Test connection'}
          </Button>
          <Button
            onClick={() => void test('STRUCTURED')}
            disabled={
              !saved?.configured ||
              changed ||
              ai.busy ||
              !ai.textTestPassed ||
              config.structured_output === 'UNSUPPORTED'
            }
          >
            Test structured JSON
          </Button>
        </div>
        <small>
          Test plain text successfully before testing structured JSON. A model appearing in the
          catalog does not prove it supports the selected generation endpoint.
        </small>
      </fieldset>
      {ai.diagnostics && (
        <section
          aria-label="Connection test diagnostics"
          aria-live="polite"
          className="engineering-note"
          style={{ display: 'block', minWidth: 0 }}
        >
          <h3>Last test (saved configuration)</h3>
          <p>{ai.diagnostics.message}</p>
          <dl className="detail-dl">
            <div>
              <dt>Request method</dt>
              <dd>{ai.diagnostics.method || 'NOT AVAILABLE'}</dd>
            </div>
            <div>
              <dt>Exact request URL</dt>
              <dd style={{ overflowWrap: 'anywhere' }}>
                {ai.diagnostics.request_url || 'NOT AVAILABLE'}
              </dd>
            </div>
            <div>
              <dt>HTTP status</dt>
              <dd>{ai.diagnostics.status_code ?? 'No HTTP response'}</dd>
            </div>
            {ai.diagnostics.model_available !== undefined &&
              ai.diagnostics.model_available !== null && (
                <div>
                  <dt>Configured model listed</dt>
                  <dd>{ai.diagnostics.model_available ? 'Yes' : 'No (this page)'}</dd>
                </div>
              )}
          </dl>
          {ai.diagnostics.response_body !== null && ai.diagnostics.response_body !== undefined && (
            <>
              <h4>HTTP response body (configured key redacted)</h4>
              <pre
                style={{
                  whiteSpace: 'pre-wrap',
                  overflowWrap: 'anywhere',
                  maxHeight: '24rem',
                  overflow: 'auto',
                }}
              >
                {ai.diagnostics.response_body || '(empty body)'}
              </pre>
              {ai.diagnostics.body_truncated && <p>Response body truncated for display.</p>}
            </>
          )}
          {!!ai.diagnostics.models?.length && (
            <details>
              <summary>Returned models (up to 512)</summary>
              <pre style={{ whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' }}>
                {ai.diagnostics.models.join('\n')}
              </pre>
            </details>
          )}
        </section>
      )}
      {changed && saved?.configured && (
        <small className="muted">
          Save changes before testing. Re-enter the key for any configuration update.
        </small>
      )}
      {error && (
        <p role="alert" className="form-error">
          {error}
        </p>
      )}
      <div className="engineering-note">
        <KeyRound size={15} />
        <span>
          {saved?.persistence || 'Settings are restored from backend configuration at restart.'}
        </span>
      </div>
    </form>
  );
}
