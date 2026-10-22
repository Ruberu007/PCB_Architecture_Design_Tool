import { useWorkspace } from '../hooks/workspace-context';
import { DemoPowerArchitecturePage } from './DemoPowerArchitecturePage';
import { PowerWorkbench } from '../components/power/PowerWorkbench';
export default function PowerArchitecturePage() {
  const w = useWorkspace();
  if (w.isDemo) return <DemoPowerArchitecturePage />;
  if (!w.project)
    return (
      <p className="engineering-note">
        Create or select a saved project to develop its power architecture.
      </p>
    );
  return <PowerWorkbench key={w.project.id} projectId={w.project.id} />;
}
