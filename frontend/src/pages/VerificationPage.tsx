import { useState } from 'react';
import { CompletenessWorkbench } from '../components/completeness/CompletenessWorkbench';
import { useWorkspace } from '../hooks/workspace-context';
import { DemoVerificationPage } from './DemoVerificationPage';
import { VerificationWorkbench } from '../components/verification/VerificationWorkbench';
export function VerificationPage() {
  const w = useWorkspace();
  const [tab, setTab] = useState('requirements');
  if (w.isDemo) return <DemoVerificationPage />;
  if (!w.project)
    return <p className="engineering-note">Select a saved project for requirement verification.</p>;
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
