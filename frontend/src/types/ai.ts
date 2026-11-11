export type ProviderKind =
  | 'OPENAI'
  | 'ANTHROPIC'
  | 'GOOGLE_GEMINI'
  | 'OPENROUTER'
  | 'OLLAMA'
  | 'OPENAI_COMPATIBLE'
  | 'CUSTOM';
export type ApiMode = 'RESPONSES' | 'CHAT_COMPLETIONS';
export type ProbeKind = 'MODELS' | 'TEXT' | 'STRUCTURED';
export interface ProviderConfig {
  provider: ProviderKind;
  base_url: string;
  model: string;
  api_mode?: ApiMode;
  request_timeout_seconds?: number;
  test_max_output_tokens?: number;
  structured_output?: 'JSON_SCHEMA' | 'JSON_OBJECT' | 'UNSUPPORTED';
}
export interface ConfigView {
  configured: boolean;
  config: ProviderConfig | null;
  has_api_key: boolean;
  persistence: string;
}
export interface ProviderInfo {
  provider: ProviderKind;
  available: boolean;
}
export interface ConnectionTest {
  connected: boolean;
  message: string;
  kind?: ProbeKind;
  request_url?: string | null;
  method?: string | null;
  status_code?: number | null;
  response_body?: string | null;
  body_truncated?: boolean;
  error_code?: string | null;
  model_available?: boolean | null;
  models?: string[];
}
export type ConnectionState = 'DISCONNECTED' | 'TESTING' | 'CONNECTED' | 'CONFIGURATION_ERROR';
export const providerNames: Record<ProviderKind, string> = {
  OPENAI: 'OpenAI',
  ANTHROPIC: 'Anthropic',
  GOOGLE_GEMINI: 'Google Gemini',
  OPENROUTER: 'OpenRouter',
  OLLAMA: 'Ollama',
  OPENAI_COMPATIBLE: 'OpenAI-compatible',
  CUSTOM: 'Custom adapter',
};

export interface UsageTelemetry {
  model: string;
  request_status: string;
  usage: {
    prompt_tokens: number | null;
    completion_tokens: number | null;
    total_tokens: number | null;
  } | null;
}
