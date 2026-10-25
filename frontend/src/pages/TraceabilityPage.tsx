import { lazy, Suspense } from 'react';
import { useWorkspace } from '../hooks/workspace-context';
import { DemoTraceabilityPage } from './DemoTraceabilityPage';
const TraceabilityWorkbench = lazy(() =>
  import('../components/traceability/TraceabilityWorkbench').then((m) => ({
    default: m.TraceabilityWorkbench,
  })),
);
export function TraceabilityPage() {
  const w = useWorkspace();
  if (w.isDemo) return <DemoTraceabilityPage />;
  if (!w.project)
    return <p className="engineering-note">Select a saved project for engineering traceability.</p>;
  return (
    <Suspense fallback={<p className="engineering-note">Loading engineering traceability…</p>}>
      <TraceabilityWorkbench key={w.project.id} projectId={w.project.id} />
    </Suspense>
  );
}
