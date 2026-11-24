import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { AiSessionProvider } from '../hooks/AiSessionProvider';
import { AiSettingsPage } from '../pages/AiSettingsPage';
import { useAi } from '../hooks/ai-context';
import type { ConfigView, ConnectionTest } from '../types/ai';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
const api = vi.hoisted(() => ({
  configuration: vi.fn(),
  providers: vi.fn(),
  save: vi.fn(),
  test: vi.fn(),
  usage: vi.fn(),
  remove: vi.fn(),
}));
vi.mock('../api/ai', () => ({ aiApi: api }));
vi.mock('../hooks/workspace-context', () => ({ useWorkspace: () => ({ notify: vi.fn() }) }));
const saved: ConfigView = {
  configured: true,
  config: {
    provider: 'OPENAI_COMPATIBLE',
    base_url: 'https://api.openai.com/v1',
    model: 'gpt-5.5-pro',
    api_mode: 'RESPONSES',
    request_timeout_seconds: 180,
    test_max_output_tokens: 4096,
  },
  has_api_key: true,
  persistence: 'test session',
};
function Observer() {
  return <output data-testid="connection">{useAi().connection}</output>;
}
function mount() {
  render(
    <AiSessionProvider>
      <AiSettingsPage />
      <Observer />
    </AiSessionProvider>,
  );
}
function result(overrides: Partial<ConnectionTest> = {}): ConnectionTest {
  return {
    connected: true,
    message: 'Probe accepted',
    kind: 'TEXT',
    request_url: 'https://api.openai.com/v1/responses',
    method: 'POST',
    status_code: 200,
    response_body: null,
    ...overrides,
  };
}
beforeEach(() => {
  vi.clearAllMocks();
  api.configuration.mockResolvedValue(saved);
  api.providers.mockResolvedValue([{ provider: 'OPENAI_COMPATIBLE', available: true }]);
  api.usage.mockResolvedValue(null);
});
describe('Provider diagnostics', () => {
  it('separates catalog, plain-text and schema probes and safely renders HTTP errors', async () => {
    const user = userEvent.setup();
    api.test.mockResolvedValueOnce(
      result({
        kind: 'MODELS',
        method: 'GET',
        request_url: 'https://api.openai.com/v1/models',
        model_available: true,
        models: ['gpt-5.5-pro'],
      }),
    );
    api.test.mockResolvedValueOnce(result());
    api.test.mockResolvedValueOnce(
      result({
        connected: false,
        kind: 'STRUCTURED',
        status_code: 400,
        response_body: '<script>not executable</script> schema unsupported [REDACTED]',
      }),
    );
    mount();
    const models = await screen.findByRole('button', { name: 'List models (GET /models)' });
    const structured = screen.getByRole('button', { name: 'Test structured JSON' });
    expect(structured).toBeDisabled();
    await user.click(models);
    await screen.findByText('https://api.openai.com/v1/models');
    expect(screen.getByTestId('connection')).toHaveTextContent('DISCONNECTED');
    expect(structured).toBeDisabled();
    await user.click(screen.getByRole('button', { name: 'Test connection' }));
    await waitFor(() => expect(structured).toBeEnabled());
    expect(screen.getByTestId('connection')).toHaveTextContent('CONNECTED');
    await user.click(structured);
    await screen.findByText('400');
    expect(screen.getByText('https://api.openai.com/v1/responses')).toBeVisible();
    expect(
      screen.getByText('<script>not executable</script> schema unsupported [REDACTED]'),
    ).toBeVisible();
    expect(document.querySelector('script')).toBeNull();
    expect(api.test.mock.calls.map((c) => c[0])).toEqual(['MODELS', 'TEXT', 'STRUCTURED']);
  });
  it('shows the upstream 404 body and URL without enabling a schema test', async () => {
    const user = userEvent.setup();
    api.test.mockResolvedValue(
      result({
        connected: false,
        status_code: 404,
        response_body: '{"error":{"message":"Use Responses"}}',
      }),
    );
    mount();
    await user.click(await screen.findByRole('button', { name: 'Test connection' }));
    await screen.findByText('404');
    expect(screen.getByText(/Use Responses/)).toBeVisible();
    expect(screen.getByRole('button', { name: 'Test structured JSON' })).toBeDisabled();
  });
  it('saves an unchanged custom base path and exact model using Responses for new settings', async () => {
    const user = userEvent.setup();
    api.configuration.mockResolvedValue({
      configured: false,
      config: null,
      has_api_key: false,
      persistence: 'test session',
    });
    api.save.mockImplementation(async (config) => ({ ...saved, config }));
    mount();
    const base = await screen.findByLabelText(/API base URL/);
    expect(screen.getByLabelText(/API protocol/)).toHaveValue('RESPONSES');
    await user.type(base, 'https://provider.test/gateway/v1');
    await user.type(screen.getByLabelText('Model name'), 'gpt-5.5-pro');
    await user.type(screen.getByLabelText('API key'), 'fixture-key');
    await user.click(screen.getByRole('button', { name: 'Save configuration' }));
    await waitFor(() => expect(api.save).toHaveBeenCalled());
    expect(api.save.mock.calls[0][0]).toMatchObject({
      base_url: 'https://provider.test/gateway/v1',
      model: 'gpt-5.5-pro',
      api_mode: 'RESPONSES',
    });
    await waitFor(() => expect(screen.getByLabelText('API key')).toHaveValue(''));
    expect(api.test).not.toHaveBeenCalled();
  });
  it('prevents blank saves from replacing the key on OpenAI-compatible OpenAI settings', async () => {
    const user = userEvent.setup();
    mount();
    await user.click(await screen.findByRole('button', { name: 'Save configuration' }));
    expect(await screen.findByText(/Re-enter the API key before saving/)).toBeVisible();
    expect(api.save).not.toHaveBeenCalled();
    expect(screen.getByText(/Stored key:/)).toHaveTextContent('set (never displayed)');
  });
});
