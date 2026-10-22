import { useState } from 'react';
import { UserCheck, X, Library } from 'lucide-react';
import { Link } from 'react-router-dom';
import { demoArchitectures, comparisonCriteria } from '../data/demo/workspace';
import { useWorkspace } from '../hooks/workspace-context';
import { DemoBoundary } from '../components/engineering/DemoBoundary';
import { StatusBadge } from '../components/common/StatusBadge';
import { Button } from '../components/common/Button';
import { Panel } from '../components/common/Panel';
import { DetailPanel } from '../components/common/DetailPanel';
export function DemoArchitectureComparisonPage() {
  return (
    <DemoBoundary feature="Architecture comparison">
      <ComparisonWorkspace />
    </DemoBoundary>
  );
}
function ComparisonWorkspace() {
  const workspace = useWorkspace();
  const [pending, setPending] = useState<string | null>(null);
  const candidates = demoArchitectures.filter((a) => workspace.comparisonIds.includes(a.id));
  return (
    <>
      <Panel
        title="Architecture tradeoffs"
        description="Compare 2–4 concepts. Unknown cost, power, and supply information stays unavailable."
        actions={
          <Button asChild>
            <Link to="/reference-architectures">
              <Library size={15} />
              Browse concepts
            </Link>
          </Button>
        }
      >
        <div className="comparison-picker">
          {demoArchitectures.map((a) => (
            <label key={a.id}>
              <input
                type="checkbox"
                checked={workspace.comparisonIds.includes(a.id)}
                disabled={!workspace.comparisonIds.includes(a.id) && candidates.length >= 4}
                onChange={(e) =>
                  workspace.setComparisonIds(
                    e.target.checked
                      ? [...workspace.comparisonIds, a.id]
                      : workspace.comparisonIds.filter((id) => id !== a.id),
                  )
                }
              />
              {a.name}
            </label>
          ))}
        </div>
        {candidates.length < 2 ? (
          <div className="empty-small">Choose at least two architectures above to compare.</div>
        ) : (
          <div className="table-scroll">
            <table className="comparison-table">
              <caption className="sr-only">Demo architecture comparison</caption>
              <thead>
                <tr>
                  <th scope="col">Engineering criterion</th>
                  {candidates.map((a) => (
                    <th scope="col" key={a.id}>
                      <div className="comparison-column-title">
                        <span className="mono">{a.id}</span>
                        <Button
                          variant="ghost"
                          size="icon"
                          aria-label={`Remove ${a.name}`}
                          onClick={() =>
                            workspace.setComparisonIds(
                              workspace.comparisonIds.filter((id) => id !== a.id),
                            )
                          }
                        >
                          <X size={13} />
                        </Button>
                      </div>
                      <h3>{a.name}</h3>
                      <div className="inline-badges">
                        {a.aiRecommended && <StatusBadge status="AI_RECOMMENDED" />}
                        {workspace.selectedArchitectureId === a.id && (
                          <StatusBadge status="SELECTED_BY_HUMAN" />
                        )}
                      </div>
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {comparisonCriteria.map((criterion) => (
                  <tr key={criterion}>
                    <th scope="row">{criterion}</th>
                    {candidates.map((a) => (
                      <td key={a.id}>
                        {a.criteria[criterion] || (
                          <span className="not-available">Not available</span>
                        )}
                      </td>
                    ))}
                  </tr>
                ))}
                <tr>
                  <th scope="row">Engineer decision</th>
                  {candidates.map((a) => (
                    <td key={a.id}>
                      <Button
                        variant={
                          workspace.selectedArchitectureId === a.id ? 'secondary' : 'primary'
                        }
                        disabled={workspace.selectedArchitectureId === a.id}
                        onClick={() => setPending(a.id)}
                      >
                        <UserCheck size={14} />
                        {workspace.selectedArchitectureId === a.id
                          ? 'Selected by engineer'
                          : 'Select architecture'}
                      </Button>
                    </td>
                  ))}
                </tr>
              </tbody>
            </table>
          </div>
        )}
      </Panel>
      <div className="engineering-note">
        <UserCheck size={16} />
        <span>
          AI recommendation is advisory. An explicit engineer action records a session-only demo
          selection and does not verify any architecture.
        </span>
      </div>
      <DetailPanel
        modal
        open={!!pending}
        onOpenChange={(open) => {
          if (!open) setPending(null);
        }}
        title="Select this demo architecture?"
        description="This records your explicit decision for the session. No production architecture is selected."
        footer={
          <>
            <Button onClick={() => setPending(null)}>Cancel</Button>
            <Button
              variant="primary"
              onClick={() => {
                if (pending) workspace.selectArchitecture(pending);
                setPending(null);
                workspace.notify(
                  'Demo architecture selected by engineer. Evidence and verification are unchanged.',
                );
              }}
            >
              <UserCheck size={14} />
              Confirm engineer selection
            </Button>
          </>
        }
      >
        <p>{demoArchitectures.find((a) => a.id === pending)?.name}</p>
        <StatusBadge status="UNVERIFIED" />
      </DetailPanel>
    </>
  );
}
