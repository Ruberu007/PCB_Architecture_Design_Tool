import { useState } from 'react';
import { GitBranch, ArrowRight } from 'lucide-react';
import {
  demoBlocks,
  demoComponents,
  demoEvidence,
  demoTraceability,
  demoVerification,
} from '../data/demo/workspace';
import { useWorkspace } from '../hooks/workspace-context';
import type { TraceabilityRecord } from '../types/domain';
import { DemoBoundary } from '../components/engineering/DemoBoundary';
import { EvidenceList, SourceLink } from '../components/engineering/Evidence';
import { findDemoSource } from '../data/demo/selectors';
import { Panel } from '../components/common/Panel';
import { FilterBar, FilterSelect } from '../components/common/FilterBar';
import { DataTable } from '../components/common/DataTable';
import { StatusBadge } from '../components/common/StatusBadge';
import { DetailPanel } from '../components/common/DetailPanel';
export function DemoTraceabilityPage() {
  return (
    <DemoBoundary feature="Engineering traceability">
      <TraceabilityWorkspace />
    </DemoBoundary>
  );
}
function TraceabilityWorkspace() {
  const workspace = useWorkspace();
  const [search, setSearch] = useState('');
  const [block, setBlock] = useState('');
  const [component, setComponent] = useState('');
  const [result, setResult] = useState('');
  const [detail, setDetail] = useState<TraceabilityRecord | null>(null);
  const selectedComponent = (id: string | null) =>
    demoComponents.find(
      (c) => c.blockId === id && workspace.decisions[c.id] === 'SELECTED_BY_HUMAN',
    );
  const records = workspace.requirements.map(
    (r) =>
      demoTraceability.find((v) => v.requirementId === r.id) || {
        id: `TRACE-${r.id}`,
        requirementId: r.id,
        blockId: null,
        evidenceIds: [],
        verificationId: null,
      },
  );
  const rows = records.filter((r) => {
    const requirement = workspace.requirements.find((v) => v.id === r.requirementId)!;
    const verification = demoVerification.find((v) => v.id === r.verificationId);
    return (
      `${r.requirementId} ${requirement.description}`
        .toLowerCase()
        .includes(search.toLowerCase()) &&
      (!block || r.blockId === block) &&
      (!component || selectedComponent(r.blockId)?.id === component) &&
      (!result || (verification?.result || 'NOT_VERIFIED') === result)
    );
  });
  const requirement = workspace.requirements.find((r) => r.id === detail?.requirementId);
  const linkedBlock = demoBlocks.find((b) => b.id === detail?.blockId);
  const candidate = selectedComponent(detail?.blockId || null);
  const verification = demoVerification.find((v) => v.id === detail?.verificationId);
  return (
    <>
      <div className="trace-chain">
        {[
          'Requirement',
          'Functional block',
          'Engineer-selected component',
          'Engineering evidence',
          'Verification result',
        ].map((label, index) => (
          <span key={label}>
            {index > 0 && <ArrowRight size={14} />}
            <strong>{label}</strong>
          </span>
        ))}
      </div>
      <Panel
        title="Engineering traceability matrix"
        description="Click a row or press Enter to inspect the full chain. Demo evidence is unverified."
        actions={
          <span className="coverage-pill">
            <GitBranch size={14} />
            0% complete verified chains
          </span>
        }
      >
        <FilterBar
          search={search}
          onSearch={setSearch}
          placeholder="Filter requirements…"
          count={rows.length}
        >
          <select
            aria-label="Filter by Block"
            value={block}
            onChange={(e) => setBlock(e.target.value)}
          >
            <option value="">All blocks</option>
            {demoBlocks.map((b) => (
              <option key={b.id} value={b.id}>
                {b.name}
              </option>
            ))}
          </select>
          <select
            aria-label="Filter by Component"
            value={component}
            onChange={(e) => setComponent(e.target.value)}
          >
            <option value="">All selected components</option>
            {demoComponents
              .filter((c) => workspace.decisions[c.id] === 'SELECTED_BY_HUMAN')
              .map((c) => (
                <option key={c.id} value={c.id}>
                  {c.label}
                </option>
              ))}
          </select>
          <FilterSelect
            label="Verification Result"
            value={result}
            onChange={setResult}
            options={['PASS', 'FAIL', 'WARNING', 'NOT_VERIFIED']}
          />
        </FilterBar>
        <DataTable
          rows={rows}
          caption="Demo engineering traceability matrix"
          onRowClick={setDetail}
          columns={[
            {
              key: 'requirementId',
              title: 'Requirement ID',
              render: (r) => <span className="mono text-link">{r.requirementId}</span>,
            },
            {
              key: 'requirement',
              title: 'Requirement',
              className: 'cell-wide',
              render: (r) =>
                workspace.requirements.find((v) => v.id === r.requirementId)?.description,
            },
            {
              key: 'block',
              title: 'Functional block',
              render: (r) => demoBlocks.find((b) => b.id === r.blockId)?.name || 'Not linked',
            },
            {
              key: 'component',
              title: 'Selected component',
              render: (r) =>
                selectedComponent(r.blockId) ? (
                  <>
                    {selectedComponent(r.blockId)!.label}
                    <div className="mt-1">
                      <StatusBadge status="SELECTED_BY_HUMAN" />
                    </div>
                  </>
                ) : (
                  <span className="not-available">Not selected</span>
                ),
            },
            {
              key: 'evidence',
              title: 'Evidence',
              render: (r) =>
                r.evidenceIds.length ? (
                  <>
                    {r.evidenceIds.join(', ')}
                    <div className="mt-1">
                      <StatusBadge status="UNVERIFIED" />
                    </div>
                  </>
                ) : (
                  'No evidence'
                ),
            },
            {
              key: 'verification',
              title: 'Verification result',
              render: (r) => (
                <>
                  <StatusBadge
                    status={
                      demoVerification.find((v) => v.id === r.verificationId)?.result ||
                      'NOT_VERIFIED'
                    }
                  />
                  <small>DEMO outcome</small>
                </>
              ),
            },
          ]}
        />
      </Panel>
      <DetailPanel
        open={!!detail}
        onOpenChange={(open) => {
          if (!open) setDetail(null);
        }}
        title={`Traceability · ${detail?.requirementId || ''}`}
        description="A mapped chain is not a verified chain. All records here are session demo data."
      >
        {detail && (
          <>
            <section className="detail-section">
              <h3>Requirement</h3>
              <p>{requirement?.description}</p>
              <dl className="compact-dl">
                <div>
                  <dt>Target</dt>
                  <dd>
                    {requirement?.target || 'Not available'} {requirement?.unit}
                  </dd>
                </div>
                <div>
                  <dt>Priority / status</dt>
                  <dd>
                    {requirement?.priority} · {requirement?.status}
                  </dd>
                </div>
              </dl>
            </section>
            <section className="detail-section">
              <h3>Functional block</h3>
              <p>
                {linkedBlock?.name || 'Not linked'} · {linkedBlock?.id}
              </p>
              <p className="muted">{linkedBlock?.purpose}</p>
            </section>
            <section className="detail-section">
              <h3>Selected component</h3>
              <p>{candidate?.label || 'No engineer selection'}</p>
              {candidate && (
                <div className="inline-badges">
                  <StatusBadge status="SELECTED_BY_HUMAN" />
                  <StatusBadge status={candidate.verificationState} />
                </div>
              )}
            </section>
            <section className="detail-section">
              <h3>Engineering evidence</h3>
              <EvidenceList ids={detail.evidenceIds} />
              {detail.evidenceIds.map((id) => {
                const evidence = demoEvidence.find((v) => v.id === id);
                return (
                  <div key={id}>
                    <p>{evidence?.excerpt}</p>
                    <SourceLink source={findDemoSource(evidence?.sourceId || null)} />
                  </div>
                );
              })}
            </section>
            <section className="detail-section">
              <h3>Verification reasoning</h3>
              <StatusBadge status={verification?.result || 'NOT_VERIFIED'} />
              <p>{verification?.reason || 'No verification is linked. No engine has run.'}</p>
              <small>Any displayed PASS / FAIL is a synthetic UI outcome.</small>
            </section>
          </>
        )}
      </DetailPanel>
    </>
  );
}
