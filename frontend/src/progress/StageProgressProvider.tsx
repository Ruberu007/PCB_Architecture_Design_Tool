import { useEffect, useMemo, useState, type ReactNode } from 'react';
import { useLocation } from 'react-router-dom';
import { comparisonApi } from '../api/comparison';
import { completenessApi } from '../api/completeness';
import { componentsApi } from '../api/components';
import { diagramApi } from '../api/diagrams';
import { functionalApi } from '../api/functional';
import { powerApi } from '../api/power';
import { requirementsApi } from '../api/requirements';
import { selectionApi } from '../api/selection';
import { traceabilityApi } from '../api/traceability';
import { verificationApi } from '../api/verification';
import { SAVED_EVENT } from '../api/client';
import { runtime } from '../config';
import { useWorkspace } from '../hooks/workspace-context';
import { emptyProgress, ProgressContext } from './progress-context';
import { nextStep, stageStatuses, type ProgressData } from './stages';

const REFRESH_DELAY = 300;
const none: ProgressData = {
  requirements: null,
  comparison: null,
  functional: null,
  power: null,
  components: null,
  selection: null,
  verification: null,
  completeness: null,
  traceability: null,
  diagrams: null,
};

async function load(id: string, signal: AbortSignal): Promise<ProgressData> {
  const value = <T,>(request: Promise<T>) => request.catch(() => null);
  const [
    requirements,
    comparison,
    functional,
    power,
    components,
    selection,
    verification,
    completeness,
    traceability,
    diagrams,
  ] = await Promise.all([
    value(requirementsApi.list(id, signal)),
    value(comparisonApi.load(id, signal)),
    value(functionalApi.load(id, signal)),
    value(powerApi.load(id, signal)),
    value(componentsApi.load(id, signal)),
    value(selectionApi.load(id, signal)),
    value(verificationApi.load(id, signal)),
    value(completenessApi.load(id, signal)),
    value(traceabilityApi.load(id, signal)),
    value(diagramApi.load(id, signal)),
  ]);
  return {
    requirements,
    comparison,
    functional,
    power,
    components,
    selection,
    verification,
    completeness,
    traceability,
    diagrams,
  };
}

/** Reads the existing workspaces to show progress. Reloads after a save and on page changes. */
export function StageProgressProvider({ children }: { children: ReactNode }) {
  const { project, isDemo, loading: projectsLoading, error } = useWorkspace();
  const { pathname } = useLocation();
  const live = !runtime.demoMode && !isDemo;
  const projectId = live ? project?.id || null : null;
  const [snapshot, setSnapshot] = useState<{ id: string; data: ProgressData } | null>(null);
  const [saves, setSaves] = useState(0);
  useEffect(() => {
    const saved = () => setSaves((v) => v + 1);
    window.addEventListener(SAVED_EVENT, saved);
    return () => window.removeEventListener(SAVED_EVENT, saved);
  }, []);
  useEffect(() => {
    if (!projectId) return;
    const controller = new AbortController();
    const timer = window.setTimeout(() => {
      void load(projectId, controller.signal).then((data) => {
        if (!controller.signal.aborted) setSnapshot({ id: projectId, data });
      });
    }, REFRESH_DELAY);
    return () => {
      window.clearTimeout(timer);
      controller.abort();
    };
  }, [projectId, saves, pathname]);

  const value = useMemo(() => {
    // Without a project list we cannot tell whether a project exists.
    if (!live || projectsLoading || (error && !project)) return emptyProgress;
    if (!projectId) {
      const statuses = stageStatuses(false, none);
      return { statuses, next: nextStep(statuses, none), loading: false };
    }
    if (snapshot?.id !== projectId) return { ...emptyProgress, loading: true };
    const statuses = stageStatuses(true, snapshot.data);
    return { statuses, next: nextStep(statuses, snapshot.data), loading: false };
  }, [live, projectsLoading, error, project, projectId, snapshot]);
  return <ProgressContext.Provider value={value}>{children}</ProgressContext.Provider>;
}
