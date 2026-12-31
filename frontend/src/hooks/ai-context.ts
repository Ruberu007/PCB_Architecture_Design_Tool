import { createContext, useContext } from 'react';
import type { ConfigView, ConnectionState, ProviderConfig, ProviderInfo } from '../types/ai';
export interface AiState {
  config: ConfigView | null;
  providers: ProviderInfo[];
  connection: ConnectionState;
  error: string;
  loading: boolean;
  busy: boolean;
  refresh: () => Promise<void>;
  save: (config: ProviderConfig, key: string, keepKey?: boolean) => Promise<void>;
  test: () => Promise<string>;
}
export const AiContext = createContext<AiState | null>(null);
export function useAi() {
  const value = useContext(AiContext);
  if (!value) throw new Error('AI provider context is missing');
  return value;
}
