import { useEffect, useRef, useState } from 'react';
import { researchApi } from '../api/research';
import {
  emptyResearch,
  researchActive,
  type ResearchWorkspace,
  type ResearchConfiguration,
} from '../types/research';
export function useResearchWorkspace(projectId: string) {
  const [snapshot, setSnapshot] = useState<{ id: string; data: ResearchWorkspace } | null>(null);
  const [failure, setFailure] = useState<{ id: string; message: string } | null>(null);
  const [config, setConfig] = useState<ResearchConfiguration | null>(null);
  const [version, setVersion] = useState(0);
  const [pending, setPending] = useState<string | null>(null);
  const current = useRef(projectId);
  const operation = useRef(false);
  useEffect(() => {
    current.current = projectId;
  }, [projectId]);
  useEffect(() => {
    const controller = new AbortController();
    let active = true;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const load = async () => {
      try {
        const data = await researchApi.list(projectId, controller.signal);
        if (!active) return;
        setSnapshot({ id: projectId, data });
        setFailure(null);
        if (researchActive(data)) timer = setTimeout(() => void load(), 1800);
      } catch (error) {
        if (active)
          setFailure({
            id: projectId,
            message: error instanceof Error ? error.message : 'Research could not be loaded.',
          });
      }
    };
    void load();
    void researchApi
      .config(controller.signal)
      .then((c) => {
        if (active) setConfig(c);
      })
      .catch(() => {});
    return () => {
      active = false;
      controller.abort();
      clearTimeout(timer);
    };
  }, [projectId, version]);
  const data = snapshot?.id === projectId ? snapshot.data : emptyResearch;
  const error = failure?.id === projectId ? failure.message : '';
  return {
    data,
    config,
    error,
    loading: snapshot?.id !== projectId && !error,
    busy: pending !== null || researchActive(data),
    pending,
    refresh: () => setVersion((v) => v + 1),
    run: async (label: string, action: () => Promise<unknown>) => {
      if (operation.current) return false;
      operation.current = true;
      setPending(label);
      try {
        await action();
        if (current.current === projectId) {
          setFailure(null);
          setVersion((v) => v + 1);
        }
        return true;
      } catch (error) {
        if (current.current === projectId)
          setFailure({
            id: projectId,
            message: error instanceof Error ? error.message : 'Research operation failed.',
          });
        return false;
      } finally {
        operation.current = false;
        setPending(null);
      }
    },
  };
}
export type ResearchState = ReturnType<typeof useResearchWorkspace>;
