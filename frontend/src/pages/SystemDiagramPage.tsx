import { EngineeringState } from '../components/engineering/EngineeringState';
import { lazy, Suspense } from 'react';
import { useWorkspace } from '../hooks/workspace-context';
import DemoSystemDiagramPage from './DemoSystemDiagramPage';
const Workbench = lazy(() => import('../components/diagrams/SystemDiagramWorkbench'));
export default function SystemDiagramPage({ packageOnly = false }: { packageOnly?: boolean }) {
  const w = useWorkspace();
  if (w.isDemo)
    return packageOnly ? (
      <EngineeringState
        kind="empty"
        title="No real final engineering package"
        to="/system-diagram"
        action="Explore labeled demonstration"
      >
        The demonstration has no approved engineering package. Select a saved local project to
        review backend baselines.
      </EngineeringState>
    ) : (
      <DemoSystemDiagramPage />
    );
  if (!w.project)
    return (
      <EngineeringState
        kind="empty"
        title="No engineering baseline selected"
        to="/requirements"
        action="Open project requirements"
      >
        Select a saved project to inspect diagrams and final packages.
      </EngineeringState>
    );
  return (
    <Suspense fallback={<p>Loading diagram workspace…</p>}>
      <Workbench key={w.project.id} projectId={w.project.id} packageOnly={packageOnly} />
    </Suspense>
  );
}
