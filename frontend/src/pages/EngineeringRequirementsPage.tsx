import { useWorkspace } from '../hooks/workspace-context';
import { useRequirementWorkspace } from '../hooks/useRequirementWorkspace';
import { RequirementWorkbench } from '../components/requirements/RequirementWorkbench';
import { DemoEngineeringRequirementsPage } from './DemoEngineeringRequirementsPage';
export function EngineeringRequirementsPage() {
  const workspace = useWorkspace();
  const session = useRequirementWorkspace();
  if (workspace.isDemo) return <DemoEngineeringRequirementsPage />;
  if (!workspace.project)
    return (
      <p className="engineering-note">
        Create or select a saved project before adding engineering requirements.
      </p>
    );
  return <RequirementWorkbench session={session} register />;
}
