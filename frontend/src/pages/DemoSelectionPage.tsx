import { useState } from 'react';
import { UserCheck, X, RefreshCw, Info } from 'lucide-react';
import { demoBlocks, demoComponents } from '../data/demo/workspace';
import { useWorkspace } from '../hooks/workspace-context';
import type { ComponentCandidate } from '../types/domain';
import { DemoBoundary } from '../components/engineering/DemoBoundary';
import { ComponentDetails } from '../components/engineering/ComponentDetails';
import { Panel } from '../components/common/Panel';
import { Button } from '../components/common/Button';
import { StatusBadge } from '../components/common/StatusBadge';
import { DetailPanel } from '../components/common/DetailPanel';
export function DemoSelectionPage() {
  return (
    <DemoBoundary feature="Human component selection">
      <SelectionWorkspace />
    </DemoBoundary>
  );
}
function SelectionWorkspace() {
  const workspace = useWorkspace();
  const [pending, setPending] = useState<ComponentCandidate | null>(null);
  const [details, setDetails] = useState<ComponentCandidate | null>(null);
  const groups = demoBlocks.filter((b) => demoComponents.some((c) => c.blockId === b.id));
  return (
    <>
      <div className="engineering-note">
        <UserCheck size={17} />
        <span>
          Only you can select a component. This demo records one choice per functional block for the
          current session. A selection never verifies specifications.
        </span>
      </div>
      {groups.map((block) => {
        const candidates = demoComponents.filter((c) => c.blockId === block.id);
        return (
          <Panel
            key={block.id}
            title={block.name.toUpperCase()}
            description={`${block.id} · ${block.purpose}`}
            className="selection-panel"
            actions={<span className="muted">{candidates.length} candidates</span>}
          >
            <div className="table-scroll">
              <table className="selection-table">
                <caption className="sr-only">Demo {block.name} candidate comparison</caption>
                <thead>
                  <tr>
                    <th scope="col">Specification</th>
                    {candidates.map((c) => (
                      <th
                        scope="col"
                        key={c.id}
                        className={
                          workspace.decisions[c.id] === 'SELECTED_BY_HUMAN' ? 'selected-column' : ''
                        }
                      >
                        <span className="mono muted">{c.id}</span>
                        <h3>{c.label}</h3>
                        <div className="badge-stack">
                          {c.aiRecommended && <StatusBadge status="AI_RECOMMENDED" />}
                          {workspace.decisions[c.id] && (
                            <StatusBadge status={workspace.decisions[c.id]} />
                          )}
                        </div>
                      </th>
                    ))}
                  </tr>
                </thead>
                <tbody>
                  {[
                    'Manufacturer',
                    'Part number',
                    'Package',
                    'Supply voltage',
                    'Key interfaces',
                    'Datasheet',
                    'Availability',
                    'Verification',
                  ].map((criterion) => (
                    <tr key={criterion}>
                      <th scope="row">{criterion}</th>
                      {candidates.map((c) => (
                        <td
                          key={c.id}
                          className={
                            workspace.decisions[c.id] === 'SELECTED_BY_HUMAN'
                              ? 'selected-column'
                              : ''
                          }
                        >
                          {criterion === 'Key interfaces' ? (
                            <>
                              {c.interfaces.join(', ') || 'Not available'}
                              <small>Demo · unverified</small>
                            </>
                          ) : criterion === 'Verification' ? (
                            <StatusBadge status={c.verificationState} />
                          ) : (
                            <span className="not-available">Not available</span>
                          )}
                        </td>
                      ))}
                    </tr>
                  ))}
                  <tr>
                    <th scope="row">Engineer actions</th>
                    {candidates.map((c) => (
                      <td
                        key={c.id}
                        className={
                          workspace.decisions[c.id] === 'SELECTED_BY_HUMAN' ? 'selected-column' : ''
                        }
                      >
                        <div className="selection-actions">
                          <Button
                            variant="primary"
                            disabled={workspace.decisions[c.id] === 'SELECTED_BY_HUMAN'}
                            onClick={() => setPending(c)}
                          >
                            <UserCheck size={14} />
                            {workspace.decisions[c.id] === 'SELECTED_BY_HUMAN'
                              ? 'Selected by engineer'
                              : 'Select component'}
                          </Button>
                          <Button
                            size="small"
                            onClick={() =>
                              workspace.decideComponent(c.id, c.blockId, 'REJECTED_BY_HUMAN')
                            }
                            disabled={workspace.decisions[c.id] === 'REJECTED_BY_HUMAN'}
                          >
                            <X size={13} />
                            Reject
                          </Button>
                          <Button variant="ghost" size="small" onClick={() => setDetails(c)}>
                            <Info size={13} />
                            Details
                          </Button>
                        </div>
                      </td>
                    ))}
                  </tr>
                </tbody>
              </table>
            </div>
            <div className="panel-bottom">
              <Button
                size="small"
                onClick={() =>
                  workspace.notify(
                    `Alternative request noted for ${block.name} in this demo session. Candidate research is not connected.`,
                  )
                }
              >
                <RefreshCw size={14} />
                Request alternative
              </Button>
              <span className="muted">No real component is selected in this fixture.</span>
            </div>
          </Panel>
        );
      })}
      <DetailPanel
        modal
        open={!!pending}
        onOpenChange={(open) => {
          if (!open) setPending(null);
        }}
        title="Confirm engineer selection"
        description="Session-only demo decision. Unknown specifications and evidence remain unchanged."
        footer={
          <>
            <Button onClick={() => setPending(null)}>Cancel</Button>
            <Button
              variant="primary"
              onClick={() => {
                if (pending)
                  workspace.decideComponent(pending.id, pending.blockId, 'SELECTED_BY_HUMAN');
                workspace.notify(
                  'Demo component selected by engineer. Other selections in this block were cleared; verification is unchanged.',
                );
                setPending(null);
              }}
            >
              <UserCheck size={14} />
              Confirm selection
            </Button>
          </>
        }
      >
        <p>{pending?.label}</p>
        <StatusBadge status={pending?.verificationState || 'UNVERIFIED'} />
      </DetailPanel>
      <DetailPanel
        open={!!details}
        onOpenChange={(open) => {
          if (!open) setDetails(null);
        }}
        title={details?.label || 'Candidate'}
        description="Synthetic candidate specifications."
      >
        {details && <ComponentDetails candidate={details} />}
      </DetailPanel>
    </>
  );
}
