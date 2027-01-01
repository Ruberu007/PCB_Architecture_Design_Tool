import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { MemoryRouter } from 'react-router-dom';
import { App } from '../App';
import { StageGate } from '../components/engineering/StageGate';
import { ProgressContext } from '../progress/progress-context';
import type { StageState, StageStatus } from '../progress/stages';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));

interface Call {
  method: string;
  path: string;
  body: Record<string, unknown>;
}
const answer = (value: unknown, status = 200) => new Response(JSON.stringify(value), { status });
/** A small stand-in for the project and AI endpoints. Other workspaces fail to load. */
function backend(existing = false) {
  const calls: Call[] = [];
  const projects: Record<string, unknown>[] = existing
    ? [
        {
          id: 'p1',
          name: 'Tracker',
          description: '',
          natural_language_requirements: 'First text',
          verification_state: 'UNVERIFIED',
          identity_revision: 0,
        },
      ]
    : [];
  let config: Record<string, unknown> | null = null;
  let hasKey = false;
  let testAnswer = () => answer({ connected: true, message: 'ok' });
  const view = () => answer({ configured: !!config, config, has_api_key: hasKey, persistence: '' });
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string, options?: RequestInit) => {
      const path = url.replace('https://backend.test/api', '');
      const method = options?.method || 'GET';
      const body = options?.body ? JSON.parse(options.body as string) : {};
      if (method !== 'GET') calls.push({ method, path, body });
      if (path === '/ai/providers')
        return answer(
          ['OPENAI', 'ANTHROPIC', 'GOOGLE_GEMINI', 'OLLAMA', 'OPENAI_COMPATIBLE']
            .map((provider) => ({ provider, available: true }))
            .concat({ provider: 'CUSTOM', available: false }),
        );
      if (path === '/ai/config') {
        if (method === 'PUT') {
          config = body.config;
          hasKey = body.keep_api_key ? hasKey : !!body.api_key;
        }
        return view();
      }
      if (path === '/ai/usage') return answer(null);
      if (path === '/ai/test') return testAnswer();
      if (path === '/projects' && method === 'POST') {
        projects.unshift({
          ...body,
          id: `p${projects.length + 1}`,
          verification_state: 'UNVERIFIED',
          identity_revision: 0,
        });
        return answer(projects[0]);
      }
      if (path === '/projects') return answer(projects);
      if (path === '/projects/p1' && method === 'PATCH') {
        const { expected_revision, ...fields } = body;
        Object.assign(projects[0], fields, { identity_revision: expected_revision + 1 });
        return answer(projects[0]);
      }
      if (path.endsWith('/requirements'))
        return answer({
          requirements: [],
          analyses: [],
          missing_information: [],
          ambiguities: [],
          assumptions: [],
          conflicts: [],
        });
      return answer({ error: { code: 'X', message: 'Could not load' } }, 500);
    }),
  );
  return { calls, setTest: (next: () => Response) => (testAnswer = next) };
}
const show = (path: string) => {
  window.location.hash = `#${path}`;
  render(<App />);
  return userEvent.setup();
};

describe('guided workflow for a first-time engineer', () => {
  beforeEach(() => vi.unstubAllGlobals());
  it('welcomes a new user and locks later stages with a way back', async () => {
    backend();
    const user = show('/');
    expect(await screen.findByRole('heading', { name: /Let’s plan your PCB/ })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Open the demo' })).toBeInTheDocument();
    const menu = screen.getByRole('navigation', { name: 'Engineering navigation' });
    await user.click(within(menu).getByRole('link', { name: /8. Final package/ }));
    expect(
      await screen.findByRole('heading', { name: 'This stage is not open yet' }),
    ).toBeInTheDocument();
    await user.click(screen.getByRole('link', { name: /Go to Product description/ }));
    expect(window.location.hash).toBe('#/requirements');
  });
  it('saves edits into the same project and copies only on request', async () => {
    const { calls } = backend();
    const user = show('/requirements');
    await user.type(await screen.findByLabelText('Project name'), 'Tracker');
    // The page is rebuilt when the new project opens, so find the editor again each time.
    const text = () => screen.getByLabelText(/What must the product do/);
    await user.type(text(), 'First text');
    await user.click(screen.getByRole('button', { name: 'Create project' }));
    await screen.findByText(/Project created/);
    await user.type(text(), ' and more');
    expect(screen.getByText('You have unsaved changes')).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Save changes' }));
    await screen.findByText('Changes saved.');
    expect(text()).toHaveValue('First text and more');
    expect(calls.map((c) => c.method)).toEqual(['POST', 'PATCH']);
    expect(calls[1].body).toMatchObject({
      natural_language_requirements: 'First text and more',
      expected_revision: 0,
    });
    await user.click(screen.getByRole('button', { name: 'Make a copy' }));
    await screen.findByText(/Copy created/);
    expect(calls[2]).toMatchObject({ method: 'POST', body: { name: 'Tracker (copy)' } });
  });
  it('explains missing AI before the user can fail, and does not lock on load errors', async () => {
    backend(true);
    show('/requirements');
    expect(await screen.findByText('AI is not connected.')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Analyze requirements' })).toBeDisabled();
    const menu = screen.getByRole('navigation', { name: 'Engineering navigation' });
    await waitFor(() =>
      expect(within(menu).getAllByText('Status not available').length).toBeGreaterThan(0),
    );
  });
  it('keeps an open form when the stage status changes behind it', async () => {
    const status = (state: StageState): StageStatus[] => [
      { path: '/x', state, hasRecords: true },
      { path: '/y', state: 'open', hasRecords: true },
    ];
    const view = (state: StageState) => (
      <MemoryRouter>
        <ProgressContext.Provider value={{ statuses: status(state), next: null, loading: false }}>
          <StageGate path="/x">
            <input aria-label="Draft" />
          </StageGate>
        </ProgressContext.Provider>
      </MemoryRouter>
    );
    const user = userEvent.setup();
    const { rerender } = render(view('current'));
    await user.type(screen.getByLabelText('Draft'), 'unsaved');
    rerender(view('done'));
    expect(screen.getByText(/later stages use it/)).toBeInTheDocument();
    expect(screen.getByLabelText('Draft')).toHaveValue('unsaved');
  });
  it('connects a provider with the address filled in and keeps the key for a model change', async () => {
    const { calls, setTest } = backend(true);
    const user = show('/ai-settings');
    await user.selectOptions(await screen.findByLabelText(/AI provider/), 'GOOGLE_GEMINI');
    expect(screen.queryByRole('option', { name: 'Custom adapter' })).not.toBeInTheDocument();
    const key = () => screen.getByLabelText(/^API key/);
    await user.type(key(), ' secret-key ');
    await user.type(screen.getByLabelText(/Model name/), 'wrong-model');
    setTest(() =>
      answer({ error: { code: 'PROVIDER_NOT_FOUND', message: 'Model not found.' } }, 502),
    );
    await user.click(screen.getByRole('button', { name: 'Save and test connection' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('Check the spelling');
    expect(calls[0].body).toEqual({
      config: {
        provider: 'GOOGLE_GEMINI',
        base_url: 'https://generativelanguage.googleapis.com/v1beta/openai',
        model: 'wrong-model',
        structured_output: 'JSON_SCHEMA',
        api_mode: 'CHAT_COMPLETIONS',
        request_timeout_seconds: 180,
        test_max_output_tokens: 4096,
      },
      api_key: 'secret-key',
      keep_api_key: false,
    });
    expect(key()).toHaveValue('');
    setTest(() => answer({ connected: true, message: 'ok' }));
    await user.clear(screen.getByLabelText(/Model name/));
    await user.type(screen.getByLabelText(/Model name/), 'right-model');
    await user.click(screen.getByRole('button', { name: 'Save and test connection' }));
    expect(await screen.findByText(/right-model answered the test/)).toBeInTheDocument();
    expect(calls.filter((c) => c.method === 'PUT')[1].body).toMatchObject({
      api_key: '',
      keep_api_key: true,
    });
    // Another provider must never reuse this key.
    await user.selectOptions(screen.getByLabelText(/AI provider/), 'OPENAI');
    expect(key()).toBeRequired();
  });
});
