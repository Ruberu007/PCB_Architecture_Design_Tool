import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react';
import { aiApi } from '../api/ai';
import { runtime } from '../config';
import type {
  ConfigView,
  ConnectionState,
  ProviderConfig,
  ProviderInfo,
  ConnectionTest,
  ProbeKind,
} from '../types/ai';
import { AiContext } from './ai-context';

export function AiSessionProvider({ children }: { children: ReactNode }) {
  const [config, setConfig] = useState<ConfigView | null>(null);
  const [providers, setProviders] = useState<ProviderInfo[]>([]);
  const [connection, setConnection] = useState<ConnectionState>('DISCONNECTED');
  const [loading, setLoading] = useState(!runtime.demoMode);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [diagnostics, setDiagnostics] = useState<ConnectionTest | null>(null);
  const [textTestPassed, setTextTestPassed] = useState(false);
  const operation = useRef(false);
  /** Read by a test that starts right after a save, before React renders again. */
  const timeout = useRef(180);
  const refresh = useCallback(async () => {
    if (runtime.demoMode || operation.current) return;
    operation.current = true;
    setLoading(true);
    setError('');
    try {
      const [saved, available] = await Promise.all([aiApi.configuration(), aiApi.providers()]);
      setConfig(saved);
      timeout.current = saved.config?.request_timeout_seconds || 180;
      setProviders(available);
      setConnection('DISCONNECTED');
      setDiagnostics(null);
      setTextTestPassed(false);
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
        timeout.current = saved.config?.request_timeout_seconds || 180;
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
      timeout.current = input.request_timeout_seconds || 180;
      setConnection('DISCONNECTED');
      setDiagnostics(null);
      setTextTestPassed(false);
    } catch (cause) {
      setConnection('CONFIGURATION_ERROR');
      throw cause;
    } finally {
      operation.current = false;
      setBusy(false);
    }
  }
  async function test(kind: ProbeKind = 'TEXT') {
    if (loading || operation.current)
      throw new Error('Please wait. Another AI action is still running.');
    operation.current = true;
    setBusy(true);
    setError('');
    const previousConnection = connection;
    setConnection('TESTING');
    setDiagnostics(null);
    if (kind === 'TEXT') setTextTestPassed(false);
    try {
      const result = await aiApi.test(kind, timeout.current);
      setDiagnostics(result);
      if (kind === 'TEXT') setTextTestPassed(result.connected);
      setConnection(
        kind === 'MODELS' ? previousConnection : result.connected ? 'CONNECTED' : 'DISCONNECTED',
      );
      return result;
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
      value={{
        config,
        providers,
        connection,
        loading,
        busy,
        error,
        refresh,
        save,
        test,
        diagnostics,
        textTestPassed,
      }}
    >
      {children}
    </AiContext.Provider>
  );
}
