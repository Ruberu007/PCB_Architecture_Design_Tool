import { useState } from 'react';
import { BatteryCharging, AlertTriangle } from 'lucide-react';
import { demoPowerEdges, demoPowerNodes, demoRails } from '../data/demo/workspace';
import type { SystemNode } from '../types/domain';
import { DemoBoundary } from '../components/engineering/DemoBoundary';
import { GraphCanvas } from '../components/diagrams/GraphCanvas';
import { Panel, Metric } from '../components/common/Panel';
import { DataTable } from '../components/common/DataTable';
import { StatusBadge } from '../components/common/StatusBadge';
import { DetailPanel } from '../components/common/DetailPanel';
import { formatValue } from '../utils/format';
const powerFields = [
  { key: 'inputVoltage', label: 'Input voltage' },
  { key: 'outputVoltage', label: 'Output voltage' },
  { key: 'expectedCurrent', label: 'Expected current' },
  { key: 'peakCurrent', label: 'Peak current' },
  { key: 'efficiency', label: 'Efficiency' },
  { key: 'maximumCurrent', label: 'Maximum current' },
  { key: 'powerMargin', label: 'Power margin' },
  { key: 'powerDissipation', label: 'Power dissipation' },
] as const;
export function DemoPowerArchitecturePage() {
  return (
    <DemoBoundary feature="Power architecture">
      <PowerWorkspace />
    </DemoBoundary>
  );
}
function PowerWorkspace() {
  const [selected, setSelected] = useState<SystemNode | null>(null);
  const rail = demoRails.find((r) => r.blockId === selected?.blockId);
  return (
    <>
      <div className="metrics-row power-summary">
        {[
          'Estimated average power',
          'Estimated peak power',
          'Battery capacity',
          'Estimated runtime',
        ].map((label) => (
          <Metric key={label} label={label} value="—" detail="Not available · no calculation run" />
        ))}
        <Metric
          label="Power review warnings"
          value="3"
          detail="Demo review topics"
          tone="metric-amber"
        />
      </div>
      <div className="engineering-note">
        <BatteryCharging size={17} />
        <span>
          No LLM or production electrical calculation is performed. The 3.3 V label is an
          illustrative requirement target; regulator ratings and loads are unavailable.
        </span>
      </div>
      <GraphCanvas
        title="Demo power tree"
        nodes={demoPowerNodes}
        edges={demoPowerEdges}
        onNodeSelect={setSelected}
        powerOnly
      />
      <Panel
        title="Power rails"
        description="Unknown inputs prevent capacity, margin, dissipation, and runtime analysis."
      >
        <DataTable
          rows={demoRails}
          caption="Demo power rail register"
          columns={[
            {
              key: 'name',
              title: 'Rail',
              render: (r) => (
                <>
                  <strong>{r.name}</strong>
                  <small className="mono">{r.id}</small>
                </>
              ),
            },
            ...powerFields.map(({ key, label }) => ({
              key,
              title: label,
              render: (r: (typeof demoRails)[number]) => (
                <>
                  <span className={r[key].value === null ? 'not-available' : ''}>
                    {formatValue(r[key])}
                  </span>
                  {r[key].value !== null && <small>Target · unverified</small>}
                </>
              ),
            })),
            {
              key: 'state',
              title: 'Verification status',
              render: (r) => <StatusBadge status={r.verificationState} />,
            },
          ]}
        />
      </Panel>
      <Panel title="Power review topics" actions={<AlertTriangle size={17} />}>
        <ul className="warning-list">
          <li>Cellular peak current and supply requirements need manufacturer evidence.</li>
          <li>Battery capacity, discharge limits, and protection requirements are missing.</li>
          <li>Regulator headroom and total power budget have not been evaluated.</li>
        </ul>
      </Panel>
      <DetailPanel
        open={!!selected}
        onOpenChange={(open) => {
          if (!open) setSelected(null);
        }}
        title={selected?.label || 'Power node'}
        description="Illustrative power node. Values without evidence stay unavailable or unverified."
      >
        {selected && (
          <>
            <StatusBadge status={selected.state} />
            <p>{selected.description}</p>
            <dl className="detail-dl">
              {powerFields.map(({ key, label }) => (
                <div key={key}>
                  <dt>{label}</dt>
                  <dd>
                    {rail ? formatValue(rail[key]) : 'Not available'}{' '}
                    <StatusBadge status={rail?.[key].state || 'NOT_AVAILABLE'} />
                  </dd>
                </div>
              ))}
            </dl>
            <small className="muted">
              No deterministic power model has run. A diagram connection does not establish
              electrical compatibility.
            </small>
          </>
        )}
      </DetailPanel>
    </>
  );
}
