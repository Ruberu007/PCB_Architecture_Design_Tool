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
export interface ProviderPreset {
  /** Filled in for the user. Empty when only the user knows it. */
  baseUrl: string;
  modelExample: string;
  needsKey: boolean;
  keyPage?: string;
  hint?: string;
}
export const providerPresets: Record<ProviderKind, ProviderPreset> = {
  OPENAI: {
    baseUrl: 'https://api.openai.com/v1',
    modelExample: 'gpt-6.2-astra',
    needsKey: true,
    keyPage: 'https://platform.openai.com/api-keys',
  },
  ANTHROPIC: {
    baseUrl: 'https://api.anthropic.com/v1',
    modelExample: 'claude-opus-5-6',
    needsKey: true,
    keyPage: 'https://platform.claude.com/settings/keys',
  },
  GOOGLE_GEMINI: {
    baseUrl: 'https://generativelanguage.googleapis.com/v1beta/openai',
    modelExample: 'gemini-3.8-flash',
    needsKey: true,
    keyPage: 'https://aistudio.google.com/apikey',
  },
  OPENROUTER: {
    baseUrl: 'https://openrouter.ai/api/v1',
    modelExample: 'provider/model-name',
    needsKey: true,
    keyPage: 'https://openrouter.ai/keys',
  },
  OLLAMA: {
    baseUrl: 'http://127.0.0.1:11434/v1',
    modelExample: 'a name from “ollama list”',
    needsKey: false,
    hint: 'Ollama runs on your computer. Start it before you test the connection. No key is needed.',
  },
  OPENAI_COMPATIBLE: {
    baseUrl: '',
    modelExample: 'the exact name from your provider',
    needsKey: false,
    hint: 'Use this for any other service with an OpenAI-compatible address.',
  },
  CUSTOM: { baseUrl: '', modelExample: '', needsKey: false },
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
