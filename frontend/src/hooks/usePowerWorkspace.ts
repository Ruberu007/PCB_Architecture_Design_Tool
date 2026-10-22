import { useEffect, useRef, useState } from 'react';
import { powerApi } from '../api/power';
import { emptyPower, type PowerWorkspace } from '../types/power';
export function usePowerWorkspace(projectId: string | null) {
  const [current, setCurrent] = useState<{
    id: string;
    data: PowerWorkspace;
    version: number;
  } | null>(null);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  const [version, setVersion] = useState(0);
  const operation = useRef(false);
  useEffect(() => {
    if (!projectId) return;
    let active = true;
    const c = new AbortController();
    void powerApi
      .load(projectId, c.signal)
      .then((data) => {
        if (active) {
          setCurrent({ id: projectId, data, version });
          setError('');
        }
      })
      .catch((e) => {
        if (active) setError(e instanceof Error ? e.message : 'Could not load power architecture');
      });
    return () => {
      active = false;
      c.abort();
    };
  }, [projectId, version]);
  return {
    data: current?.id === projectId ? current.data : emptyPower,
    error,
    loading: !!projectId && current?.id !== projectId && !error,
    busy: busy || (current?.id === projectId && current.version !== version && !error),
    refresh: () => {
      setError('');
      setVersion((v) => v + 1);
    },
    run: async (fn: () => Promise<unknown>) => {
      if (operation.current) return false;
      operation.current = true;
      setBusy(true);
      setError('');
      try {
        await fn();
        setVersion((v) => v + 1);
        return true;
      } catch (e) {
        setError(e instanceof Error ? e.message : 'Power operation failed');
        return false;
      } finally {
        operation.current = false;
        setBusy(false);
      }
    },
  };
}
