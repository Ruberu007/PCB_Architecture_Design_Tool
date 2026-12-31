import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react';
import { aiApi } from '../api/ai';
import { runtime } from '../config';
import type { ConfigView, ConnectionState, ProviderConfig, ProviderInfo } from '../types/ai';
import { AiContext } from './ai-context';

export function AiSessionProvider({ children }: { children: ReactNode }) {
  const [config, setConfig] = useState<ConfigView | null>(null);
  const [providers, setProviders] = useState<ProviderInfo[]>([]);
  const [connection, setConnection] = useState<ConnectionState>('DISCONNECTED');
  const [loading, setLoading] = useState(!runtime.demoMode);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const operation = useRef(false);
  const refresh = useCallback(async () => {
    if (runtime.demoMode || operation.current) return;
    operation.current = true;
    setLoading(true);
    setError('');
    try {
      const [saved, available] = await Promise.all([aiApi.configuration(), aiApi.providers()]);
      setConfig(saved);
      setProviders(available);
      setConnection('DISCONNECTED');
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not load AI settings.');
      setConnection('CONFIGURATION_ERROR');
    } finally {
      operation.current = false;
      setLoading(false);
    }
  }, []);
  useEffect(() => {
    if (runtime.demoMode) return;
    let active = true;
    void Promise.all([aiApi.configuration(), aiApi.providers()])
      .then(([saved, available]) => {
        if (!active) return;
        setConfig(saved);
        setProviders(available);
      })
      .catch((cause: unknown) => {
        if (!active) return;
        setError(cause instanceof Error ? cause.message : 'Could not load AI settings.');
        setConnection('CONFIGURATION_ERROR');
      })
      .finally(() => {
        if (active) setLoading(false);
      });
    return () => {
      active = false;
    };
  }, []);

  async function save(input: ProviderConfig, key: string, keepKey = false) {
    if (loading || operation.current)
      throw new Error('Please wait. Another AI action is still running.');
    operation.current = true;
    setBusy(true);
    setError('');
    try {
      setConfig(await aiApi.save(input, key, keepKey));
      setConnection('DISCONNECTED');
    } catch (cause) {
      setConnection('CONFIGURATION_ERROR');
      throw cause;
    } finally {
      operation.current = false;
      setBusy(false);
    }
  }
  async function test() {
    if (loading || operation.current)
      throw new Error('Please wait. Another AI action is still running.');
    operation.current = true;
    setBusy(true);
    setError('');
    setConnection('TESTING');
    try {
      const result = await aiApi.test();
      setConnection(result.connected ? 'CONNECTED' : 'DISCONNECTED');
      return result.message;
    } catch (cause) {
      setConnection('CONFIGURATION_ERROR');
      throw cause;
    } finally {
      operation.current = false;
      setBusy(false);
    }
  }
  return (
    <AiContext.Provider
      value={{ config, providers, connection, loading, busy, error, refresh, save, test }}
    >
      {children}
    </AiContext.Provider>
  );
}
