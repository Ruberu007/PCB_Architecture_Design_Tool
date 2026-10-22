import { useWorkspace } from '../hooks/workspace-context';
import { DemoReferenceArchitecturesPage } from './DemoReferenceArchitecturesPage';
import { LiveResearchWorkspace } from '../components/research/ResearchWorkbench';
export function ReferenceArchitecturesPage() {
  const workspace = useWorkspace();
  if (workspace.isDemo) return <DemoReferenceArchitecturesPage />;
  if (!workspace.project)
    return (
      <p className="engineering-note">
        Create or select a saved project before researching reference architectures.
      </p>
    );
  return <LiveResearchWorkspace key={workspace.project.id} projectId={workspace.project.id} />;
}
