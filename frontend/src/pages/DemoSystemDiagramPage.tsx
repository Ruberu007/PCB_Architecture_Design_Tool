import { useState } from 'react';
import {
  demoSystemEdges,
  demoSystemNodes,
  demoBlocks,
  demoComponents,
} from '../data/demo/workspace';
import type { SystemNode } from '../types/domain';
import { useWorkspace } from '../hooks/workspace-context';
import { DemoBoundary } from '../components/engineering/DemoBoundary';
import { GraphCanvas } from '../components/diagrams/GraphCanvas';
import { StatusBadge } from '../components/common/StatusBadge';
import { DetailPanel } from '../components/common/DetailPanel';
export default function DemoSystemDiagramPage() {
  return (
    <DemoBoundary feature="System diagram">
      <Diagram />
    </DemoBoundary>
  );
}
function Diagram() {
  const [selected, setSelected] = useState<SystemNode | null>(null);
  const { decisions } = useWorkspace();
  const assigned = demoComponents.find(
    (c) => c.blockId === selected?.blockId && decisions[c.id] === 'SELECTED_BY_HUMAN',
  );
  return (
    <>
      <GraphCanvas
        title="Demo system architecture"
        nodes={demoSystemNodes}
        edges={demoSystemEdges}
        onNodeSelect={setSelected}
      />
      <DetailPanel
        open={!!selected}
        onOpenChange={(open) => {
          if (!open) setSelected(null);
        }}
        title={selected?.label || 'System node'}
        description="Demo diagram node — backend-generated graph data is not yet available."
      >
        {selected && (
          <>
            <StatusBadge status={selected.state} />
            <p>{selected.description}</p>
            <dl className="detail-dl">
              <div>
                <dt>Node ID / type</dt>
                <dd>
                  {selected.id} · {selected.kind.replaceAll('_', ' ')}
                </dd>
              </div>
              <div>
                <dt>Functional block</dt>
                <dd>{demoBlocks.find((b) => b.id === selected.blockId)?.name || 'Not linked'}</dd>
              </div>
              <div>
                <dt>Linked requirements</dt>
                <dd>
                  {demoBlocks.find((b) => b.id === selected.blockId)?.requirementIds.join(', ') ||
                    'None'}
                </dd>
              </div>
              <div>
                <dt>Engineer-selected candidate</dt>
                <dd>
                  {assigned?.label || 'Not selected'}
                  {assigned && <StatusBadge status="SELECTED_BY_HUMAN" />}
                </dd>
              </div>
            </dl>
            <h3>Connections</h3>
            <ul className="connection-list">
              {demoSystemEdges
                .filter((edge) => edge.source === selected.id || edge.target === selected.id)
                .map((edge) => (
                  <li key={edge.id}>
                    <span className="mono">{edge.interface}</span> {edge.source} → {edge.target}
                    <small>{edge.label}</small>
                  </li>
                ))}
            </ul>
            <small className="muted">
              Proposed interfaces are unverified. Export is reserved for a future graph-data
              integration.
            </small>
          </>
        )}
      </DetailPanel>
    </>
  );
}
