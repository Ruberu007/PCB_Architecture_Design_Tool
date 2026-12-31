import { useEffect, useState, type FormEvent } from 'react';
import { Link } from 'react-router-dom';
import { CheckCircle2, PlugZap, RefreshCw } from 'lucide-react';
import { ApiError } from '../api/client';
import { aiApi } from '../api/ai';
import { useAi } from '../hooks/ai-context';
import { runtime } from '../config';
import {
  providerNames,
  providerPresets,
  type ConfigView,
  type ProviderConfig,
  type ProviderInfo,
  type ProviderKind,
  type UsageTelemetry,
} from '../types/ai';
import { aiErrorHelp } from '../utils/ai-errors';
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
            <li>The key is kept only while the app is running. After a restart, enter it again.</li>
            <li>The key is never shown again, saved to disk or written to logs.</li>
            <li>AI requests send your project text to the provider you choose.</li>
            <li>Your provider may charge you for requests, including the test.</li>
          </ul>
        </Panel>
        <LastRequest />
      </div>
    </div>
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
});

function ProviderForm({
  saved,
  providers,
}: {
  saved: ConfigView | null;
  providers: ProviderInfo[];
}) {
  const ai = useAi();
  const [config, setConfig] = useState<ProviderConfig>(
    saved?.config ? { structured_output: 'JSON_SCHEMA', ...saved.config } : firstConfig('OPENAI'),
  );
  const [key, setKey] = useState('');
  const [problem, setProblem] = useState<{ message: string; help: string } | null>(null);
  const preset = providerPresets[config.provider];
  const sameAddress =
    saved?.config?.provider === config.provider && saved.config.base_url === config.base_url;
  const keepsKey = !!saved?.has_api_key && sameAddress;
  const changed =
    !sameAddress ||
    saved?.config?.model !== config.model ||
    (saved?.config?.structured_output || 'JSON_SCHEMA') !== config.structured_output ||
    key !== '';
  const connected = ai.connection === 'CONNECTED' && !changed;

  async function connect(event: FormEvent) {
    event.preventDefault();
    setProblem(null);
    const submittedKey = key.trim();
    try {
      if (changed) {
        await ai.save(config, submittedKey, keepsKey && !submittedKey);
        // Cleared only after the backend has it, so a typing mistake elsewhere does not lose it.
        setKey('');
      }
      await ai.test();
    } catch (cause) {
      setProblem({
        message: cause instanceof Error ? cause.message : 'The connection did not work.',
        help: aiErrorHelp(cause instanceof ApiError ? cause.code : ''),
      });
    }
  }
  const testing = ai.connection === 'TESTING';
  return (
    <form onSubmit={(event) => void connect(event)} className="form-grid">
      <fieldset disabled={runtime.demoMode || ai.busy || !providers.length} className="form-grid">
        <label className="form-field">
          AI provider
          <select
            value={config.provider}
            onChange={(e) => {
              setConfig(firstConfig(e.target.value as ProviderKind));
              setKey('');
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
          />
          <small id="model-help">Copy the exact name from your provider’s model page.</small>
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
          </div>
        </details>
        <div className="form-actions">
          <Button type="submit" variant="primary">
            <PlugZap size={16} />
            {testing
              ? 'Testing… this can take 30 seconds'
              : ai.busy
                ? 'Saving…'
                : changed
                  ? 'Save and test connection'
                  : 'Test connection'}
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
