import { apiRequest } from './client';
import type { ConfigView, ConnectionTest, ProviderConfig, ProviderInfo } from '../types/ai';

export const aiApi = {
  providers: () => apiRequest<ProviderInfo[]>('/ai/providers'),
  configuration: () => apiRequest<ConfigView>('/ai/config'),
  save: (config: ProviderConfig, api_key: string) =>
    apiRequest<ConfigView>('/ai/config', { method: 'PUT', body: { config, api_key } }),
  test: () => apiRequest<ConnectionTest>('/ai/test', { method: 'POST' }),
};
