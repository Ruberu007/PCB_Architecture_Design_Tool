import { useCallback, useEffect, useRef, useState } from 'react';
import { selectionApi } from '../api/selection';
import type { SelectionWorkspace } from '../types/selection';
export function useSelectionWorkspace(projectId: string | null) {
  const [current, setCurrent] = useState<{
    id: string;
    version: number;
    data: SelectionWorkspace;
  } | null>(null);
  const [error, setError] = useState('');
  const [version, setVersion] = useState(0);
  const [working, setWorking] = useState(false);
  const operation = useRef(false);
  useEffect(() => {
    if (!projectId) return;
    let active = true;
    const controller = new AbortController();
    void selectionApi
      .load(projectId, controller.signal)
      .then((data) => {
        if (active) {
          setCurrent({ id: projectId, version, data });
          setError('');
        }
      })
      .catch((e) => {
        if (active)
          setError(e instanceof Error ? e.message : 'Could not load component selections');
      });
    return () => {
      active = false;
      controller.abort();
    };
  }, [projectId, version]);
  const refresh = useCallback(() => {
    setError('');
    setVersion((v) => v + 1);
  }, []);
  return {
    data: current?.id === projectId ? current.data : null,
    error,
    loading: !!projectId && current?.id !== projectId && !error,
    busy: working || (current?.id === projectId && current.version !== version && !error),
    refresh,
    run: async (fn: () => Promise<unknown>) => {
      if (operation.current) return false;
      operation.current = true;
      setWorking(true);
      setError('');
      try {
        await fn();
        setVersion((v) => v + 1);
        return true;
      } catch (e) {
        setError(e instanceof Error ? e.message : 'Selection operation failed');
        return false;
      } finally {
        operation.current = false;
        setWorking(false);
      }
    },
  };
}
