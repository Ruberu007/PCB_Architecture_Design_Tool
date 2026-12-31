import { StepHint } from '../engineering/StepHint';
import { traceabilityHint } from '../../progress/step-hints';
import { useEngineerName } from '../../hooks/useEngineerName';
import { plain, readable, when } from '../../utils/format';
import { useState } from 'react';
import { Link } from 'react-router-dom';
import { traceabilityApi } from '../../api/traceability';
import { useTraceabilityWorkspace } from '../../hooks/useTraceabilityWorkspace';
import type { TraceTraversal, TraceExport, TraceNode } from '../../types/traceability';
import { Panel, Metric } from '../common/Panel';
import { StatusBadge } from '../common/StatusBadge';
import { TraceGraph } from './TraceGraph';
import { RelationshipForm } from './RelationshipForm';
const words = readable;
const changes = [
  'REQUIREMENT_CHANGE',
  'ARCHITECTURE_CHANGE',
  'FUNCTIONAL_BLOCK_CHANGE',
  'POWER_ARCHITECTURE_CHANGE',
  'COMPONENT_CHANGE',
  'INTERFACE_CHANGE',
  'EVIDENCE_CHANGE',
  'VERIFICATION_CHANGE',
  'COMPLETENESS_CHANGE',
];
export function TraceabilityWorkbench({ projectId }: { projectId: string }) {
  const h = useTraceabilityWorkspace(projectId),
    w = h.data;
  const [view, setView] = useState('Overview'),
    [actor, setActor] = useEngineerName(),
    [focus, setFocus] = useState(''),
    [selectedReq, setSelectedReq] = useState(''),
    [selectedEdge, setSelectedEdge] = useState('');
  const [search, setSearch] = useState(''),
    [status, setStatus] = useState(''),
    [verify, setVerify] = useState(''),
    [block, setBlock] = useState(''),
    [component, setComponent] = useState(''),
    [sort, setSort] = useState('id'),
    [page, setPage] = useState(0),
    [columns, setColumns] = useState<string[]>([
      'priority',
      'architecture',
      'blocks',
      'components',
      'evidence',
      'verification',
      'completeness',
      'status',
    ]);
  const [artifactFilter, setArtifactFilter] = useState(''),
    [relationFilter, setRelationFilter] = useState(''),
    [reviewFilter, setReviewFilter] = useState(''),
    [outcomeFilter, setOutcomeFilter] = useState('');
  const [paths, setPaths] = useState<TraceTraversal | null>(null),
    [direction, setDirection] = useState<'forward' | 'backward'>('forward'),
    [depth, setDepth] = useState(6),
    [noncurrent, setNoncurrent] = useState(false);
  const [rationale, setRationale] = useState(''),
    [risk, setRisk] = useState(''),
    [correction, setCorrection] = useState(''),
    [change, setChange] = useState('REQUIREMENT_CHANGE'),
    [description, setDescription] = useState(''),
    [ack, setAck] = useState(false),
    [showForm, setShowForm] = useState(false);
  const [exportBaselineVersion, setExportBaselineVersion] = useState('');
  const [exportFormat, setExportFormat] = useState('json'),
    [report, setReport] = useState('matrix'),
    [download, setDownload] = useState<TraceExport | null>(null);
  if (!w)
    return (
      <Panel title="Engineering Traceability">
        {h.error ? <p role="alert">{h.error}</p> : <p>Loading engineering traceability…</p>}
        <button onClick={h.refresh}>Retry</button>
      </Panel>
    );
  const a = w.assessment,
    g = a.graph,
    c = a.coverage,
    focusNode =
      g.nodes.find((n) => n.id === focus) ||
      g.nodes.find((n) => n.artifact_type === 'REQUIREMENT') ||
      g.nodes[0];
  const byId = (id: string) => g.nodes.find((n) => n.id === id);
  const label = (kind: string, ids: string[]) =>
    ids
      .map((id) => {
        const n = byId(`${kind}:${id}`);
        return `${id}${n ? ` · ${n.title}` : ''}`;
      })
      .join('; ') || '—';
  const mutate = (path: string, input: unknown, revision?: number) =>
    h.run(() =>
      traceabilityApi.mutate(projectId, path, {
        input,
        actor,
        expected_fingerprint: w.fingerprint,
        expected_review_stamp: w.review_stamp,
        expected_revision: revision ?? null,
      }),
    );
  const disabled = h.busy || !actor.trim();
  const row = a.matrix.find((r) => r.requirement_id === selectedReq),
    edge = g.edges.find((e) => e.id === selectedEdge);
  const showNode = (id: string) => {
    setFocus(id);
    const type = g.nodes.find((n) => n.id === id)?.artifact_type || '';
    setChange(
      type === 'REQUIREMENT'
        ? 'REQUIREMENT_CHANGE'
        : type.startsWith('POWER_')
          ? 'POWER_ARCHITECTURE_CHANGE'
          : type.startsWith('COMPONENT_')
            ? 'COMPONENT_CHANGE'
            : type === 'INTER_BLOCK_INTERFACE'
              ? 'INTERFACE_CHANGE'
              : type.startsWith('VERIFICATION_')
                ? 'VERIFICATION_CHANGE'
                : type.startsWith('COMPLETENESS_')
                  ? 'COMPLETENESS_CHANGE'
                  : type === 'FUNCTIONAL_BLOCK' || type === 'FUNCTIONAL_DEPENDENCY'
                    ? 'FUNCTIONAL_BLOCK_CHANGE'
                    : type === 'ENGINEERING_EVIDENCE' || type === 'MANUFACTURER_SOURCE'
                      ? 'EVIDENCE_CHANGE'
                      : 'ARCHITECTURE_CHANGE',
    );
    setPaths(null);
  };
  const nodeOptions = (nodes: TraceNode[] = g.nodes) =>
    nodes.map((n) => (
      <option key={n.id} value={n.id}>
        {n.artifact_type} · {n.artifact_id} · {n.title}
      </option>
    ));
  const runTraversal = (d: 'forward' | 'backward', offset = 0) => {
    if (!focusNode) return;
    setDirection(d);
    void h.run(async () => {
      const result = await traceabilityApi.traverse(
        projectId,
        focusNode,
        d,
        depth,
        offset,
        noncurrent,
      );
      setPaths(result);
      setView('Paths');
    });
  };
  const evidence = (ids: string[]) =>
    ids.map((id) => {
      const e = byId(`ENGINEERING_EVIDENCE:${id}`);
      const source =
        e && typeof e.data.source_id === 'string'
          ? byId(`MANUFACTURER_SOURCE:${e.data.source_id}`)
          : undefined;
      return (
        <div className="engineering-note" key={id}>
          <strong>
            {id} · {plain(e?.lifecycle_status || 'Broken reference')}
          </strong>
          <p>{String(e?.data.evidence_text || 'Evidence artifact not present in this graph')}</p>
          {e && (
            <p>
              Locator: {JSON.stringify(e.data.locator)} · Hash:{' '}
              {String(e.data.source_hash || 'unknown')}
            </p>
          )}
          {source && (
            <p>
              <a href={String(source.data.url)} target="_blank" rel="noreferrer">
                {source.title}
              </a>{' '}
              · document revision: {String(source.data.document_revision || 'unspecified')}
            </p>
          )}
        </div>
      );
    });
  const filtered = a.matrix
    .filter(
      (r) =>
        `${r.requirement_id} ${r.requirement_title}`.toLowerCase().includes(search.toLowerCase()) &&
        (!status || r.traceability_status === status) &&
        (!verify || r.verification_outcomes.some(([, s]) => s === verify)) &&
        (!block || r.functional_block_ids.includes(block)) &&
        (!component || r.component_selection_ids.includes(component)),
    )
    .sort((a, b) =>
      sort === 'title'
        ? a.requirement_title.localeCompare(b.requirement_title)
        : sort === 'status'
          ? a.traceability_status.localeCompare(b.traceability_status)
          : a.requirement_id.localeCompare(b.requirement_id),
    );
  const maxPage = Math.max(0, Math.ceil(filtered.length / 20) - 1),
    currentPage = Math.min(page, maxPage),
    rows = filtered.slice(currentPage * 20, currentPage * 20 + 20);
  return (
    <>
      <StepHint path="/traceability">{traceabilityHint(w)}</StepHint>
      <Panel
        title="Engineering Traceability"
        description="Traceability links preserve engineering associations. Coverage and approval do not establish electrical correctness, physical validation or production readiness."
      >
        <div className="toolbar">
          {[
            'Overview',
            'Matrix',
            'Graph',
            'Paths',
            'Components',
            'Evidence',
            'Verification',
            'Completeness',
            'Change Impact',
            'Issues',
            'Review',
            'History',
            'Export',
          ].map((v) => (
            <button key={v} aria-pressed={view === v} onClick={() => setView(v)}>
              {v}
            </button>
          ))}
        </div>
        <label>
          Engineer name
          <input maxLength={120} value={actor} onChange={(e) => setActor(e.target.value)} />
        </label>
        <div className="toolbar">
          <button
            disabled={h.busy}
            onClick={() => void h.run(() => traceabilityApi.mutate(projectId, 'rebuild'))}
          >
            Generate Traceability Graph
          </button>
          <button disabled={h.busy} onClick={h.refresh}>
            Refresh
          </button>
        </div>
        <StatusBadge status={g.status} />
        {!w.prerequisite_met && <p className="engineering-note">{w.prerequisite_message}</p>}
        {h.error && <p role="alert">{h.error}</p>}
      </Panel>
      {view === 'Overview' && (
        <Panel title="Traceability Overview">
          <div className="metrics-grid">
            {(
              [
                ['Approved Requirements', c.approved_requirements],
                ['Traceable Requirements', c.traceable],
                ['Partially Traceable', c.partial],
                ['Untraceable', c.untraceable],
                ['Review Required', c.review_required],
                ['Stale Requirements', c.stale],
                ['Orphan Components', c.orphan_components],
                ['Broken Relationships', c.broken_links],
                ['Stale Relationships', c.stale_links],
                ['Open Traceability Issues', c.open_issues],
              ] as const
            ).map(([label, value]) => (
              <Metric key={label} label={label} value={value} />
            ))}
          </div>
          <p>
            Allocation: {c.with_functional_allocation}/{c.approved_requirements} (
            {c.allocation_percent?.toFixed(1) ?? '—'}%) · Implementation: {c.with_implementation}/
            {c.approved_requirements} ({c.implementation_percent?.toFixed(1) ?? '—'}%) · Evidence:{' '}
            {c.with_evidence}/{c.approved_requirements} ({c.evidence_percent?.toFixed(1) ?? '—'}%) ·
            Verification links: {c.with_verification}/{c.approved_requirements} (
            {c.verification_percent?.toFixed(1) ?? '—'}%)
          </p>
          <p>
            Current traceability: {c.traceable}/{c.approved_requirements} (
            {c.current_traceability_percent?.toFixed(1) ?? '—'}%). Current verification
            associations: {c.with_current_verification}/{c.approved_requirements}. These are
            relationship metrics, not a correctness score.
          </p>
          <p>
            Latest baseline:{' '}
            {w.baselines.at(-1)
              ? `${w.baselines.at(-1)?.id}@${w.baselines.at(-1)?.version} · ${plain(w.baselines.at(-1)?.approval_status || '')}`
              : 'Not approved'}
          </p>
        </Panel>
      )}
      {view === 'Matrix' && (
        <Panel title="Requirements Traceability Matrix">
          <div className="toolbar">
            <label>
              Search requirements
              <input
                value={search}
                onChange={(e) => {
                  setSearch(e.target.value);
                  setPage(0);
                }}
              />
            </label>
            <label>
              Traceability status
              <select
                value={status}
                onChange={(e) => {
                  setStatus(e.target.value);
                  setPage(0);
                }}
              >
                <option value="">All</option>
                {[
                  'TRACEABLE',
                  'PARTIALLY_TRACEABLE',
                  'NOT_TRACEABLE',
                  'REVIEW_REQUIRED',
                  'STALE',
                ].map((s) => (
                  <option value={s} key={s}>
                    {plain(s)}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Verification outcome
              <select
                value={verify}
                onChange={(e) => {
                  setVerify(e.target.value);
                  setPage(0);
                }}
              >
                <option value="">All</option>
                {['PASS', 'FAIL', 'WARNING', 'NOT_VERIFIED', 'STALE'].map((s) => (
                  <option value={s} key={s}>
                    {plain(s)}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Functional block
              <select value={block} onChange={(e) => setBlock(e.target.value)}>
                <option value="">All</option>
                {g.nodes
                  .filter((n) => n.artifact_type === 'FUNCTIONAL_BLOCK')
                  .map((n) => (
                    <option key={n.id} value={n.artifact_id}>
                      {n.title}
                    </option>
                  ))}
              </select>
            </label>
            <label>
              Selected component
              <select value={component} onChange={(e) => setComponent(e.target.value)}>
                <option value="">All</option>
                {g.nodes
                  .filter((n) => n.artifact_type === 'COMPONENT_SELECTION')
                  .map((n) => (
                    <option key={n.id} value={n.artifact_id}>
                      {n.title}
                    </option>
                  ))}
              </select>
            </label>
            <label>
              Sort matrix
              <select value={sort} onChange={(e) => setSort(e.target.value)}>
                <option value="id">ID</option>
                <option value="title">Requirement</option>
                <option value="status">Traceability</option>
              </select>
            </label>
          </div>
          <details>
            <summary>Column visibility</summary>
            {[
              'priority',
              'architecture',
              'blocks',
              'components',
              'evidence',
              'verification',
              'completeness',
              'status',
            ].map((key) => (
              <label key={key}>
                <input
                  type="checkbox"
                  checked={columns.includes(key)}
                  onChange={(e) =>
                    setColumns(
                      e.target.checked ? [...columns, key] : columns.filter((c) => c !== key),
                    )
                  }
                />
                {words(key)}
              </label>
            ))}
          </details>
          <div className="table-scroll">
            <table>
              <caption>Approved requirements and source-record associations</caption>
              <thead>
                <tr>
                  <th>Requirement</th>
                  {columns.map((k) => (
                    <th key={k}>{words(k)}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {rows.map((r) => (
                  <tr key={r.requirement_id}>
                    <td>
                      <button
                        onClick={() => {
                          setSelectedReq(r.requirement_id);
                          showNode(`REQUIREMENT:${r.requirement_id}`);
                        }}
                      >
                        {r.requirement_id} · {r.requirement_title}
                      </button>
                      <small>Revision {r.requirement_version}</small>
                    </td>
                    {columns.map((k) => (
                      <td key={k}>
                        {k === 'priority' ? (
                          r.priority
                        ) : k === 'architecture' ? (
                          label('SYSTEM_ARCHITECTURE', r.architecture_ids)
                        ) : k === 'blocks' ? (
                          label('FUNCTIONAL_BLOCK', r.functional_block_ids)
                        ) : k === 'components' ? (
                          label('COMPONENT_SELECTION', r.component_selection_ids)
                        ) : k === 'evidence' ? (
                          r.evidence_ids.join(', ') || 'None'
                        ) : k === 'verification' ? (
                          r.verification_outcomes.map(([id, s]) => `${id}: ${s}`).join('; ') ||
                          'NOT_VERIFIED'
                        ) : k === 'completeness' ? (
                          r.completeness_finding_ids.join(', ') || 'None linked'
                        ) : (
                          <StatusBadge status={r.traceability_status} />
                        )}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          <p>
            {filtered.length} requirements · Page {currentPage + 1} of {maxPage + 1}
          </p>
          <button disabled={currentPage === 0} onClick={() => setPage(currentPage - 1)}>
            Previous Page
          </button>
          <button disabled={currentPage === maxPage} onClick={() => setPage(currentPage + 1)}>
            Next Page
          </button>
          <button onClick={() => setView('Export')}>Export Matrix</button>
        </Panel>
      )}
      {row && view === 'Matrix' && (
        <Panel title={`Selected Requirement: ${row.requirement_id}`}>
          <h3>{row.requirement_title}</h3>
          <p>Architecture: {label('SYSTEM_ARCHITECTURE', row.architecture_ids)}</p>
          <p>Functional Blocks: {label('FUNCTIONAL_BLOCK', row.functional_block_ids)}</p>
          <p>Selected Components: {label('COMPONENT_SELECTION', row.component_selection_ids)}</p>
          <p>
            Traceability: {plain(row.traceability_status)}. Missing relationships:{' '}
            {row.missing_relationships.join(', ') || 'None'}
          </p>
          <p>
            Verification:{' '}
            {row.verification_outcomes.map(([id, s]) => `${id}: ${s}`).join('; ') || 'Not verified'}
          </p>
          <p>
            Completeness Findings: {label('COMPLETENESS_FINDING', row.completeness_finding_ids)}
          </p>
          <p>
            Engineering Decisions: {label('ENGINEERING_DECISION', row.engineering_decision_ids)}
          </p>
          {evidence(row.evidence_ids)}
          <div className="toolbar">
            <button disabled={h.busy} onClick={() => runTraversal('forward')}>
              View Forward Traceability
            </button>
            <button disabled={h.busy} onClick={() => runTraversal('backward')}>
              View Backward Traceability
            </button>
            <button onClick={() => setView('Change Impact')}>Run Change Impact Analysis</button>
          </div>
          <details>
            <summary>Requirement and linked verification details</summary>
            <pre>
              {JSON.stringify(
                {
                  requirement: byId(`REQUIREMENT:${row.requirement_id}`)?.data,
                  plans: row.verification_plan_ids.map(
                    (id) => byId(`VERIFICATION_PLAN:${id}`)?.data,
                  ),
                  results: row.verification_ids.map(
                    (id) => byId(`VERIFICATION_RESULT:${id}`)?.data,
                  ),
                },
                null,
                2,
              )}
            </pre>
          </details>
        </Panel>
      )}
      {['Graph', 'Paths', 'Change Impact', 'Review'].includes(view) && (
        <Panel title="Focused Artifact">
          <label>
            Select artifact
            <select value={focusNode?.id || ''} onChange={(e) => showNode(e.target.value)}>
              <option value="">Select artifact</option>
              {nodeOptions()}
            </select>
          </label>
          <p>
            {plain(focusNode?.artifact_type)} · {focusNode?.artifact_id} @
            {focusNode?.artifact_version} · {plain(focusNode?.lifecycle_status)}
          </p>
          <div className="toolbar">
            <button disabled={h.busy || !focusNode} onClick={() => runTraversal('forward')}>
              View Forward Traceability
            </button>
            <button disabled={h.busy || !focusNode} onClick={() => runTraversal('backward')}>
              View Backward Traceability
            </button>
            <button
              disabled={disabled || !focusNode}
              onClick={() => void mutate('analyze-ai', { focus_node_id: focusNode?.id })}
            >
              Suggest Missing Relationship
            </button>
          </div>
          <label>
            Traversal depth
            <input
              type="number"
              min={1}
              max={12}
              value={depth}
              onChange={(e) => setDepth(Number(e.target.value))}
            />
          </label>
          <label>
            <input
              type="checkbox"
              checked={noncurrent}
              onChange={(e) => setNoncurrent(e.target.checked)}
            />
            Include pending, rejected and stale paths for investigation
          </label>
        </Panel>
      )}
      {view === 'Graph' && focusNode && (
        <Panel title="Traceability Graph">
          <div className="toolbar">
            {[
              [
                'Artifact type',
                artifactFilter,
                setArtifactFilter,
                [...new Set(g.nodes.map((n) => n.artifact_type))],
              ],
              ['Relationship filter', relationFilter, setRelationFilter, w.relationship_types],
              [
                'Review filter',
                reviewFilter,
                setReviewFilter,
                [
                  'SYSTEM_DERIVED',
                  'PENDING_REVIEW',
                  'APPROVED',
                  'REJECTED',
                  'NEEDS_CLARIFICATION',
                  'STALE',
                ],
              ],
              [
                'Verification / completeness status',
                outcomeFilter,
                setOutcomeFilter,
                ['PASS', 'FAIL', 'WARNING', 'NOT_VERIFIED', 'CONFIRMED_MISSING', 'LIKELY_MISSING'],
              ],
            ].map(([label, value, setter, options]) => (
              <label key={String(label)}>
                {String(label)}
                <select
                  value={String(value)}
                  onChange={(e) => (setter as (s: string) => void)(e.target.value)}
                >
                  <option value="">All</option>
                  {(options as string[]).map((v) => (
                    <option value={v} key={v}>
                      {plain(v)}
                    </option>
                  ))}
                </select>
              </label>
            ))}
          </div>
          <TraceGraph
            key={`${g.fingerprint}:${focusNode.id}:${artifactFilter}:${relationFilter}:${reviewFilter}:${outcomeFilter}`}
            graph={g}
            focus={focusNode.id}
            artifactType={artifactFilter}
            relationshipType={relationFilter}
            reviewStatus={reviewFilter}
            outcome={outcomeFilter}
            onNode={showNode}
            onEdge={setSelectedEdge}
          />
          <h3>Artifact Details</h3>
          <pre>{JSON.stringify(focusNode, null, 2)}</pre>
          {edge && (
            <>
              <h3>Relationship Details: {edge.id}</h3>
              <p>
                {plain(edge.relationship_type)} · {plain(edge.review_status)} · {plain(edge.origin)}
              </p>
              <p>{edge.rationale}</p>
              <p>
                Source records: {edge.source_record_ids.join(', ')} · Evidence:{' '}
                {edge.evidence_ids.join(', ')}
              </p>
              <p>
                {edge.source_node_id}@{edge.source_version} → {edge.target_node_id}@
                {edge.target_version}
              </p>
            </>
          )}
        </Panel>
      )}
      {view === 'Paths' && (
        <Panel title={`${words(direction.toUpperCase())} Traceability Paths`}>
          {!paths ? (
            <p>Select an artifact and run a traversal.</p>
          ) : (
            <>
              <p>
                {paths.paths.length} paths · {paths.examined} states examined ·{' '}
                {paths.truncated ? 'Bound reached; results are partial' : 'Traversal complete'}
              </p>
              {paths.paths.map((p, i) => (
                <details key={`${i}:${p.edge_sequence.join('|')}`}>
                  <summary>
                    {p.node_sequence.map((id) => byId(id)?.artifact_id || id).join(' → ')} ·{' '}
                    {plain(p.status)}
                  </summary>
                  <p>Edges: {p.edge_sequence.join(' → ')}</p>
                  <p>Provenance: {p.provenance.join(', ')}</p>
                  {p.node_sequence.map((id) => (
                    <p key={id}>
                      {id} @{byId(id)?.artifact_version} · {byId(id)?.title}
                    </p>
                  ))}
                </details>
              ))}
              {paths.next_offset !== null && (
                <button
                  disabled={h.busy}
                  onClick={() => runTraversal(direction, paths.next_offset!)}
                >
                  Next Paths
                </button>
              )}
            </>
          )}
        </Panel>
      )}
      {view === 'Components' && (
        <Panel title="Component Justification">
          <div className="table-scroll">
            <table>
              <thead>
                <tr>
                  <th>Selected Component</th>
                  <th>Purpose / Requirements</th>
                  <th>Evidence / Decision</th>
                  <th>Justification</th>
                </tr>
              </thead>
              <tbody>
                {a.justifications.map((j) => (
                  <tr key={j.selection_id}>
                    <td>
                      <button
                        onClick={() => {
                          showNode(j.node_id);
                          setView('Graph');
                        }}
                      >
                        {label('COMPONENT_SELECTION', [j.selection_id])}
                      </button>
                    </td>
                    <td>
                      {label('FUNCTIONAL_BLOCK', j.functional_block_ids)}
                      <p>{j.requirement_ids.join(', ')}</p>
                      <p>Supporting dependencies: {j.dependency_ids.join(', ')}</p>
                    </td>
                    <td>
                      {j.evidence_ids.join(', ')}
                      <p>{j.decision_ids.join(', ')}</p>
                    </td>
                    <td>
                      {plain(j.status)}
                      <p>{j.rationale}</p>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Panel>
      )}
      {['Evidence', 'Verification', 'Completeness'].includes(view) && (
        <Panel title={`${view} Traceability`}>
          {g.nodes
            .filter((n) =>
              view === 'Evidence'
                ? n.artifact_type === 'ENGINEERING_EVIDENCE'
                : view === 'Verification'
                  ? n.artifact_type.startsWith('VERIFICATION_')
                  : ['COMPLETENESS_FINDING', 'COMPLETENESS_RESOLUTION_PLAN'].includes(
                      n.artifact_type,
                    ),
            )
            .map((n) => (
              <details key={n.id}>
                <summary>
                  {n.artifact_id} · {n.title} · {plain(n.lifecycle_status)}
                </summary>
                {n.artifact_type === 'ENGINEERING_EVIDENCE' && evidence([n.artifact_id])}
                <p>
                  Relationships:{' '}
                  {g.edges
                    .filter((e) => e.source_node_id === n.id || e.target_node_id === n.id)
                    .map(
                      (e) =>
                        `${e.id} ${e.source_node_id} ${e.relationship_type} ${e.target_node_id} (${e.review_status})`,
                    )
                    .join('; ')}
                </p>
                <pre>{JSON.stringify(n.data, null, 2)}</pre>
                <button
                  onClick={() => {
                    showNode(n.id);
                    setView('Graph');
                  }}
                >
                  Inspect Focused Graph
                </button>
              </details>
            ))}
          <p>
            <Link to="/verification">Open Requirement Verification / Hardware Completeness</Link>
          </p>
        </Panel>
      )}
      {view === 'Change Impact' && (
        <Panel title="Dry-run Change Impact">
          <p>
            This analysis records an investigation. It does not change components, engineering
            baselines or verification outcomes.
          </p>
          <label>
            Change type
            <select value={change} onChange={(e) => setChange(e.target.value)}>
              {changes.map((c) => (
                <option value={c} key={c}>
                  {plain(c)}
                </option>
              ))}
            </select>
          </label>
          <label>
            Proposed change description
            <textarea
              maxLength={4000}
              value={description}
              onChange={(e) => setDescription(e.target.value)}
            />
          </label>
          <button
            disabled={disabled || !focusNode || !description.trim() || depth < 1 || depth > 12}
            onClick={() =>
              void mutate('impact/analyze', {
                source_node_id: focusNode?.id,
                source_version: focusNode?.artifact_version,
                proposed_change_type: change,
                proposed_change_description: description,
                analysis_depth: depth,
              })
            }
          >
            Run Change Impact Analysis
          </button>
          {w.impacts
            .slice()
            .reverse()
            .map((i) => (
              <details key={i.id} open>
                <summary>
                  {i.id} · {plain(i.status)} · {i.input.proposed_change_description}
                </summary>
                <p>
                  Source: {i.input.source_node_id}@{i.input.source_version} · Rules:{' '}
                  {i.rule_version}
                </p>
                <p>
                  Requirements: {i.affected_requirements.length} · Components:{' '}
                  {i.affected_components.length} · Interfaces: {i.affected_interfaces.length} ·
                  Power elements: {i.affected_power_elements.length} · Verification results:{' '}
                  {i.affected_verification_results.length} · Completeness findings:{' '}
                  {i.affected_completeness_findings.length}
                </p>
                {i.truncated && (
                  <p className="engineering-note">
                    Traversal bound reached; impact results are partial.
                  </p>
                )}
                {i.affected_artifacts.map((a) => (
                  <details key={a.node_id}>
                    <summary>
                      {plain(a.impact_type)} · {byId(a.node_id)?.title || a.node_id} ·{' '}
                      {plain(a.severity)} · {a.confidence}
                    </summary>
                    <p>{a.reason}</p>
                    <p>Recheck: {a.recommended_recheck}</p>
                    <p>Baseline: {a.affected_baseline}</p>
                    <p>{a.path.node_sequence.join(' → ')}</p>
                    <p>Relationships: {a.path.edge_sequence.join(', ')}</p>
                    {a.additional_paths?.map((p, index) => (
                      <p key={index}>
                        Alternative impact path: {p.node_sequence.join(' → ')} ·{' '}
                        {p.edge_sequence.join(', ')} · {plain(p.status)}
                      </p>
                    ))}
                  </details>
                ))}
                <button
                  disabled={disabled || !rationale.trim() || i.status === 'STALE_DRY_RUN'}
                  onClick={() => void mutate(`impact/${i.id}/review`, { rationale })}
                >
                  Record Impact Review
                </button>
                {w.impact_reviews
                  .filter((r) => r.impact_id === i.id)
                  .map((r) => (
                    <p key={r.id}>
                      {plain(r.actor)} · {r.rationale} · {when(r.created_at)}
                    </p>
                  ))}
              </details>
            ))}
        </Panel>
      )}
      {['Issues', 'Review', 'Change Impact'].includes(view) && (
        <Panel title="Engineering Review">
          <label>
            Review rationale
            <textarea
              maxLength={4000}
              value={rationale}
              onChange={(e) => setRationale(e.target.value)}
            />
          </label>
          <label>
            Known risk
            <textarea maxLength={4000} value={risk} onChange={(e) => setRisk(e.target.value)} />
          </label>
          <label>
            Corrective action
            <textarea
              maxLength={4000}
              value={correction}
              onChange={(e) => setCorrection(e.target.value)}
            />
          </label>
        </Panel>
      )}
      {view === 'Issues' && (
        <Panel title="Traceability Issues">
          {a.issues.map((i) => (
            <div className="engineering-note" key={i.id}>
              <h3>
                {i.id} · {plain(i.issue_type)}
              </h3>
              <p>
                {plain(i.severity)} · {plain(i.status)}
              </p>
              <p>{i.description}</p>
              <p>Affected artifacts: {i.affected_artifact_ids.join(', ')}</p>
              <p>{i.recommended_action}</p>
              <button
                disabled={disabled || !rationale.trim()}
                onClick={() =>
                  void mutate('issues/review', {
                    issue_id: i.id,
                    status: 'UNDER_REVIEW',
                    rationale,
                    known_risk: null,
                    corrective_action: null,
                  })
                }
              >
                Review Issue {i.id}
              </button>
              <button
                disabled={disabled || !rationale.trim() || !risk.trim() || !correction.trim()}
                onClick={() =>
                  void mutate('issues/review', {
                    issue_id: i.id,
                    status: 'ACCEPTED_RISK',
                    rationale,
                    known_risk: risk,
                    corrective_action: correction,
                  })
                }
              >
                Accept Risk {i.id}
              </button>
              <button
                disabled={disabled || !rationale.trim()}
                onClick={() =>
                  void mutate('issues/review', {
                    issue_id: i.id,
                    status: 'NOT_APPLICABLE',
                    rationale,
                    known_risk: null,
                    corrective_action: null,
                  })
                }
              >
                Not Applicable {i.id}
              </button>
            </div>
          ))}
        </Panel>
      )}
      {view === 'Review' && (
        <Panel title="Relationship Review">
          <button onClick={() => setShowForm(!showForm)}>Create Manual Relationship</button>
          {showForm && (
            <RelationshipForm
              key={`${g.fingerprint}:${focusNode?.id}`}
              workspace={w}
              focus={focusNode?.id || ''}
              disabled={disabled}
              save={(input) => mutate('relationships', input)}
            />
          )}
          <h3>Proposed relationships</h3>
          {w.relationships.map((r) => {
            const e = g.edges.find((e) => e.id === r.id);
            return (
              <div key={r.id} className="engineering-note">
                <h3>
                  {r.id} · Revision {r.revision} · {plain(r.origin)} · {plain(e?.review_status)}
                </h3>
                <p>
                  {r.input.source_node_id} → {plain(r.input.relationship_type)} →{' '}
                  {r.input.target_node_id}
                </p>
                <p>{r.input.rationale}</p>
                {[
                  ['Approve Link', 'APPROVED'],
                  ['Reject Link', 'REJECTED'],
                  ['Request Clarification', 'NEEDS_CLARIFICATION'],
                ].map(([label, status]) => (
                  <button
                    key={status}
                    disabled={disabled || !rationale.trim()}
                    onClick={() =>
                      void mutate(`relationships/${r.id}/review`, { status, rationale }, r.revision)
                    }
                  >
                    {label} {r.id}
                  </button>
                ))}
                {w.edge_reviews
                  .filter((e) => e.edge_id === r.id)
                  .map((e) => (
                    <p key={e.id}>
                      {plain(e.input.status)} · {e.input.rationale} · {plain(e.actor)} ·{' '}
                      {when(e.created_at)}
                    </p>
                  ))}
              </div>
            );
          })}
          <h3>Approve Traceability Assessment</h3>
          <p>
            Unresolved traceability issues: {c.open_issues}. Broken links: {c.broken_links}. Stale
            links: {c.stale_links}. Source-baseline compatibility: {plain(g.status)}.
          </p>
          <label>
            <input type="checkbox" checked={ack} onChange={(e) => setAck(e.target.checked)} />I
            reviewed this traceability assessment and explicit exceptions. Approval does not make
            requirements PASS or establish production readiness.
          </label>
          <button
            disabled={
              disabled ||
              !ack ||
              !rationale.trim() ||
              !w.prerequisite_met ||
              c.open_issues > 0 ||
              g.edges.some(
                (e) =>
                  e.review_status === 'PENDING_REVIEW' || e.review_status === 'NEEDS_CLARIFICATION',
              )
            }
            onClick={() => void mutate('approve', { rationale, acknowledged: ack })}
          >
            Approve Traceability Baseline
          </button>
        </Panel>
      )}
      {view === 'History' && (
        <Panel title="Traceability Baseline History">
          {w.baselines.map((b) => (
            <details key={b.version}>
              <summary>
                {b.id}@{b.version} · {plain(b.approval_status)} · {when(b.approved_at)}
              </summary>
              <p>
                {plain(b.actor)} · {b.rationale}
              </p>
              <p>
                Frozen coverage: {b.assessment.coverage.traceable}/
                {b.assessment.coverage.approved_requirements}. Issues: {b.assessment.issues.length}.
              </p>
              <pre>{JSON.stringify(b.assessment.graph.baseline_context, null, 2)}</pre>
              <details>
                <summary>Immutable graph snapshot</summary>
                <pre>{JSON.stringify(b.assessment.graph, null, 2)}</pre>
              </details>
            </details>
          ))}
          <p>
            Graph version: {g.graph_version}. Unchanged projected nodes reused:{' '}
            {g.reused_node_ids.length}.
          </p>
          <h3>Issue review history</h3>
          {w.issue_reviews.map((r) => (
            <p key={r.id}>
              {r.input.issue_id} · {plain(r.input.status)} · {r.input.rationale} · {plain(r.actor)}
            </p>
          ))}
        </Panel>
      )}
      {view === 'Export' && (
        <Panel title="Traceability Export">
          <label>
            Export source
            <select
              value={exportBaselineVersion}
              onChange={(e) => setExportBaselineVersion(e.target.value)}
            >
              <option value="">Current live projection</option>
              {w.baselines.map((b) => (
                <option key={b.version} value={String(b.version)}>
                  {b.id}@{b.version} · {plain(b.approval_status)}
                </option>
              ))}
            </select>
          </label>
          <label>
            Export report
            <select value={report} onChange={(e) => setReport(e.target.value)}>
              {['matrix', 'components', 'verification', 'completeness', 'impact', 'coverage'].map(
                (r) => (
                  <option value={r} key={r}>
                    {plain(r)}
                  </option>
                ),
              )}
            </select>
          </label>
          <label>
            Export format
            <select value={exportFormat} onChange={(e) => setExportFormat(e.target.value)}>
              <option value="json">JSON</option>
              <option value="csv">CSV</option>
            </select>
          </label>
          <button
            disabled={h.busy}
            onClick={() =>
              void h.run(async () => {
                const result = await traceabilityApi.export(
                  projectId,
                  exportFormat,
                  report,
                  exportBaselineVersion || undefined,
                );
                setDownload(result);
                if (typeof URL.createObjectURL === 'function') {
                  const url = URL.createObjectURL(
                    new Blob([result.content], { type: result.mime }),
                  );
                  const a = document.createElement('a');
                  a.href = url;
                  a.download = result.filename;
                  a.click();
                  URL.revokeObjectURL(url);
                }
              })
            }
          >
            Export Traceability Report
          </button>
          {download && (
            <>
              <p role="status">Export ready: {download.filename}</p>
              <pre>{download.content}</pre>
            </>
          )}
          {w.exports.map((e) => (
            <p key={e.id}>
              {e.id} · {e.report} · {e.format} · {when(e.generated_at)} · hash {e.content_hash}
            </p>
          ))}
        </Panel>
      )}
    </>
  );
}
