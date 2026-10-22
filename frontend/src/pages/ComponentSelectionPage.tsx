import { useWorkspace } from '../hooks/workspace-context';
import { DemoSelectionPage } from './DemoSelectionPage';
import { SelectionWorkbench } from '../components/selection/SelectionWorkbench';
export function ComponentSelectionPage() {
  const w = useWorkspace();
  if (w.isDemo) return <DemoSelectionPage />;
  if (!w.project)
    return (
      <p className="engineering-note">Select a saved project for human component selection.</p>
    );
  return <SelectionWorkbench key={w.project.id} projectId={w.project.id} />;
}
