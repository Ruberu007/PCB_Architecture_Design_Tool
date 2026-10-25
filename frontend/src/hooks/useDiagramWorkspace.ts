import { useEffect, useState, useCallback } from 'react';
import { diagramApi } from '../api/diagrams';
import type { DiagramWorkspace } from '../types/diagrams';
export function useDiagramWorkspace(projectId: string | null) {
  const [value, setValue] = useState<{ id: string; data: DiagramWorkspace } | null>(null);
  const [error, setError] = useState('');
  const [version, setVersion] = useState(0);
  const refresh = useCallback(() => setVersion((v) => v + 1), []);
  useEffect(() => {
    if (!projectId) return;
    const c = new AbortController();
    void diagramApi
      .load(projectId, c.signal)
      .then((data) => {
        if (c.signal.aborted) return;
        setValue({ id: projectId, data });
        setError('');
      })
      .catch((e) => {
        if (!c.signal.aborted) setError(e.message);
      });
    return () => c.abort();
  }, [projectId, version]);
  useEffect(() => {
    if (!value?.data.packages.some((p) => ['QUEUED', 'RUNNING'].includes(p.generation_status)))
      return;
    const timer = setTimeout(refresh, 1500);
    return () => clearTimeout(timer);
  }, [value, refresh]);
  return { data: value?.id === projectId ? value.data : null, error, refresh };
}
