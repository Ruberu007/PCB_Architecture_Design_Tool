import { useState } from 'react';
import { useSearchParams, Link } from 'react-router-dom';
import { Columns3, ListPlus, UserCheck, X } from 'lucide-react';
import { demoBlocks, demoComponents } from '../data/demo/workspace';
import type { ComponentCandidate } from '../types/domain';
import { useWorkspace } from '../hooks/workspace-context';
import { DemoBoundary } from '../components/engineering/DemoBoundary';
import { ComponentDetails } from '../components/engineering/ComponentDetails';
import { Panel } from '../components/common/Panel';
import { Button } from '../components/common/Button';
import { DataTable } from '../components/common/DataTable';
import { StatusBadge } from '../components/common/StatusBadge';
import { FilterBar, FilterSelect } from '../components/common/FilterBar';
import { DetailPanel } from '../components/common/DetailPanel';
import { formatValue } from '../utils/format';
export function DemoComponentsPage() {
  return (
    <DemoBoundary feature="Component research">
      <Candidates />
    </DemoBoundary>
  );
}
function Candidates() {
  const workspace = useWorkspace();
  const [params] = useSearchParams();
  const [search, setSearch] = useState('');
  const [block, setBlock] = useState(params.get('block') || '');
  const [state, setState] = useState('');
  const [detail, setDetail] = useState<ComponentCandidate | null>(null);
  const [compare, setCompare] = useState<string[]>([]);
  const [comparisonOpen, setComparisonOpen] = useState(false);
  const [shortlist, setShortlist] = useState<string[]>([]);
  const rows = demoComponents.filter(
    (c) =>
      (!block || c.blockId === block) &&
      (!state || c.verificationState === state) &&
      `${c.id} ${c.label} ${c.description}`.toLowerCase().includes(search.toLowerCase()),
  );
  function addComparison(id: string) {
    if (compare.includes(id)) {
      setCompare(compare.filter((v) => v !== id));
      return;
    }
    if (compare.length >= 4) {
      workspace.notify('Compare up to four component candidates.');
      return;
    }
    setCompare([...compare, id]);
  }
  return (
    <>
      <Panel
        title="Candidate register"
        description="Synthetic candidates demonstrate the UI. No real parts, ratings, availability, or datasheets are asserted."
        actions={
          <>
            <Button disabled={compare.length < 2} onClick={() => setComparisonOpen(true)}>
              <Columns3 size={15} />
              Compare ({compare.length})
            </Button>
            <Button asChild variant="primary">
              <Link to="/component-selection">
                <UserCheck size={15} />
                Engineer selection
              </Link>
            </Button>
          </>
        }
      >
        <FilterBar
          search={search}
          onSearch={setSearch}
          placeholder="Search component candidates…"
          count={rows.length}
        >
          <select
            aria-label="Filter by Functional Block"
            value={block}
            onChange={(e) => setBlock(e.target.value)}
          >
            <option value="">All functional blocks</option>
            {demoBlocks.map((b) => (
              <option value={b.id} key={b.id}>
                {b.name}
              </option>
            ))}
          </select>
          <FilterSelect
            label="Verification State"
            value={state}
            onChange={setState}
            options={['VERIFIED', 'UNVERIFIED', 'CONFLICTING', 'NOT_AVAILABLE']}
          />
        </FilterBar>
        <DataTable
          rows={rows}
          caption="Demo component candidates"
          columns={[
            {
              key: 'compare',
              title: 'Compare',
              render: (c) => (
                <input
                  aria-label={`Compare ${c.label}`}
                  type="checkbox"
                  checked={compare.includes(c.id)}
                  onChange={() => addComparison(c.id)}
                />
              ),
            },
            {
              key: 'candidate',
              title: 'Candidate / Manufacturer / MPN',
              className: 'cell-wide',
              render: (c) => (
                <div className="candidate-title">
                  <span className="mono muted">{c.id}</span>
                  <button className="text-button" onClick={() => setDetail(c)}>
                    {c.label}
                  </button>
                  <span>
                    {c.manufacturer || 'Manufacturer not researched'} · MPN{' '}
                    {c.partNumber || 'not available'}
                  </span>
                  {c.aiRecommended && <StatusBadge status="AI_RECOMMENDED" />}
                </div>
              ),
            },
            {
              key: 'description',
              title: 'Description / Block',
              className: 'cell-wide',
              render: (c) => (
                <>
                  {c.description}
                  <small>{demoBlocks.find((b) => b.id === c.blockId)?.name}</small>
                </>
              ),
            },
            {
              key: 'supply',
              title: 'Supply / Package',
              render: (c) => (
                <>
                  {formatValue(c.supplyVoltage)}
                  <small>Package: {c.package || 'not available'}</small>
                </>
              ),
            },
            {
              key: 'interface',
              title: 'Key interfaces',
              render: (c) => (
                <>
                  {c.interfaces.join(', ') || 'Not available'}
                  <small>Unverified illustration</small>
                </>
              ),
            },
            {
              key: 'availability',
              title: 'Availability / Match',
              render: (c) => (
                <>
                  <span className="not-available">Not researched</span>
                  <small>
                    {c.requirementMatch === null
                      ? 'Match not evaluated'
                      : `${c.requirementMatch}% · demo match`}
                  </small>
                </>
              ),
            },
            {
              key: 'status',
              title: 'Evidence state',
              render: (c) => (
                <div className="badge-stack">
                  <StatusBadge status={c.verificationState} />
                  {workspace.decisions[c.id] && <StatusBadge status={workspace.decisions[c.id]} />}
                  {shortlist.includes(c.id) && (
                    <StatusBadge status="ENGINEER_APPROVED" label="Engineer shortlisted · demo" />
                  )}
                </div>
              ),
            },
            {
              key: 'actions',
              title: 'Actions',
              render: (c) => (
                <div className="badge-stack">
                  <Button size="small" onClick={() => setDetail(c)}>
                    View details
                  </Button>
                  <Button
                    size="small"
                    onClick={() => {
                      setShortlist(
                        shortlist.includes(c.id)
                          ? shortlist.filter((id) => id !== c.id)
                          : [...shortlist, c.id],
                      );
                      workspace.notify(
                        'Engineer shortlist updated in demo session. AI recommendation and verification are unchanged.',
                      );
                    }}
                  >
                    <ListPlus size={13} />
                    {shortlist.includes(c.id) ? 'Remove shortlist' : 'Recommend'}
                  </Button>
                  <Button
                    size="small"
                    onClick={() => workspace.decideComponent(c.id, c.blockId, 'REJECTED_BY_HUMAN')}
                    disabled={workspace.decisions[c.id] === 'REJECTED_BY_HUMAN'}
                  >
                    <X size={12} />
                    Reject
                  </Button>
                </div>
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
        title={detail?.label || 'Component details'}
        description="Demo candidate details — all engineering claims remain unverified."
      >
        {detail && <ComponentDetails candidate={detail} />}
      </DetailPanel>
      <DetailPanel
        modal
        open={comparisonOpen}
        onOpenChange={setComparisonOpen}
        title="Component comparison · demo"
        description="Synthetic candidates only. Human selection is available on the selection page."
      >
        <div className="table-scroll">
          <table className="comparison-table">
            <caption className="sr-only">Demo component comparison</caption>
            <thead>
              <tr>
                <th scope="col">Criterion</th>
                {demoComponents
                  .filter((c) => compare.includes(c.id))
                  .map((c) => (
                    <th scope="col" key={c.id}>
                      {c.label}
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
                'Interfaces',
                'Availability',
                'Evidence state',
              ].map((criterion) => (
                <tr key={criterion}>
                  <th scope="row">{criterion}</th>
                  {demoComponents
                    .filter((c) => compare.includes(c.id))
                    .map((c) => (
                      <td key={c.id}>
                        {criterion === 'Interfaces' ? (
                          c.interfaces.join(', ') || 'Not available'
                        ) : criterion === 'Evidence state' ? (
                          <StatusBadge status={c.verificationState} />
                        ) : (
                          'Not available'
                        )}
                      </td>
                    ))}
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      </DetailPanel>
    </>
  );
}
