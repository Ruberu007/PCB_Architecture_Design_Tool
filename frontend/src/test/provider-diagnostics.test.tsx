import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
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
    <MemoryRouter>
      <AiSessionProvider>
        <AiSettingsPage />
        <Observer />
      </AiSessionProvider>
    </MemoryRouter>,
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
  it('lists the models for the model field and never counts that as a connection', async () => {
    const user = userEvent.setup();
    api.test.mockResolvedValueOnce(
      result({ kind: 'MODELS', method: 'GET', model_available: true, models: ['gpt-5.5-pro'] }),
    );
    mount();
    await user.click(await screen.findByRole('button', { name: 'List models' }));
    expect(await screen.findByText(/1 models? found/)).toBeVisible();
    expect(document.querySelector('#provider-models option')).toHaveValue('gpt-5.5-pro');
    expect(screen.getByTestId('connection')).toHaveTextContent('DISCONNECTED');
    expect(api.test.mock.calls.map((c) => c[0])).toEqual(['MODELS']);
  });
  it('needs a text answer and a structured answer, and renders provider errors as text', async () => {
    const user = userEvent.setup();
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
    await user.click(await screen.findByRole('button', { name: 'Test connection' }));
    expect(await screen.findByRole('alert')).toHaveTextContent(/cannot give the format/);
    expect(screen.getByTestId('connection')).toHaveTextContent('DISCONNECTED');
    await user.click(screen.getByText('Technical details'));
    expect(screen.getByText('400')).toBeVisible();
    expect(
      screen.getByText('<script>not executable</script> schema unsupported [REDACTED]'),
    ).toBeVisible();
    expect(document.querySelector('script')).toBeNull();
    expect(api.test.mock.calls.map((c) => c[0])).toEqual(['TEXT', 'STRUCTURED']);
  });
  it('explains a 404 and does not go on to the structured test', async () => {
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
    expect(await screen.findByRole('alert')).toHaveTextContent(/choose the other API protocol/);
    await user.click(screen.getByText('Technical details'));
    expect(screen.getByText('404')).toBeVisible();
    expect(screen.getByText(/Use Responses/)).toBeVisible();
    expect(api.test).toHaveBeenCalledTimes(1);
  });
  it('saves an unchanged base path, the exact model and the Responses protocol', async () => {
    const user = userEvent.setup();
    api.configuration.mockResolvedValue({
      configured: false,
      config: null,
      has_api_key: false,
      persistence: 'test session',
    });
    api.save.mockImplementation(async (config) => ({ ...saved, config }));
    api.test.mockResolvedValue(result());
    mount();
    await user.selectOptions(await screen.findByLabelText('AI provider'), 'OPENAI_COMPATIBLE');
    await user.type(
      screen.getByRole('textbox', { name: /API address/ }),
      'https://provider.test/gateway/v1',
    );
    await user.type(screen.getByLabelText(/Model name/), 'gpt-5.5-pro');
    await user.type(screen.getByLabelText(/^API key/), 'fixture-key');
    await user.click(screen.getByRole('button', { name: 'Save and test connection' }));
    await waitFor(() => expect(api.save).toHaveBeenCalled());
    expect(api.save.mock.calls[0][0]).toMatchObject({
      base_url: 'https://provider.test/gateway/v1',
      model: 'gpt-5.5-pro',
      api_mode: 'RESPONSES',
    });
    await waitFor(() => expect(screen.getByLabelText(/^API key/)).toHaveValue(''));
  });
  it('keeps the stored key when only the model changes', async () => {
    const user = userEvent.setup();
    api.save.mockImplementation(async (config) => ({ ...saved, config }));
    api.test.mockResolvedValue(result());
    mount();
    const model = await screen.findByLabelText(/Model name/);
    await user.clear(model);
    await user.type(model, 'gpt-other');
    await user.click(screen.getByRole('button', { name: 'Save and test connection' }));
    await waitFor(() => expect(api.save).toHaveBeenCalled());
    expect(api.save.mock.calls[0].slice(1)).toEqual(['', true]);
  });
});
