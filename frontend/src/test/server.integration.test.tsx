import { createServer, type Server } from 'node:http';
import type { AddressInfo } from 'node:net';
import { transferableAbortController } from 'node:util';
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest';
import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { App } from '../App';
import { aiApi } from '../api/ai';
import { projectsApi } from '../api/projects';
vi.mock('../config', () => ({
  runtime: { demoMode: false, apiBaseUrl: process.env.PCB_TEST_API_BASE_URL || '' },
}));

describe.skipIf(!process.env.PCB_TEST_API_BASE_URL)('UI against the existing Rust API', () => {
  let server: Server;
  let providerUrl: string;
  let responseStatus = 200;
  const requests: { model: string; messages: { content: string }[] }[] = [];
  beforeAll(async () => {
    // Node's real fetch requires its native AbortSignal, rather than jsdom's DOM implementation.
    vi.stubGlobal('AbortSignal', transferableAbortController().signal.constructor);
    server = createServer((request, response) => {
      let body = '';
      request.on('data', (chunk) => {
        body += chunk;
      });
      request.on('end', () => {
        if (
          request.url !== '/v1/chat/completions' ||
          request.headers.authorization !== 'Bearer test-credential-ui-only'
        ) {
          response.writeHead(401).end('Not authorized');
          return;
        }
        requests.push(JSON.parse(body));
        response.writeHead(responseStatus, { 'Content-Type': 'application/json' });
        response.end(
          responseStatus === 200
            ? JSON.stringify({ choices: [{ message: { content: 'OK' } }] })
            : JSON.stringify({
                error: { message: 'Fixture authentication rejected test-credential-ui-only' },
              }),
        );
      });
    });
    await new Promise<void>((resolve) => server.listen(0, '127.0.0.1', resolve));
    providerUrl = `http://127.0.0.1:${(server.address() as AddressInfo).port}/v1`;
  });
  afterAll(async () => {
    if (server)
      await new Promise<void>((resolve, reject) =>
        server.close((error) => (error ? reject(error) : resolve())),
      );
  });

  it('saves a write-only key, tests the configured model, and reports a rejected key', async () => {
    window.location.hash = '#/ai-settings';
    render(<App />);
    const user = userEvent.setup();
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Save configuration' })).toBeEnabled(),
    );
    await user.selectOptions(screen.getByLabelText('Provider'), 'OPENAI_COMPATIBLE');
    await user.selectOptions(screen.getByLabelText(/API protocol/), 'CHAT_COMPLETIONS');
    const baseUrl = screen.getByRole('textbox', { name: /API base URL/ });
    await user.clear(baseUrl);
    await user.type(baseUrl, providerUrl);
    const model = screen.getByLabelText('Model name');
    await user.clear(model);
    await user.type(model, 'ui-test-model');
    await user.type(screen.getByLabelText('API key'), 'test-credential-ui-only');
    await user.click(screen.getByRole('button', { name: 'Save configuration' }));
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Test connection' })).toBeEnabled(),
    );
    expect(screen.getByLabelText('API key')).toHaveValue('');
    expect(JSON.stringify(await aiApi.configuration())).not.toContain('test-credential-ui-only');
    await user.click(screen.getByRole('button', { name: 'Test connection' }));
    expect(await screen.findByText('Connection test passed · this session')).toBeInTheDocument();
    expect(requests.at(-1)?.model).toBe('ui-test-model');
    expect(requests.at(-1)?.messages.at(-1)?.content).toBe('Reply OK.');
    responseStatus = 401;
    await user.click(screen.getByRole('button', { name: 'Test connection' }));
    const diagnostics = await screen.findByRole('region', { name: 'Connection test diagnostics' });
    await waitFor(() => expect(diagnostics).toHaveTextContent('Provider rejected the API key'));
    expect(within(diagnostics).getByText('401')).toBeVisible();
    expect(diagnostics).toHaveTextContent(`${providerUrl}/chat/completions`);
    expect(diagnostics).toHaveTextContent('Fixture authentication rejected [REDACTED]');
    expect(document.body.textContent).not.toContain('test-credential-ui-only');
    expect(screen.queryByText('Connection test passed · this session')).not.toBeInTheDocument();
  });
  it('captures requirements through the real project endpoint without calling the provider', async () => {
    window.location.hash = '#/requirements';
    render(<App />);
    const user = userEvent.setup();
    await waitFor(() => expect(screen.getByLabelText('PROJECT')).toBeInTheDocument());
    await user.selectOptions(screen.getByLabelText('PROJECT'), 'new');
    await user.type(screen.getByLabelText('Project name'), 'Frontend integration capture');
    await user.type(
      screen.getByLabelText(/Natural-language requirements/),
      'A user-authored requirement for UI integration testing.',
    );
    const probeCount = requests.length;
    await user.click(screen.getByRole('button', { name: 'Save draft' }));
    await screen.findByText(
      'Requirements captured as a new saved project. They remain unverified.',
    );
    const projects = await projectsApi.list();
    expect(
      projects.find((project) => project.name === 'Frontend integration capture')
        ?.verification_state,
    ).toBe('UNVERIFIED');
    expect(requests.length).toBe(probeCount);
  });
});
