import { apiRequest } from './client';
import type {
  ConfigView,
  ConnectionTest,
  ProviderConfig,
  ProviderInfo,
  ProbeKind,
} from '../types/ai';

export const aiApi = {
  providers: () => apiRequest<ProviderInfo[]>('/ai/providers'),
  configuration: () => apiRequest<ConfigView>('/ai/config'),
  save: (config: ProviderConfig, api_key: string, keep_api_key = false) =>
    apiRequest<ConfigView>('/ai/config', {
      method: 'PUT',
      body: { config, api_key, keep_api_key },
    }),
  remove: () => apiRequest<ConfigView>('/ai/config', { method: 'DELETE' }),
  usage: () => apiRequest<import('../types/ai').UsageTelemetry | null>('/ai/usage'),
  test: (kind: ProbeKind = 'TEXT', timeoutSeconds = 180) =>
    apiRequest<ConnectionTest>('/ai/test', {
      method: 'POST',
      body: { kind },
      signal: AbortSignal.timeout((timeoutSeconds + 5) * 1000),
    }),
};
