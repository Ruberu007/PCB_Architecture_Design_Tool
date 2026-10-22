import { useEffect, useRef, useState, useCallback } from 'react';
import { componentsApi } from '../api/components';
import { emptyComponents, type ComponentsWorkspace } from '../types/components';
export function useComponentsWorkspace(projectId: string | null) {
  const [current, setCurrent] = useState<{
    id: string;
    data: ComponentsWorkspace;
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
    void componentsApi
      .load(projectId, c.signal)
      .then((data) => {
        if (active) {
          setCurrent({ id: projectId, data, version });
          setError('');
        }
      })
      .catch((e) => {
        if (active) setError(e instanceof Error ? e.message : 'Could not load component research');
      });
    return () => {
      active = false;
      c.abort();
    };
  }, [projectId, version]);
  const refresh = useCallback(() => {
    setError('');
    setVersion((v) => v + 1);
  }, []);
  return {
    data: current?.id === projectId ? current.data : emptyComponents,
    error,
    loading: !!projectId && current?.id !== projectId && !error,
    busy: busy || (current?.id === projectId && current.version !== version && !error),
    refresh,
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
        setError(e instanceof Error ? e.message : 'Component operation failed');
        return false;
      } finally {
        operation.current = false;
        setBusy(false);
      }
    },
  };
}
