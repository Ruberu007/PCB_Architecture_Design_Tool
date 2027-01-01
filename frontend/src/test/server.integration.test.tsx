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
            ? JSON.stringify({
                choices: [
                  { message: { content: JSON.parse(body).response_format ? '{"ok":true}' : 'OK' } },
                ],
              })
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
    await user.selectOptions(await screen.findByLabelText('AI provider'), 'OPENAI_COMPATIBLE');
    const baseUrl = screen.getByRole('textbox', { name: /API address/ });
    await user.click(screen.getByText('Advanced settings'));
    await user.selectOptions(screen.getByLabelText(/API protocol/), 'CHAT_COMPLETIONS');
    await user.clear(baseUrl);
    await user.type(baseUrl, providerUrl);
    await user.type(screen.getByLabelText(/Model name/), 'ui-test-model');
    await user.type(screen.getByLabelText(/^API key/), 'test-credential-ui-only');
    await user.click(screen.getByRole('button', { name: 'Save and test connection' }));
    expect(await screen.findByText(/ui-test-model answered the test/)).toBeInTheDocument();
    expect(screen.getByLabelText(/^API key/)).toHaveValue('');
    expect(JSON.stringify(await aiApi.configuration())).not.toContain('test-credential-ui-only');
    expect(requests.at(-1)?.model).toBe('ui-test-model');
    expect(requests[0].messages.at(-1)?.content).toBe('Reply OK.');
    responseStatus = 401;
    await user.click(screen.getByRole('button', { name: 'Test connection' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('Provider rejected the API key');
    const details = screen.getByRole('region', { name: 'Connection test details' });
    expect(within(details).getByText('401')).toBeInTheDocument();
    expect(details).toHaveTextContent(`${providerUrl}/chat/completions`);
    expect(details).toHaveTextContent('Fixture authentication rejected [REDACTED]');
    expect(document.body.textContent).not.toContain('test-credential-ui-only');
    expect(screen.queryByText(/answered the test/)).not.toBeInTheDocument();
  });
  it('captures requirements through the real project endpoint without calling the provider', async () => {
    // With a saved model the same button also starts the AI.
    await aiApi.remove();
    window.location.hash = '#/requirements';
    render(<App />);
    const user = userEvent.setup();
    await waitFor(() => expect(screen.getByLabelText('Project')).toBeInTheDocument());
    await user.selectOptions(screen.getByLabelText('Project'), 'new');
    await user.type(screen.getByLabelText('Project name'), 'Frontend integration capture');
    await user.type(
      screen.getByLabelText(/What must the product do/),
      'A user-authored requirement for UI integration testing.',
    );
    const probeCount = requests.length;
    await user.click(screen.getByRole('button', { name: 'Create project' }));
    await screen.findByText(/Project created/);
    const projects = await projectsApi.list();
    expect(
      projects.find((project) => project.name === 'Frontend integration capture')
        ?.verification_state,
    ).toBe('UNVERIFIED');
    expect(requests.length).toBe(probeCount);
  });
});
