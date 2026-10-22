import { useCallback, useEffect, useRef, useState } from 'react';
import { requirementsApi } from '../api/requirements';
import { emptyRequirementWorkspace, type RequirementWorkspace } from '../types/requirements';
import { useWorkspace } from './workspace-context';
import { runtime } from '../config';
export function useRequirementState() {
  const workspace = useWorkspace();
  const projectId = !runtime.demoMode && !workspace.isDemo ? workspace.project?.id || null : null;
  const current = useRef(projectId);
  useEffect(() => {
    current.current = projectId;
  }, [projectId]);
  const [snapshot, setSnapshot] = useState<{ id: string | null; data: RequirementWorkspace }>({
    id: null,
    data: emptyRequirementWorkspace,
  });
  const [pending, setPending] = useState<string | null>(null);
  const [failure, setFailure] = useState<{ id: string | null; message: string }>({
    id: null,
    message: '',
  });
  const [refreshVersion, setRefreshVersion] = useState(0);
  const operation = useRef(false);
  useEffect(() => {
    if (!projectId) return;
    const controller = new AbortController();
    let active = true;
    void requirementsApi
      .list(projectId, controller.signal)
      .then((data) => {
        if (active) {
          setSnapshot({ id: projectId, data });
          setFailure({ id: projectId, message: '' });
        }
      })
      .catch((cause: unknown) => {
        if (active)
          setFailure({
            id: projectId,
            message: cause instanceof Error ? cause.message : 'Could not load requirements.',
          });
      });
    return () => {
      active = false;
      controller.abort();
    };
  }, [projectId, refreshVersion]);
  const run = useCallback(
    async (label: string, action: (id: string) => Promise<RequirementWorkspace>) => {
      if (
        !projectId ||
        operation.current ||
        (snapshot.id !== projectId && !(failure.id === projectId && failure.message))
      )
        return false;
      operation.current = true;
      setPending(label);
      setFailure({ id: projectId, message: '' });
      try {
        const data = await action(projectId);
        if (current.current === projectId) setSnapshot({ id: projectId, data });
        return true;
      } catch (cause) {
        if (current.current === projectId)
          setFailure({
            id: projectId,
            message: cause instanceof Error ? cause.message : 'Requirement operation failed.',
          });
        return false;
      } finally {
        operation.current = false;
        setPending(null);
      }
    },
    [projectId, snapshot.id, failure.id, failure.message],
  );
  const error = failure.id === projectId ? failure.message : '';
  const loading = !!projectId && snapshot.id !== projectId && !error;
  return {
    data: snapshot.id === projectId ? snapshot.data : emptyRequirementWorkspace,
    projectId,
    error,
    loading,
    loaded: snapshot.id === projectId && !!projectId,
    busy: pending !== null || loading,
    pending,
    run,
    refresh: () => {
      if (!operation.current) {
        setFailure({ id: projectId, message: '' });
        setSnapshot({ id: null, data: emptyRequirementWorkspace });
        setRefreshVersion((v) => v + 1);
      }
    },
  };
}
export type RequirementSession = ReturnType<typeof useRequirementState>;

export { useRequirementWorkspace } from './requirements-context';
