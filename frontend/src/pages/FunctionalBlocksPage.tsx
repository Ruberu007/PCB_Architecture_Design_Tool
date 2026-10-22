import { useWorkspace } from '../hooks/workspace-context';
import { DemoFunctionalBlocksPage } from './DemoFunctionalBlocksPage';
import { FunctionalWorkbench } from '../components/functional/FunctionalWorkbench';
export function FunctionalBlocksPage() {
  const w = useWorkspace();
  if (w.isDemo) return <DemoFunctionalBlocksPage />;
  if (!w.project)
    return (
      <p className="engineering-note">
        Create or select a saved project to develop its functional architecture.
      </p>
    );
  return <FunctionalWorkbench key={w.project.id} projectId={w.project.id} />;
}
