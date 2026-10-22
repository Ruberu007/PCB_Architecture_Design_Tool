import { describe, expect, it, vi } from 'vitest';
import { apiRequest } from '../api/client';
import { runtime } from '../config';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
describe('Central API transport', () => {
  it('uses the configured application URL, preserves errors, and does not invent success', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn().mockResolvedValue(
        new Response(
          JSON.stringify({
            error: { code: 'PROVIDER_AUTHENTICATION', message: 'Provider rejected the API key' },
          }),
          { status: 502 },
        ),
      ),
    );
    await expect(apiRequest('/ai/test', { method: 'POST' })).rejects.toMatchObject({
      code: 'PROVIDER_AUTHENTICATION',
      status: 502,
    });
    expect(fetch).toHaveBeenCalledWith(
      'https://backend.test/api/ai/test',
      expect.objectContaining({
        method: 'POST',
        headers: expect.objectContaining({ 'X-PCB-Client': 'desktop-v1' }),
        cache: 'no-store',
      }),
    );
  });
  it('prevents requests in static demo mode', async () => {
    runtime.demoMode = true;
    vi.stubGlobal('fetch', vi.fn());
    await expect(apiRequest('/ai/config')).rejects.toMatchObject({ code: 'DEMO_MODE' });
    expect(fetch).not.toHaveBeenCalled();
    runtime.demoMode = false;
  });
  it('reports network and unreadable response failures', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new Error('Network unavailable')));
    await expect(apiRequest('/projects')).rejects.toMatchObject({ code: 'NETWORK_ERROR' });
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(new Response('not json')));
    await expect(apiRequest('/projects')).rejects.toMatchObject({ code: 'INVALID_RESPONSE' });
  });
  it.each([null, 'upstream error', { error: null }, { error: { message: 42, code: [] } }])(
    'keeps malformed error envelopes within the API error contract: %j',
    async (body) => {
      vi.stubGlobal(
        'fetch',
        vi.fn().mockResolvedValue(new Response(JSON.stringify(body), { status: 502 })),
      );
      await expect(apiRequest('/ai/test', { method: 'POST' })).rejects.toMatchObject({
        name: 'ApiError',
        code: 'HTTP_ERROR',
        message: 'The request failed.',
        status: 502,
      });
    },
  );
});
