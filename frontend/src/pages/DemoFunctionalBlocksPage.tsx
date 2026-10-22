import { useState } from 'react';
import { Grid2X2, List, Boxes } from 'lucide-react';
import { demoBlocks, demoComponents } from '../data/demo/workspace';
import { useWorkspace } from '../hooks/workspace-context';
import { DemoBoundary } from '../components/engineering/DemoBoundary';
import { Panel, Metric } from '../components/common/Panel';
import { Button } from '../components/common/Button';
import { StatusBadge } from '../components/common/StatusBadge';
import { DataTable } from '../components/common/DataTable';
export function DemoFunctionalBlocksPage() {
  return (
    <DemoBoundary feature="Functional blocks">
      <BlockWorkspace />
    </DemoBoundary>
  );
}
function BlockWorkspace() {
  const { decisions } = useWorkspace();
  const [view, setView] = useState<'visual' | 'table'>('visual');
  const assigned = (id: string) =>
    demoComponents.find((c) => c.blockId === id && decisions[c.id] === 'SELECTED_BY_HUMAN');
  return (
    <>
      <div className="metrics-row">
        <Metric label="Required blocks" value={demoBlocks.filter((b) => b.required).length} />
        <Metric label="Optional blocks" value={demoBlocks.filter((b) => !b.required).length} />
        <Metric
          label="Missing functions"
          value={demoBlocks.filter((b) => b.status === 'MISSING').length}
          tone="metric-amber"
        />
        <Metric
          label="Engineer-assigned blocks"
          value={demoBlocks.filter((b) => assigned(b.id)).length}
          tone="metric-blue"
        />
      </div>
      <Panel
        title="System functions"
        description="Assigning a component does not complete or verify a functional block."
        actions={
          <div className="segmented-control">
            <Button
              size="small"
              variant={view === 'visual' ? 'primary' : 'ghost'}
              onClick={() => setView('visual')}
              aria-pressed={view === 'visual'}
            >
              <Grid2X2 size={14} />
              Visual
            </Button>
            <Button
              size="small"
              variant={view === 'table' ? 'primary' : 'ghost'}
              onClick={() => setView('table')}
              aria-pressed={view === 'table'}
            >
              <List size={14} />
              Table
            </Button>
          </div>
        }
      >
        {view === 'visual' ? (
          <div className="block-grid">
            {demoBlocks.map((b) => (
              <article
                key={b.id}
                className={`block-card ${b.status === 'MISSING' ? 'block-missing' : ''}`}
              >
                <div className="block-card-top">
                  <Boxes size={19} />
                  <span className="mono muted">{b.id}</span>
                  <StatusBadge status={b.status} />
                </div>
                <h3>{b.name}</h3>
                <p>{b.purpose}</p>
                <dl className="compact-dl">
                  <div>
                    <dt>Role</dt>
                    <dd>{b.required ? 'Required' : 'Optional'}</dd>
                  </div>
                  <div>
                    <dt>Requirements</dt>
                    <dd>{b.requirementIds.join(', ') || 'None linked'}</dd>
                  </div>
                  <div>
                    <dt>Component</dt>
                    <dd>{assigned(b.id)?.label || 'Not assigned'}</dd>
                  </div>
                </dl>
                {assigned(b.id) && <StatusBadge status="SELECTED_BY_HUMAN" />}
              </article>
            ))}
          </div>
        ) : (
          <DataTable
            rows={demoBlocks}
            caption="Demo functional block register"
            columns={[
              { key: 'id', title: 'Block ID', render: (b) => <span className="mono">{b.id}</span> },
              { key: 'name', title: 'Name', render: (b) => <strong>{b.name}</strong> },
              {
                key: 'purpose',
                title: 'Purpose',
                className: 'cell-wide',
                render: (b) => b.purpose,
              },
              {
                key: 'required',
                title: 'Role',
                render: (b) => (b.required ? 'Required' : 'Optional'),
              },
              { key: 'status', title: 'Status', render: (b) => <StatusBadge status={b.status} /> },
              {
                key: 'requirements',
                title: 'Linked requirements',
                render: (b) => b.requirementIds.join(', ') || 'None',
              },
              {
                key: 'component',
                title: 'Component assigned',
                render: (b) => assigned(b.id)?.label || 'Not assigned',
              },
            ]}
          />
        )}
      </Panel>
    </>
  );
}
