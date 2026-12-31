import { emptySelectionWorkspace } from '../types/selection';
import { emptyComponents } from '../types/components';
import { emptyPower } from '../types/power';
import { emptyFunctional } from '../types/functional';
import { emptyComparison } from '../types/comparison';
import { render, screen, waitFor, within } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import userEvent from '@testing-library/user-event';
import { App } from '../App';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));

function mockBackend() {
  return vi.fn(async (url: string, options?: RequestInit) => {
    if (url.endsWith('/component-workspace')) return new Response(JSON.stringify(emptyComponents));
    if (url.endsWith('/power-workspace')) return new Response(JSON.stringify(emptyPower));
    if (url.endsWith('/functional-workspace')) return new Response(JSON.stringify(emptyFunctional));
    if (url.endsWith('/comparison-workspace')) return new Response(JSON.stringify(emptyComparison));
    if (url.endsWith('/requirements'))
      return new Response(
        JSON.stringify({
          requirements: [],
          analyses: [],
          missing_information: [],
          ambiguities: [],
          assumptions: [],
          conflicts: [],
        }),
      );
    if (url.endsWith('/projects'))
      return new Response(
        JSON.stringify([
          {
            id: 'live-project',
            name: 'Real project',
            description: 'User project',
            natural_language_requirements: 'User requirements',
            verification_state: 'UNVERIFIED',
          },
        ]),
      );
    if (url.endsWith('/ai/providers'))
      return new Response(JSON.stringify([{ provider: 'OPENAI_COMPATIBLE', available: true }]));
    if (url.endsWith('/ai/config')) {
      if (options?.method === 'PUT')
        return new Response(
          JSON.stringify({
            configured: true,
            config: JSON.parse(options.body as string).config,
            has_api_key: true,
            persistence: 'session',
          }),
        );
      return new Response(
        JSON.stringify({
          configured: true,
          config: {
            provider: 'OPENAI_COMPATIBLE',
            base_url: 'https://provider.test/v1',
            model: 'model-a',
          },
          has_api_key: true,
          persistence: 'session',
        }),
      );
    }
    if (url.endsWith('/component-selection/workspace'))
      return new Response(JSON.stringify(emptySelectionWorkspace));
    throw new Error('Unexpected endpoint');
  });
}
describe('Production/demo boundary', () => {
  it('shows unavailable live engineering data instead of inheriting demo figures', async () => {
    const request = mockBackend();
    vi.stubGlobal('fetch', request);
    window.location.hash = '#/';
    render(<App />);
    await screen.findByRole('option', { name: 'Real project' });
    expect(screen.queryByText('DEMO DATA')).not.toBeInTheDocument();
    await userEvent.click(await screen.findByRole('button', { name: 'Show detailed numbers' }));
    const panel = screen
      .getByRole('heading', { name: 'Requirements', level: 2 })
      .closest('section')!;
    await waitFor(() =>
      expect(within(panel).getByText('structured requirements').parentElement).toHaveTextContent(
        '0',
      ),
    );
    const user = userEvent.setup();
    await user.click(
      within(screen.getByRole('navigation', { name: 'Engineering navigation' })).getByText(
        '4. Components',
      ),
    );
    await user.click(
      within(screen.getByRole('navigation', { name: 'Engineering navigation' })).getByRole('link', {
        name: /Candidate parts/,
      }),
    );
    expect(
      await screen.findByRole('heading', { name: 'This stage is not open yet' }),
    ).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Look at this page anyway' }));
    expect(await screen.findByRole('heading', { name: 'Functional blocks' })).toBeInTheDocument();
    expect(screen.queryByText('Processing candidate A')).not.toBeInTheDocument();
    expect(
      request.mock.calls.every(([url]) =>
        [
          '/api/projects',
          '/api/ai/config',
          '/api/ai/providers',
          '/api/projects/live-project/requirements',
          '/api/projects/live-project/diagrams',
          '/api/projects/live-project/comparison-workspace',
          '/api/projects/live-project/functional-workspace',
          '/api/projects/live-project/power-workspace',
          '/api/projects/live-project/component-workspace',
          '/api/projects/live-project/component-selection/workspace',
          '/api/projects/live-project/verification/workspace',
          '/api/projects/live-project/completeness/workspace',
          '/api/projects/live-project/traceability/workspace',
        ].some((path) => url.endsWith(path)),
      ),
    ).toBe(true);
  });
  it('does not treat a configured provider as a tested connection and clears the key after submission', async () => {
    const request = mockBackend();
    vi.stubGlobal('fetch', request);
    window.location.hash = '#/ai-settings';
    render(<App />);
    const user = userEvent.setup();
    await screen.findByDisplayValue('model-a');
    expect(screen.queryByText('Connected')).not.toBeInTheDocument();
    expect(screen.getByText('Saved, not tested yet')).toBeInTheDocument();
    const key = screen.getByLabelText('API key');
    expect(key).toHaveAttribute('type', 'password');
    expect(key).toHaveValue('');
    await user.type(key, 'test-credential-only');
    await user.click(screen.getByRole('button', { name: 'Save and test connection' }));
    await waitFor(() => expect(screen.getByLabelText('API key')).toHaveValue(''));
    expect(document.body.textContent).not.toContain('test-credential-only');
    const update = request.mock.calls.find(([, options]) => options?.method === 'PUT');
    expect(update?.[1]?.headers).toMatchObject({ 'X-PCB-Client': 'desktop-v1' });
    expect(JSON.parse(update?.[1]?.body as string)).toMatchObject({
      api_key: 'test-credential-only',
    });
  });
});
