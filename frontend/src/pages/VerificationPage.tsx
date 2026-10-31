import { EngineeringState } from '../components/engineering/EngineeringState';
import { useSearchParams } from 'react-router-dom';
import { CompletenessWorkbench } from '../components/completeness/CompletenessWorkbench';
import { useWorkspace } from '../hooks/workspace-context';
import { DemoVerificationPage } from './DemoVerificationPage';
import { VerificationWorkbench } from '../components/verification/VerificationWorkbench';
export function VerificationPage() {
  const w = useWorkspace();
  const [params, setParams] = useSearchParams();
  const tab = params.get('view') === 'completeness' ? 'completeness' : 'requirements';
  const setTab = (value: string) => setParams(value === 'completeness' ? { view: value } : {});
  if (w.isDemo) return <DemoVerificationPage />;
  if (!w.project)
    return (
      <EngineeringState
        kind="empty"
        title="No verification workspace"
        to="/requirements"
        action="Open project requirements"
      >
        Select a saved project for requirement verification.
      </EngineeringState>
    );
  return (
    <>
      <div className="toolbar" role="tablist" aria-label="Verification workflows">
        <button
          role="tab"
          aria-selected={tab === 'requirements'}
          onClick={() => setTab('requirements')}
        >
          Requirement Verification
        </button>
        <button
          role="tab"
          aria-selected={tab === 'completeness'}
          onClick={() => setTab('completeness')}
        >
          Hardware Completeness
        </button>
      </div>
      {tab === 'requirements' ? (
        <VerificationWorkbench key={w.project.id} projectId={w.project.id} />
      ) : (
        <CompletenessWorkbench key={w.project.id} projectId={w.project.id} />
      )}
    </>
  );
}
