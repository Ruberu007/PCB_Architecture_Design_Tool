import { useWorkspace } from '../hooks/workspace-context';
import { DemoArchitectureComparisonPage } from './DemoArchitectureComparisonPage';
import { ComparisonWorkbench } from '../components/comparison/ComparisonWorkbench';
export function ArchitectureComparisonPage() {
  const w = useWorkspace();
  if (w.isDemo) return <DemoArchitectureComparisonPage />;
  if (!w.project)
    return (
      <p className="engineering-note">
        Create or select a saved project before comparing system architectures.
      </p>
    );
  return <ComparisonWorkbench key={w.project.id} projectId={w.project.id} />;
}
