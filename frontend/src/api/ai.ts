import { apiRequest } from './client';
import type { ConfigView, ConnectionTest, ProviderConfig, ProviderInfo } from '../types/ai';

export const aiApi = {
  providers: () => apiRequest<ProviderInfo[]>('/ai/providers'),
  configuration: () => apiRequest<ConfigView>('/ai/config'),
  /** `keep_api_key` reuses the stored key. The backend allows it only for the same address. */
  save: (config: ProviderConfig, api_key: string, keep_api_key = false) =>
    apiRequest<ConfigView>('/ai/config', {
      method: 'PUT',
      body: { config, api_key, keep_api_key },
    }),
  usage: () => apiRequest<import('../types/ai').UsageTelemetry | null>('/ai/usage'),
  test: () => apiRequest<ConnectionTest>('/ai/test', { method: 'POST' }),
};
