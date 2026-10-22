import { useWorkspace } from '../hooks/workspace-context';
import { DemoComponentsPage } from './DemoComponentsPage';
import { ComponentWorkbench } from '../components/components/ComponentWorkbench';
export function ComponentsPage() {
  const w = useWorkspace();
  if (w.isDemo) return <DemoComponentsPage />;
  if (!w.project)
    return <p className="engineering-note">Select a saved project for real component research.</p>;
  return <ComponentWorkbench key={w.project.id} projectId={w.project.id} />;
}
