import { useEffect, useState, type FormEvent } from 'react';
import { Link } from 'react-router-dom';
import { CheckCircle2, List, PlugZap, RefreshCw, Trash2 } from 'lucide-react';
import { ApiError } from '../api/client';
import { aiApi } from '../api/ai';
import { useAi } from '../hooks/ai-context';
import { runtime } from '../config';
import {
  providerNames,
  providerPresets,
  type ApiMode,
  type ConfigView,
  type ConnectionTest,
  type ProviderConfig,
  type ProviderInfo,
  type ProviderKind,
  type UsageTelemetry,
} from '../types/ai';
import { aiErrorHelp, aiStatusHelp } from '../utils/ai-errors';
import { plain } from '../utils/format';
import { Panel } from '../components/common/Panel';
import { Button } from '../components/common/Button';

const previewProviders: ProviderInfo[] = Object.keys(providerNames).map((provider) => ({
  provider: provider as ProviderKind,
  available: provider !== 'CUSTOM',
}));

export function AiSettingsPage() {
  const ai = useAi();
  return (
    <div className="settings-layout">
      <Panel
        title="Connect your AI model"
        description="Choose a provider, paste your API key and enter the model name."
      >
        {runtime.demoMode && (
          <div className="demo-banner">
            <strong>PREVIEW</strong>
            <span>AI does not work in the preview. Run the full app to connect a model.</span>
          </div>
        )}
        {ai.error && (
          <div className="error-banner" role="alert">
            <span>{ai.error}</span>
            <Button size="small" onClick={() => void ai.refresh()}>
              <RefreshCw size={14} />
              Try again
            </Button>
          </div>
        )}
        {ai.loading ? (
          <p role="status" className="muted">
            Loading your AI settings…
          </p>
        ) : (
          <ProviderForm
            saved={ai.config}
            providers={runtime.demoMode ? previewProviders : ai.providers}
          />
        )}
      </Panel>
      <div>
        <Panel title="Your key and your data">
          <ul className="guidance-list">
            {window.__PCB_DESKTOP__ ? (
              <li>
                The key is saved in the password store of your computer, for example Windows
                Credential Manager or macOS Keychain.
              </li>
            ) : (
              <li>
                The key is kept only while the app is running. After a restart, enter it again.
              </li>
            )}
            <li>The key is never shown again or written to logs.</li>
            <li>AI requests send your project text to the provider you choose.</li>
            <li>Your provider may charge you for requests, including the test.</li>
          </ul>
          <RemoveKey />
        </Panel>
        <LastRequest />
      </div>
    </div>
  );
}

function RemoveKey() {
  const ai = useAi();
  const [failed, setFailed] = useState(false);
  if (!ai.config?.configured) return null;
  return (
    <>
      <Button
        size="small"
        disabled={ai.busy || ai.loading}
        onClick={() => {
          if (!window.confirm('Remove the AI settings and the API key? Your projects are kept.'))
            return;
          setFailed(false);
          void aiApi
            .remove()
            .then(() => ai.refresh())
            .catch(() => setFailed(true));
        }}
      >
        <Trash2 size={14} aria-hidden="true" />
        Remove the key
      </Button>
      {failed && (
        <p role="alert">
          The key could not be removed. Unlock the password store of your computer, then try again.
        </p>
      )}
    </>
  );
}

function LastRequest() {
  const ai = useAi();
  const [usage, setUsage] = useState<UsageTelemetry | null>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    if (runtime.demoMode) return;
    let active = true;
    void aiApi
      .usage()
      .then((value) => {
        if (!active) return;
        setUsage(value);
        setFailed(false);
      })
      .catch(() => {
        if (active) setFailed(true);
      });
    return () => {
      active = false;
    };
  }, [ai.busy]);
  const rows: [string, string | number][] = usage
    ? [
        ['Model', usage.model],
        ['Result', plain(usage.request_status)],
        ['Tokens sent', usage.usage?.prompt_tokens ?? 'Not reported'],
        ['Tokens received', usage.usage?.completion_tokens ?? 'Not reported'],
        ['Tokens in total', usage.usage?.total_tokens ?? 'Not reported'],
      ]
    : [];
  return (
    <Panel title="Last AI request" className="mt-4">
      {failed ? (
        <p role="alert">The last request could not be read.</p>
      ) : usage ? (
        <dl className="detail-dl">
          {rows.map(([label, value]) => (
            <div key={label}>
              <dt>{label}</dt>
              <dd>{value}</dd>
            </div>
          ))}
        </dl>
      ) : (
        <p className="muted">No AI request has been sent since the app started.</p>
      )}
    </Panel>
  );
}

const firstConfig = (kind: ProviderKind): ProviderConfig => ({
  provider: kind,
  base_url: providerPresets[kind].baseUrl,
  model: '',
  structured_output: 'JSON_SCHEMA',
  api_mode: ['OPENAI', 'OPENAI_COMPATIBLE'].includes(kind) ? 'RESPONSES' : 'CHAT_COMPLETIONS',
  request_timeout_seconds: 180,
  test_max_output_tokens: 4096,
});
/** Settings saved by an older version have no protocol. They keep Chat Completions. */
const complete = (config: ProviderConfig): ProviderConfig => ({
  ...firstConfig(config.provider),
  api_mode: 'CHAT_COMPLETIONS',
  ...config,
});
const fields = [
  'model',
  'structured_output',
  'api_mode',
  'request_timeout_seconds',
  'test_max_output_tokens',
] as const;
const onlyChat = (kind: ProviderKind) => ['ANTHROPIC', 'GOOGLE_GEMINI'].includes(kind);

function ProviderForm({
  saved,
  providers,
}: {
  saved: ConfigView | null;
  providers: ProviderInfo[];
}) {
  const ai = useAi();
  const [config, setConfig] = useState<ProviderConfig>(
    saved?.config ? complete(saved.config) : firstConfig('OPENAI'),
  );
  const [key, setKey] = useState('');
  const [models, setModels] = useState<string[]>([]);
  const [problem, setProblem] = useState<{ message: string; help: string } | null>(null);
  const preset = providerPresets[config.provider];
  const sameAddress =
    saved?.config?.provider === config.provider && saved.config.base_url === config.base_url;
  const keepsKey = !!saved?.has_api_key && sameAddress;
  const changed =
    !sameAddress ||
    !saved?.config ||
    fields.some((field) => complete(saved.config!)[field] !== config[field]) ||
    key !== '';
  const connected = ai.connection === 'CONNECTED' && !changed;

  const explain = (result: ConnectionTest) => ({
    message: result.message,
    help: aiStatusHelp(result),
  });
  async function saveChanges() {
    if (!changed) return;
    const submittedKey = key.trim();
    await ai.save(config, submittedKey, keepsKey && !submittedKey);
    // Cleared only after the backend has it, so a typing mistake elsewhere does not lose it.
    setKey('');
  }
  async function attempt(work: () => Promise<void>) {
    setProblem(null);
    try {
      await work();
    } catch (cause) {
      setProblem({
        message: cause instanceof Error ? cause.message : 'The connection did not work.',
        help: aiErrorHelp(cause instanceof ApiError ? cause.code : ''),
      });
    }
  }
  const connect = (event: FormEvent) => {
    event.preventDefault();
    void attempt(async () => {
      await saveChanges();
      const text = await ai.test('TEXT');
      if (!text.connected) return setProblem(explain(text));
      // Every stage needs structured answers, so a model without them fails here and not later.
      const structured = await ai.test('STRUCTURED');
      if (!structured.connected)
        setProblem({
          message: `The model answers, but it cannot give the format that this app needs. ${structured.message}`,
          help: 'Use another model, or open “Advanced settings” and choose another output mode.',
        });
    });
  };
  const listModels = () =>
    void attempt(async () => {
      await saveChanges();
      const result = await ai.test('MODELS');
      if (!result.connected) setProblem(explain(result));
      else setModels(result.models || []);
    });
  const testing = ai.connection === 'TESTING';
  return (
    <form onSubmit={connect} className="form-grid">
      <fieldset disabled={runtime.demoMode || ai.busy || !providers.length} className="form-grid">
        <label className="form-field">
          AI provider
          <select
            value={config.provider}
            onChange={(e) => {
              setConfig(firstConfig(e.target.value as ProviderKind));
              setKey('');
              setModels([]);
              setProblem(null);
            }}
          >
            {providers
              .filter((p) => p.available)
              .map((p) => (
                <option key={p.provider} value={p.provider}>
                  {providerNames[p.provider]}
                </option>
              ))}
          </select>
          {preset.hint && <small>{preset.hint}</small>}
        </label>
        <div className="form-field">
          <label htmlFor="provider-api-key">
            API key{preset.needsKey || keepsKey ? '' : ' (only if your provider needs one)'}
          </label>
          <input
            id="provider-api-key"
            type="password"
            autoComplete="off"
            maxLength={4096}
            required={preset.needsKey && !keepsKey}
            value={key}
            onChange={(e) => setKey(e.target.value)}
            placeholder={keepsKey ? 'Your key is set. Leave empty to keep it.' : ''}
            aria-describedby="credential-help"
          />
          <small id="credential-help">
            {preset.keyPage ? (
              <>
                Get a key from{' '}
                <a className="text-link" href={preset.keyPage} target="_blank" rel="noreferrer">
                  {new URL(preset.keyPage).host}
                </a>
                .
              </>
            ) : (
              'The key is hidden while you type.'
            )}
          </small>
        </div>
        <label className="form-field">
          Model name
          <input
            required
            maxLength={256}
            value={config.model}
            onChange={(e) => setConfig({ ...config, model: e.target.value })}
            placeholder={`Example: ${preset.modelExample}`}
            aria-describedby="model-help"
            list="provider-models"
          />
          <datalist id="provider-models">
            {models.map((model) => (
              <option key={model} value={model} />
            ))}
          </datalist>
          <small id="model-help">
            {models.length
              ? `${models.length} ${models.length === 1 ? 'model' : 'models'} found. Click the field to choose one, or type the name.`
              : 'Copy the exact name from your provider’s model page. Not sure? Type any name, then select “List models”.'}
          </small>
        </label>
        <details open={!preset.baseUrl || undefined}>
          <summary>Advanced settings</summary>
          <div className="form-grid mt-4">
            <label className="form-field">
              API address (base URL)
              <input
                required
                type="url"
                value={config.base_url}
                onChange={(e) => setConfig({ ...config, base_url: e.target.value })}
                placeholder="https://your-provider.example/v1"
              />
              <small>
                Usually you do not need to change this. Use https, except for a model on this
                computer.
              </small>
            </label>
            <label className="form-field">
              Output mode
              <select
                value={config.structured_output}
                onChange={(e) =>
                  setConfig({
                    ...config,
                    structured_output: e.target.value as ProviderConfig['structured_output'],
                  })
                }
              >
                <option value="JSON_SCHEMA">Strict JSON schema (recommended)</option>
                {config.provider !== 'ANTHROPIC' && (
                  <option value="JSON_OBJECT">
                    JSON object (for models without schema support)
                  </option>
                )}
              </select>
              <small>Change this only if the test works but the analysis does not.</small>
            </label>
            {!onlyChat(config.provider) && (
              <label className="form-field">
                API protocol
                <select
                  value={config.api_mode}
                  onChange={(e) => setConfig({ ...config, api_mode: e.target.value as ApiMode })}
                >
                  <option value="RESPONSES">Responses (new OpenAI models)</option>
                  <option value="CHAT_COMPLETIONS">Chat Completions (most other services)</option>
                </select>
                <small>If the test shows “404”, choose the other protocol.</small>
              </label>
            )}
            <label className="form-field">
              Longest wait for one answer (seconds)
              <input
                type="number"
                min={5}
                max={600}
                required
                value={config.request_timeout_seconds}
                onChange={(e) =>
                  setConfig({ ...config, request_timeout_seconds: Number(e.target.value) })
                }
              />
              <small>Strong reasoning models can need several minutes.</small>
            </label>
            {config.api_mode === 'RESPONSES' && (
              <label className="form-field">
                Token limit for the test
                <input
                  type="number"
                  min={16}
                  max={32768}
                  required
                  value={config.test_max_output_tokens}
                  onChange={(e) =>
                    setConfig({ ...config, test_max_output_tokens: Number(e.target.value) })
                  }
                />
                <small>Only the connection test uses this limit.</small>
              </label>
            )}
          </div>
        </details>
        <div className="form-actions">
          <Button type="submit" variant="primary">
            <PlugZap size={16} />
            {testing
              ? 'Testing… this can take a minute'
              : ai.busy
                ? 'Saving…'
                : changed
                  ? 'Save and test connection'
                  : 'Test connection'}
          </Button>
          <Button
            onClick={listModels}
            disabled={
              !config.base_url ||
              !config.model.trim() ||
              (preset.needsKey && !keepsKey && !key.trim())
            }
          >
            <List size={16} aria-hidden="true" />
            List models
          </Button>
        </div>
      </fieldset>
      {problem && (
        <div role="alert" className="error-banner">
          <span>
            <strong>{problem.message}</strong>
            {problem.help && <br />}
            {problem.help}
          </span>
        </div>
      )}
      {problem && ai.diagnostics && !ai.diagnostics.connected && (
        <TestDetails test={ai.diagnostics} />
      )}
      {connected && !problem && (
        <div role="status" className="success-banner">
          <CheckCircle2 size={20} aria-hidden="true" />
          <span>
            <strong>Connected.</strong> {saved?.config?.model} answered the test.
          </span>
          <Button asChild size="small">
            <Link to="/requirements">Go to the product description</Link>
          </Button>
        </div>
      )}
    </form>
  );
}

/** For support: what was sent where, and the answer. The backend removes the key from it. */
function TestDetails({ test }: { test: ConnectionTest }) {
  return (
    <section aria-label="Connection test details">
      <details>
        <summary>Technical details</summary>
        <dl className="detail-dl">
          <div>
            <dt>Address</dt>
            <dd className="test-answer">
              {test.method} {test.request_url || 'Not available'}
            </dd>
          </div>
          <div>
            <dt>HTTP status</dt>
            <dd>{test.status_code ?? 'No answer'}</dd>
          </div>
        </dl>
        {test.response_body && <pre className="test-answer">{test.response_body}</pre>}
        {test.body_truncated && <p>The answer is longer. Only the first part is shown.</p>}
      </details>
    </section>
  );
}
