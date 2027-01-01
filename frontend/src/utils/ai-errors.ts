import type { ConnectionTest } from '../types/ai';

/** One clear action for each backend error code. Provider text is never shown. */
const help: Record<string, string> = {
  PROVIDER_AUTHENTICATION: 'Copy the whole key again and check that it belongs to this provider.',
  PROVIDER_NOT_FOUND: 'Check the spelling of the model name first.',
  PROVIDER_UNSUPPORTED_MODEL: 'Check the model name, and that your account can use this model.',
  PROVIDER_INSUFFICIENT_QUOTA: 'Add credit in your provider account, then test again.',
  PROVIDER_RATE_LIMITED: 'Wait one minute, then test again.',
  PROVIDER_CONNECTION: 'Check your internet connection and the API address.',
  PROVIDER_TIMEOUT: 'The provider was too slow. Try again, or choose a faster model.',
  PROVIDER_FORMAT_REJECTED: 'Open “Advanced settings” and choose another output mode.',
  INVALID_PROVIDER_CONFIG: 'Check the fields above.',
  NETWORK_ERROR: 'Check that the app’s server is running.',
};
export const aiErrorHelp = (code: string) => help[code] || '';

/** The same help for a finished connection test that the provider refused. */
export function aiStatusHelp(test: ConnectionTest): string {
  const code =
    test.status_code === 401 || test.status_code === 403
      ? 'PROVIDER_AUTHENTICATION'
      : test.status_code === 429
        ? 'PROVIDER_RATE_LIMITED'
        : test.error_code || '';
  if (test.status_code === 404)
    return 'Check the spelling of the model name. If it is correct, open “Advanced settings” and choose the other API protocol.';
  return aiErrorHelp(code);
}
