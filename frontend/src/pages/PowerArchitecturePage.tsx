import { EngineeringState } from '../components/engineering/EngineeringState';
import { useWorkspace } from '../hooks/workspace-context';
import { DemoPowerArchitecturePage } from './DemoPowerArchitecturePage';
import { PowerWorkbench } from '../components/power/PowerWorkbench';
export default function PowerArchitecturePage() {
  const w = useWorkspace();
  if (w.isDemo) return <DemoPowerArchitecturePage />;
  if (!w.project)
    return (
      <EngineeringState
        kind="empty"
        title="No project selected"
        to="/requirements"
        action="Capture project intent"
      >
        Create or select a saved project to develop its power architecture.
      </EngineeringState>
    );
  return <PowerWorkbench key={w.project.id} projectId={w.project.id} />;
}
