import { lazy, Suspense } from 'react';
import { useWorkspace } from '../hooks/workspace-context';
import DemoSystemDiagramPage from './DemoSystemDiagramPage';
const Workbench = lazy(() => import('../components/diagrams/SystemDiagramWorkbench'));
export default function SystemDiagramPage() {
  const w = useWorkspace();
  if (w.isDemo) return <DemoSystemDiagramPage />;
  if (!w.project) return <p>Select a saved project for system diagrams.</p>;
  return (
    <Suspense fallback={<p>Loading diagram workspace…</p>}>
      <Workbench key={w.project.id} projectId={w.project.id} />
    </Suspense>
  );
}
