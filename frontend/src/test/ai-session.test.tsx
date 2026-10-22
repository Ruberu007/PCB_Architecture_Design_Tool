import { act, render, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import { AiSessionProvider } from '../hooks/AiSessionProvider';
import { useAi } from '../hooks/ai-context';
import type { ConfigView } from '../types/ai';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
const api = vi.hoisted(() => ({
  configuration: vi.fn(),
  providers: vi.fn(),
  save: vi.fn(),
  test: vi.fn(),
}));
vi.mock('../api/ai', () => ({ aiApi: api }));
function Observer({ observe }: { observe: (state: ReturnType<typeof useAi>) => void }) {
  const state = useAi();
  observe(state);
  return <span>{state.loading ? 'Loading' : state.connection}</span>;
}
describe('AI session operations', () => {
  it('prevents refresh from racing a credential update or connection probe', async () => {
    const config: ConfigView = {
      configured: true,
      config: { provider: 'OPENAI_COMPATIBLE', base_url: 'https://provider.test/v1', model: 'a' },
      has_api_key: true,
      persistence: 'session',
    };
    api.configuration.mockResolvedValue(config);
    api.providers.mockResolvedValue([{ provider: 'OPENAI_COMPATIBLE', available: true }]);
    let state!: ReturnType<typeof useAi>;
    render(
      <AiSessionProvider>
        <Observer
          observe={(value) => {
            state = value;
          }}
        />
      </AiSessionProvider>,
    );
    await screen.findByText('DISCONNECTED');
    let finishRefresh!: (value: ConfigView) => void;
    api.configuration.mockImplementationOnce(
      () =>
        new Promise<ConfigView>((resolve) => {
          finishRefresh = resolve;
        }),
    );
    let refresh!: Promise<void>;
    act(() => {
      refresh = state.refresh();
    });
    await waitFor(() => expect(state.loading).toBe(true));
    await expect(state.save(config.config!, 'test-only')).rejects.toThrow('already running');
    await expect(state.test()).rejects.toThrow('already running');
    await state.refresh();
    expect(api.configuration).toHaveBeenCalledTimes(2);
    expect(api.save).not.toHaveBeenCalled();
    expect(api.test).not.toHaveBeenCalled();
    await act(async () => {
      finishRefresh(config);
      await refresh;
    });
    expect(state.loading).toBe(false);
    expect(state.connection).toBe('DISCONNECTED');
  });
});
