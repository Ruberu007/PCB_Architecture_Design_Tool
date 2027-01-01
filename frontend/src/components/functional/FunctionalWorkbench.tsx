import { StepHint } from '../engineering/StepHint';
import { functionalHint } from '../../progress/step-hints';
import { plain, readable, when } from '../../utils/format';
import { useState } from 'react';
import { Link } from 'react-router-dom';
import { functionalApi } from '../../api/functional';
import { useFunctionalWorkspace } from '../../hooks/useFunctionalWorkspace';
import { Button } from '../common/Button';
import { Panel, Metric } from '../common/Panel';
import { DetailPanel } from '../common/DetailPanel';
import { FunctionalGraph } from './FunctionalGraph';
import {
  BlockForm,
  DependencyForm,
  InterfaceForm,
  BlockChoice,
  Choice,
  EvidenceChecks,
} from './FunctionalForms';
import {
  emptyBlock,
  categories,
  necessities,
  origins,
  reviews,
  issueStatuses,
  type BlockInput,
  type FunctionalBlock,
  type Dependency,
  type FunctionalInterface,
  type FunctionalIssue,
  type FunctionalWorkspace,
  type Review,
} from '../../types/functional';
const words = readable;
const tabs = [
  'Overview',
  'Diagram',
  'Blocks',
  'Dependencies',
  'Interfaces',
  'Requirement allocation',
  'Missing functions',
  'Engineering issues',
  'Human review',
  'Baseline history',
] as const;
type View = (typeof tabs)[number];
function safeUrl(value: string) {
  try {
    const url = new URL(value);
    return ['http:', 'https:'].includes(url.protocol) ? url.href : undefined;
  } catch {
    return undefined;
  }
}
function Evidence({ ids, w }: { ids: string[]; w: FunctionalWorkspace }) {
  return (
    <section>
      <h3>Stored engineering evidence</h3>
      {!ids.length && <p>No evidence linked. This function/interface is not verified.</p>}
      {ids.map((id) => {
        const e = w.evidence.find((e) => e.id === id);
        const source = e && w.sources.find((s) => s.id === e.source_id);
        return (
          <article className="research-card" key={id}>
            <strong>
              {id} · {e?.claim || 'Evidence is no longer current/approved'}
            </strong>
            {e && (
              <>
                <blockquote>{e.evidence_text}</blockquote>
                <p>
                  {e.support_level} · {plain(e.review_status)} · {JSON.stringify(e.locator)}
                </p>
              </>
            )}
            {source && (
              <p>
                {source.title} · {source.publisher || 'Publisher unknown'} · SHA256{' '}
                {source.content_hash || 'Unknown'}{' '}
                {safeUrl(source.canonical_url) && (
                  <a href={safeUrl(source.canonical_url)} target="_blank" rel="noreferrer">
                    Open source document
                  </a>
                )}
              </p>
            )}
          </article>
        );
      })}
    </section>
  );
}
export function FunctionalWorkbench({ projectId }: { projectId: string }) {
  const s = useFunctionalWorkspace(projectId);
  const w = s.data;
  const [view, setView] = useState<View>('Overview');
  const [blockEdit, setBlockEdit] = useState<{ input: BlockInput; block?: FunctionalBlock } | null>(
    null,
  );
  const [dependencyEdit, setDependencyEdit] = useState<{ record?: Dependency } | null>(null);
  const [interfaceEdit, setInterfaceEdit] = useState<{ record?: FunctionalInterface } | null>(null);
  const [detail, setDetail] = useState<{
    kind: 'block' | 'dependency' | 'interface' | 'allocation';
    id: string;
  } | null>(null);
  const [issueEdit, setIssueEdit] = useState<FunctionalIssue | null>(null);
  const [issueStatus, setIssueStatus] = useState<FunctionalIssue['status']>('UNDER_REVIEW');
  const [issueReason, setIssueReason] = useState('');
  const [allocationOpen, setAllocationOpen] = useState(false);
  const [allocation, setAllocation] = useState({
    block_id: '',
    requirement_id: '',
    reason: '',
    partial: false,
    evidence_ids: [] as string[],
  });
  const [approval, setApproval] = useState(false);
  const [rationale, setRationale] = useState('');
  const [ack, setAck] = useState(false);
  const [history, setHistory] = useState<unknown[] | null>(null);
  const [search, setSearch] = useState('');
  const [category, setCategory] = useState('ALL');
  const [status, setStatus] = useState('ALL');
  const [necessity, setNecessity] = useState('ALL');
  const [origin, setOrigin] = useState('ALL');
  const mutable = w.selection_current && !s.busy;
  const active = w.blocks.filter((b) => !['REJECTED', 'SUPERSEDED'].includes(b.status));
  const current = w.baselines.find((b) => b.status === 'CURRENT');
  const mutate = async (fn: () => Promise<unknown>, close?: () => void) => {
    if (await s.run(fn)) close?.();
  };
  const blockReview = (b: FunctionalBlock, status: Review) =>
    void mutate(() => functionalApi.blockReview(projectId, b.id, b.revision, status));
  const relationReview = (
    kind: 'dependencies' | 'interfaces',
    record: Dependency | FunctionalInterface,
    status: Review,
  ) => void mutate(() => functionalApi.review(projectId, kind, record.id, record.revision, status));
  const suggested = (i: FunctionalIssue) =>
    setBlockEdit({
      input: {
        ...emptyBlock,
        name: i.suggested_name || 'Missing function',
        category: i.suggested_category || 'OTHER',
        necessity: i.category === 'CONDITIONAL_SUPPORT' ? 'CONDITIONALLY_REQUIRED' : 'REQUIRED',
        roles:
          i.category === 'CONDITIONAL_SUPPORT' ? ['SUPPORTING_FUNCTION'] : ['PRIMARY_FUNCTION'],
        description: i.description,
        reason: `Explicit engineer investigation of ${i.id}: ${i.description}`,
        parent_block_id: i.block_ids[0] || null,
        requirement_ids: i.requirement_ids.filter((id) =>
          w.approved_requirements.some((r) => r.id === id),
        ),
        assumptions: [
          'Necessity, integration and implementation remain subject to engineer review',
        ],
      },
    });
  if (s.loading) return <p role="status">Loading functional architecture…</p>;
  if (s.error && !w.fingerprint)
    return (
      <Panel title="Functional architecture unavailable">
        <p role="alert">{s.error}</p>
        <Button onClick={s.refresh}>Retry functional architecture</Button>
      </Panel>
    );
  const selectedBlock =
    detail?.kind === 'block' ? w.blocks.find((b) => b.id === detail.id) : undefined;
  const selectedDependency =
    detail?.kind === 'dependency' ? w.dependencies.find((d) => d.id === detail.id) : undefined;
  const selectedInterface =
    detail?.kind === 'interface' ? w.interfaces.find((i) => i.id === detail.id) : undefined;
  const selectedAllocation =
    detail?.kind === 'allocation' ? w.allocations.find((a) => a.id === detail.id) : undefined;
  const openIssues = w.issues.filter((i) => ['OPEN', 'UNDER_REVIEW'].includes(i.status));
  return (
    <>
      <div className="page-actions">
        <Button onClick={s.refresh} disabled={s.busy}>
          Refresh functional architecture
        </Button>
        <Button
          disabled={!mutable}
          onClick={() => void mutate(() => functionalApi.generate(projectId, false))}
        >
          Derive from approved requirements
        </Button>
        <Button
          disabled={!mutable}
          onClick={() => void mutate(() => functionalApi.generate(projectId, true))}
        >
          AI functional decomposition
        </Button>
        <Button disabled={!mutable} onClick={() => setBlockEdit({ input: { ...emptyBlock } })}>
          Add functional block
        </Button>
      </div>
      <StepHint path="/functional-blocks">{functionalHint(w)}</StepHint>
      <p className="engineering-note">
        A functional block is not a physical part. AI suggestions are not approved, and an assigned
        requirement is not verified yet. Interfaces on this page are not electrically verified
        connections.
      </p>
      {s.error && <p role="alert">{s.error}</p>}
      {s.busy && <p role="status">Saving or validating functional architecture…</p>}
      {!w.selection_current && (
        <Panel
          title={
            w.selection
              ? 'Selected architecture requires review'
              : 'No system architecture has been selected.'
          }
        >
          <p>
            {w.selection
              ? 'The selected baseline is stale. Historical functional records remain visible; select a current architecture before further edits or approval.'
              : 'Select a system architecture before generating or approving functional blocks.'}
          </p>
          <Link to="/architecture-comparison">Open Architecture Comparison</Link>
        </Panel>
      )}
      {w.selection && (
        <Panel title="Selected system architecture">
          <p>
            {w.selection.architecture_id} · {w.selection.baseline.name} · selection {w.selection.id}{' '}
            · revision {w.selection.architecture_revision} ·{' '}
            {plain(w.selection_current ? 'CURRENT' : 'STALE / REVIEW REQUIRED')}
          </p>
          <p>
            Functional architecture:{' '}
            {current
              ? 'Approved by engineer · not electrically verified'
              : w.baselines.some((b) => b.status === 'STALE_REVIEW_REQUIRED')
                ? 'STALE / REVIEW REQUIRED'
                : 'DRAFT / HUMAN REVIEW REQUIRED'}
          </p>
        </Panel>
      )}
      <div className="metrics-row">
        <Metric label="Total functional blocks" value={active.length} />
        <Metric
          label="Approved blocks"
          value={active.filter((b) => b.status === 'APPROVED').length}
        />
        <Metric
          label="Pending blocks"
          value={active.filter((b) => b.status !== 'APPROVED').length}
        />
        <Metric
          label="Missing / incomplete allocations"
          value={w.allocation_matrix.filter((r) => r.status !== 'ALLOCATED').length}
        />
        <Metric
          label="Unresolved critical issues"
          value={openIssues.filter((i) => i.severity === 'CRITICAL').length}
        />
      </div>
      <div
        className="segmented-control functional-tabs"
        role="tablist"
        aria-label="Functional architecture views"
      >
        {tabs.map((t) => (
          <Button
            key={t}
            role="tab"
            aria-selected={view === t}
            variant={view === t ? 'primary' : 'ghost'}
            onClick={() => setView(t)}
          >
            {t}
          </Button>
        ))}
      </div>
      {view === 'Overview' && (
        <Panel title="Functional architecture overview">
          <p>
            {w.approved_requirements.length} current approved requirements · {w.evidence.length}{' '}
            approved evidence records · {w.dependencies.length} logical dependencies ·{' '}
            {w.interfaces.length} interface concepts
          </p>
          <p>
            Allocation coverage:{' '}
            {w.allocation_matrix.filter((r) => r.status === 'ALLOCATED').length} /{' '}
            {w.allocation_matrix.length} fully allocated after human review. This is not compliance
            coverage.
          </p>
          <Button onClick={() => setView('Diagram')}>Open block diagram</Button>
          <Button onClick={() => setView('Missing functions')}>Review missing functions</Button>
          {!w.blocks.length && (
            <p>
              No functional blocks yet. Derive requirement drafts, request AI decomposition, or add
              a justified function manually.
            </p>
          )}
          {w.decomposition_runs.map((run) => (
            <article className="research-card" key={run.id}>
              <h3>
                {run.id} · {words(run.origin)}
              </h3>
              <p>
                {run.provider || 'Deterministic requirement allocation'} {run.model} ·{' '}
                {when(run.created_at)}
              </p>
              <h4>Assumptions</h4>
              <ul>
                {run.assumptions.map((a, n) => (
                  <li key={n}>{a}</li>
                ))}
              </ul>
              <h4>Integration risks</h4>
              <ul>
                {run.risks.map((a, n) => (
                  <li key={n}>{a}</li>
                ))}
              </ul>
            </article>
          ))}
        </Panel>
      )}
      {view === 'Diagram' &&
        (active.length ? (
          <FunctionalGraph
            key={w.fingerprint}
            workspace={w}
            onNode={(id) => setDetail({ kind: 'block', id })}
            onEdge={(kind, id) => setDetail({ kind, id })}
          />
        ) : (
          <p>No active blocks to diagram. Only saved backend relationships will be drawn.</p>
        ))}
      {view === 'Blocks' && (
        <Panel title="Functional block register">
          <div className="functional-filters">
            <label>
              Search functional blocks
              <input value={search} onChange={(e) => setSearch(e.target.value)} />
            </label>
            <Choice
              label="Category filter"
              value={category}
              options={['ALL', ...categories]}
              onChange={setCategory}
            />
            <Choice
              label="Status filter"
              value={status}
              options={['ALL', ...reviews]}
              onChange={setStatus}
            />
            <Choice
              label="Necessity filter"
              value={necessity}
              options={['ALL', ...necessities]}
              onChange={setNecessity}
            />
            <Choice
              label="Origin filter"
              value={origin}
              options={['ALL', ...origins]}
              onChange={setOrigin}
            />
          </div>
          <div className="table-scroll">
            <table>
              <caption>Persisted functional block register</caption>
              <thead>
                <tr>
                  {[
                    'Block ID',
                    'Name',
                    'Category',
                    'Type',
                    'Necessity',
                    'Origin',
                    'Requirements',
                    'Dependencies',
                    'Review',
                    'Actions',
                  ].map((h) => (
                    <th key={h}>{h}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {w.blocks
                  .filter(
                    (b) =>
                      (category === 'ALL' || b.category === category) &&
                      (status === 'ALL' || b.status === status) &&
                      (necessity === 'ALL' || b.necessity === necessity) &&
                      (origin === 'ALL' || b.origin === origin) &&
                      `${b.id} ${b.name} ${b.description}`
                        .toLowerCase()
                        .includes(search.toLowerCase()),
                  )
                  .map((b) => (
                    <tr key={b.id}>
                      <td className="mono">{b.id}</td>
                      <td>
                        {b.name}
                        <small>{words(b.integration)} · NOT VERIFIED</small>
                      </td>
                      <td>{words(b.category)}</td>
                      <td>{b.roles.map(words).join(', ')}</td>
                      <td>{words(b.necessity)}</td>
                      <td>{words(b.origin)}</td>
                      <td>{b.requirement_ids.join(', ') || 'Explicit engineer decision'}</td>
                      <td>{w.dependencies.filter((d) => d.source_block_id === b.id).length}</td>
                      <td>{b.review_required ? 'REVIEW REQUIRED' : words(b.status)}</td>
                      <td>
                        <Button
                          size="small"
                          onClick={() => {
                            setHistory(null);
                            setDetail({ kind: 'block', id: b.id });
                          }}
                        >
                          View {b.id}
                        </Button>
                        <Button
                          size="small"
                          disabled={!mutable}
                          onClick={() => setBlockEdit({ input: b, block: b })}
                        >
                          Edit {b.id}
                        </Button>
                        <Button
                          size="small"
                          disabled={!mutable || b.status === 'APPROVED'}
                          onClick={() => blockReview(b, 'APPROVED')}
                        >
                          Approve {b.id}
                        </Button>
                        <Button
                          size="small"
                          disabled={!mutable || b.status === 'REJECTED'}
                          onClick={() => blockReview(b, 'REJECTED')}
                        >
                          Reject {b.id}
                        </Button>
                        {['DRAFT', 'PENDING_REVIEW'].includes(b.status) && (
                          <Button
                            size="small"
                            disabled={!mutable}
                            onClick={() =>
                              void mutate(() => functionalApi.delete(projectId, b.id, b.revision))
                            }
                          >
                            Delete draft {b.id}
                          </Button>
                        )}
                      </td>
                    </tr>
                  ))}
              </tbody>
            </table>
          </div>
        </Panel>
      )}
      {view === 'Dependencies' && (
        <Panel
          title="Logical block dependencies"
          actions={
            <Button disabled={!mutable} onClick={() => setDependencyEdit({})}>
              Add dependency
            </Button>
          }
        >
          <p>
            Dependency direction describes a functional relationship; it does not specify data or
            electrical direction.
          </p>
          {!w.dependencies.length && (
            <p>No dependencies recorded. None are inferred merely to complete the diagram.</p>
          )}
          {w.dependencies.map((d) => (
            <article className="research-card" key={d.id}>
              <h3>
                {d.id} · {d.source_block_id} → {d.target_block_id}
              </h3>
              <p>
                {words(d.dependency_type)} · {words(d.necessity)} · {words(d.origin)} ·{' '}
                {words(d.status)}
              </p>
              <p>{d.reason}</p>
              <Button onClick={() => setDetail({ kind: 'dependency', id: d.id })}>
                View dependency {d.id}
              </Button>
              <Button disabled={!mutable} onClick={() => setDependencyEdit({ record: d })}>
                Edit dependency {d.id}
              </Button>
              <Button
                disabled={!mutable || d.status === 'APPROVED'}
                onClick={() => relationReview('dependencies', d, 'APPROVED')}
              >
                Approve dependency {d.id}
              </Button>
              <Button
                disabled={!mutable || d.status === 'REJECTED'}
                onClick={() => relationReview('dependencies', d, 'REJECTED')}
              >
                Reject dependency {d.id}
              </Button>
            </article>
          ))}
        </Panel>
      )}
      {view === 'Interfaces' && (
        <Panel
          title="Inter-block functional interfaces"
          actions={
            <Button disabled={!mutable} onClick={() => setInterfaceEdit({})}>
              Add interface
            </Button>
          }
        >
          <div className="table-scroll">
            <table>
              <caption>Stored functional interfaces · not electrically verified</caption>
              <thead>
                <tr>
                  {[
                    'ID',
                    'Source',
                    'Target',
                    'Type',
                    'Direction',
                    'Parameters',
                    'Origin / Review',
                    'Actions',
                  ].map((h) => (
                    <th key={h}>{h}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {w.interfaces.map((i) => (
                  <tr key={i.id}>
                    <td>{i.id}</td>
                    <td>{i.source_block_id}</td>
                    <td>{i.target_block_id}</td>
                    <td>{plain(i.interface_type)}</td>
                    <td>{plain(i.direction)}</td>
                    <td>
                      {i.parameters.length
                        ? i.parameters
                            .map((p) => `${p.name}: ${p.value ?? 'Unknown'} ${p.unit || ''}`)
                            .join('; ')
                        : 'Unknown · no parameters yet'}
                    </td>
                    <td>
                      {words(i.origin)} · {words(i.status)}
                    </td>
                    <td>
                      <Button onClick={() => setDetail({ kind: 'interface', id: i.id })}>
                        View interface {i.id}
                      </Button>
                      <Button disabled={!mutable} onClick={() => setInterfaceEdit({ record: i })}>
                        Edit interface {i.id}
                      </Button>
                      <Button
                        disabled={!mutable || i.status === 'APPROVED'}
                        onClick={() => relationReview('interfaces', i, 'APPROVED')}
                      >
                        Approve interface {i.id}
                      </Button>
                      <Button
                        disabled={!mutable || i.status === 'REJECTED'}
                        onClick={() => relationReview('interfaces', i, 'REJECTED')}
                      >
                        Reject interface {i.id}
                      </Button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          {!w.interfaces.length && (
            <p>No interfaces established; interface types and values remain unknown.</p>
          )}
        </Panel>
      )}
      {view === 'Requirement allocation' && (
        <Panel
          title="Functional requirement allocation"
          actions={
            <Button disabled={!mutable} onClick={() => setAllocationOpen(true)}>
              Add or update allocation
            </Button>
          }
        >
          <p>
            An assigned requirement is not verified yet. Approving a block also reviews its listed
            allocations; partial allocations remain partial.
          </p>
          <div className="table-scroll">
            <table>
              <caption>Approved requirement allocation matrix</caption>
              <thead>
                <tr>
                  {[
                    'Requirement',
                    'Description',
                    'Allocated blocks',
                    'Allocation status',
                    'Evidence',
                    'Review details',
                  ].map((h) => (
                    <th key={h}>{h}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {w.allocation_matrix.map((r) => (
                  <tr key={r.requirement_id}>
                    <td>
                      {r.requirement_id}
                      {r.mandatory && <small>MANDATORY</small>}
                    </td>
                    <td>{r.title}</td>
                    <td>{r.block_ids.join(', ') || 'None'}</td>
                    <td>{words(r.status)}</td>
                    <td>{r.evidence_ids.join(', ') || 'None'}</td>
                    <td>
                      {w.allocations
                        .filter((a) => a.requirement_id === r.requirement_id)
                        .map((a) => (
                          <div key={a.id}>
                            <Button onClick={() => setDetail({ kind: 'allocation', id: a.id })}>
                              {a.id} · {words(a.status)}
                            </Button>
                            <Button
                              disabled={!mutable || a.status === 'APPROVED'}
                              onClick={() =>
                                void mutate(() =>
                                  functionalApi.review(
                                    projectId,
                                    'allocations',
                                    a.id,
                                    a.revision,
                                    'APPROVED',
                                  ),
                                )
                              }
                            >
                              Approve allocation {a.id}
                            </Button>
                            <Button
                              disabled={!mutable || a.status === 'REJECTED'}
                              onClick={() =>
                                void mutate(() =>
                                  functionalApi.review(
                                    projectId,
                                    'allocations',
                                    a.id,
                                    a.revision,
                                    'REJECTED',
                                  ),
                                )
                              }
                            >
                              Reject allocation {a.id}
                            </Button>
                          </div>
                        ))}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Panel>
      )}
      {(view === 'Missing functions' || view === 'Engineering issues') && (
        <Panel
          title={
            view === 'Missing functions'
              ? 'Missing and conditional supporting functions'
              : 'Functional engineering issues'
          }
        >
          <p>
            Rules identify functional allocation gaps and contextual support investigations.
            Integrated support may be represented inside an existing host. A suggestion is never a
            mandatory separate IC.
          </p>
          <div className="metrics-row">
            {['CRITICAL', 'HIGH', 'MEDIUM', 'LOW', 'INFO'].map((level) => (
              <Metric
                key={level}
                label={level}
                value={openIssues.filter((i) => i.severity === level).length}
              />
            ))}
          </div>
          {w.issues
            .filter(
              (i) =>
                view === 'Engineering issues' ||
                ['MISSING_ALLOCATION', 'CONDITIONAL_SUPPORT', 'AI_MISSING'].includes(i.category),
            )
            .map((i) => (
              <article className="research-card" key={i.id}>
                <h3>
                  {plain(i.severity)} · {words(i.category)}
                </h3>
                <p>{i.description}</p>
                <p>
                  Blocks: {i.block_ids.join(', ') || 'Unallocated'} · Requirements:{' '}
                  {i.requirement_ids.join(', ') || 'None'} · Evidence:{' '}
                  {i.evidence_ids.join(', ') || 'None'} · {words(i.origin)} · {words(i.status)}
                </p>
                {i.rationale && <p>Engineer rationale: {i.rationale}</p>}
                {i.suggested_category && (
                  <Button disabled={!mutable} onClick={() => suggested(i)}>
                    Add suggested block: {i.suggested_name}
                  </Button>
                )}
                <Button
                  disabled={!mutable}
                  onClick={() => {
                    setIssueEdit(i);
                    setIssueReason(i.rationale);
                    setIssueStatus('UNDER_REVIEW');
                  }}
                >
                  Review issue {i.id.slice(0, 11)}
                </Button>
              </article>
            ))}
          {!w.issues.length && (
            <p>
              No issues detected by the available functional rules. Electrical verification has not
              run.
            </p>
          )}
        </Panel>
      )}
      {(view === 'Engineering issues' || view === 'Baseline history') &&
        !!w.issue_review_history?.length && (
          <Panel title="Functional issue decision history">
            <p>
              Historical and changed-context decisions remain visible. They do not waive a current
              issue unless its condition still matches.
            </p>
            {w.issue_review_history.map((decision, index) => (
              <article className="research-card" key={`${decision.issue_id}-${index}`}>
                <strong>
                  {decision.issue_id} · {decision.status} · {decision.selection_id}
                </strong>
                <p>{decision.rationale}</p>
                <p>
                  {decision.applicable
                    ? 'Applicable to the current condition'
                    : 'Historical decision; current condition requires review'}
                </p>
              </article>
            ))}
          </Panel>
        )}
      {view === 'Human review' && (
        <Panel title="Functional architecture review">
          <p>
            {active.filter((b) => b.status === 'APPROVED').length} approved of {active.length}{' '}
            active blocks · {w.allocation_matrix.filter((a) => a.status === 'ALLOCATED').length}/
            {w.allocation_matrix.length} requirements fully allocated ·{' '}
            {w.issues.filter((i) => i.category === 'UNRESOLVED_INTERFACE').length} unresolved
            interfaces · {openIssues.filter((i) => i.severity === 'CRITICAL').length} critical
            issues
          </p>
          <p>
            Review required blocks, dependencies and interfaces, then validate the current graph.
            Permitted exceptions require explicit acknowledgment and rationale. Invalid graph
            references cannot be waived.
          </p>
          <Button
            disabled={!mutable}
            onClick={() => void mutate(() => functionalApi.validate(projectId))}
          >
            Validate functional architecture
          </Button>
          <Button
            disabled={!mutable || !w.validations.some((v) => v.fingerprint === w.fingerprint)}
            onClick={() => {
              setApproval(true);
              setAck(false);
              setRationale('');
            }}
          >
            Approve functional architecture
          </Button>
          <h3>Validation history</h3>
          {w.validations.map((v) => (
            <details key={v.id}>
              <summary>
                {v.id} · {when(v.created_at)} ·{' '}
                {plain(v.fingerprint === w.fingerprint ? 'CURRENT' : 'STALE / REVIEW REQUIRED')} ·{' '}
                {v.issues.length} issues
              </summary>
              <pre className="comparison-audit">{JSON.stringify(v, null, 2)}</pre>
            </details>
          ))}
        </Panel>
      )}
      {view === 'Baseline history' && (
        <Panel title="Functional architecture baselines">
          {!w.baselines.length && <p>No engineer-approved functional baseline yet.</p>}
          {w.baselines.map((b) => (
            <article className="research-card" key={b.id}>
              <h3>
                {b.id} · {words(b.status)}
              </h3>
              <p>
                {b.architecture_id} · selection {b.selection_id} · {plain(b.actor)} ·{' '}
                {when(b.created_at)}
              </p>
              <p>{b.rationale}</p>
              <p>
                {b.blocks.length} approved blocks · {b.dependencies.length} approved dependencies ·{' '}
                {b.interfaces.length} approved interfaces · {b.allocations.length} approved
                allocations · acknowledgment {b.acknowledged ? 'YES' : 'NO'}
              </p>
              <p>Approving these blocks does not verify a schematic.</p>
              <details>
                <summary>Frozen baseline, unresolved issues and provenance</summary>
                <pre className="comparison-audit">{JSON.stringify(b, null, 2)}</pre>
              </details>
            </article>
          ))}
        </Panel>
      )}
      <DetailPanel
        open={!!blockEdit}
        onOpenChange={(v) => {
          if (!v) setBlockEdit(null);
        }}
        title={blockEdit?.block ? `Edit ${blockEdit.block.id}` : 'Add functional block'}
        description="Preserve function, provenance, necessity and implementation uncertainty."
      >
        {s.error && <p role="alert">{s.error}</p>}
        {blockEdit && (
          <BlockForm
            initial={blockEdit.input}
            id={blockEdit.block?.id}
            w={w}
            busy={!mutable}
            onSave={(input) =>
              void mutate(
                () =>
                  functionalApi.block(
                    projectId,
                    input,
                    blockEdit.block?.id,
                    blockEdit.block?.revision,
                  ),
                () => setBlockEdit(null),
              )
            }
          />
        )}
      </DetailPanel>
      <DetailPanel
        open={!!dependencyEdit}
        onOpenChange={(v) => {
          if (!v) setDependencyEdit(null);
        }}
        title={dependencyEdit?.record ? `Edit ${dependencyEdit.record.id}` : 'Add dependency'}
        description="Logical dependency with explicit necessity and reason."
      >
        {s.error && <p role="alert">{s.error}</p>}
        {dependencyEdit && (
          <DependencyForm
            initial={
              dependencyEdit.record || {
                source_block_id: '',
                target_block_id: '',
                dependency_type: 'REQUIRES',
                necessity: 'CONDITIONALLY_REQUIRED',
                reason: '',
                evidence_ids: [],
              }
            }
            w={w}
            busy={!mutable}
            onSave={(input) =>
              void mutate(
                () =>
                  functionalApi.dependency(
                    projectId,
                    input,
                    dependencyEdit.record?.id,
                    dependencyEdit.record?.revision,
                  ),
                () => setDependencyEdit(null),
              )
            }
          />
        )}
      </DetailPanel>
      <DetailPanel
        open={!!interfaceEdit}
        onOpenChange={(v) => {
          if (!v) setInterfaceEdit(null);
        }}
        title={
          interfaceEdit?.record ? `Edit ${interfaceEdit.record.id}` : 'Add functional interface'
        }
        description="Data direction is relative to the source block; unknown values remain unknown."
      >
        {s.error && <p role="alert">{s.error}</p>}
        {interfaceEdit && (
          <InterfaceForm
            initial={
              interfaceEdit.record || {
                source_block_id: '',
                target_block_id: '',
                interface_type: 'OTHER',
                direction: 'UNSPECIFIED',
                description: '',
                parameters: [],
                evidence_ids: [],
                assumptions: [],
              }
            }
            w={w}
            busy={!mutable}
            onSave={(input) =>
              void mutate(
                () =>
                  functionalApi.interface(
                    projectId,
                    input,
                    interfaceEdit.record?.id,
                    interfaceEdit.record?.revision,
                  ),
                () => setInterfaceEdit(null),
              )
            }
          />
        )}
      </DetailPanel>
      <DetailPanel
        open={!!detail}
        onOpenChange={(v) => {
          if (!v) {
            setDetail(null);
            setHistory(null);
          }
        }}
        title={detail ? `${words(detail.kind)} ${detail.id}` : 'Functional details'}
        description="Functional intent, allocations and source evidence are not electrical verification."
      >
        {selectedBlock && (
          <>
            <h3>{selectedBlock.name}</h3>
            <p>{selectedBlock.description}</p>
            <dl className="compact-dl">
              {Object.entries({
                Category: selectedBlock.category,
                Type: selectedBlock.roles.join(', '),
                Necessity: selectedBlock.necessity,
                Origin: selectedBlock.origin,
                Review: selectedBlock.status,
                Integration: selectedBlock.integration,
                'Integrated into': selectedBlock.integrated_into || 'UNDECIDED',
                Parent: selectedBlock.parent_block_id || 'None',
                Reason: selectedBlock.reason,
                Requirements: selectedBlock.requirement_ids.join(', '),
                Capabilities: selectedBlock.capability_ids.join(', '),
                Assumptions: selectedBlock.assumptions.join('; '),
                Limitations: selectedBlock.limitations.join('; '),
              }).map(([key, value]) => (
                <div key={key}>
                  <dt>{key}</dt>
                  <dd>{value || 'None recorded'}</dd>
                </div>
              ))}
            </dl>
            <Evidence ids={selectedBlock.evidence_ids} w={w} />
            <h3>Dependencies and interfaces</h3>
            <p>
              {w.dependencies
                .filter(
                  (d) =>
                    d.source_block_id === selectedBlock.id ||
                    d.target_block_id === selectedBlock.id,
                )
                .map(
                  (d) => `${d.id}: ${d.source_block_id} ${d.dependency_type} ${d.target_block_id}`,
                )
                .join('; ') || 'No dependencies recorded'}
            </p>
            <p>
              {w.interfaces
                .filter(
                  (i) =>
                    i.source_block_id === selectedBlock.id ||
                    i.target_block_id === selectedBlock.id,
                )
                .map((i) => `${i.id}: ${i.interface_type} ${i.direction}`)
                .join('; ') || 'No interfaces recorded'}
            </p>
            <h3>Known issues</h3>
            {w.issues
              .filter((i) => i.block_ids.includes(selectedBlock.id))
              .map((i) => (
                <p key={i.id}>
                  {plain(i.severity)} · {i.description}
                </p>
              ))}
            <details>
              <summary>Original suggestion (retained)</summary>
              <pre className="comparison-audit">
                {JSON.stringify(selectedBlock.original, null, 2)}
              </pre>
            </details>
            <Button
              disabled={!mutable}
              onClick={() => {
                setBlockEdit({ input: selectedBlock, block: selectedBlock });
                setDetail(null);
              }}
            >
              Edit this block
            </Button>
            <Button
              onClick={() => {
                void functionalApi
                  .history(projectId, selectedBlock.id)
                  .then(setHistory)
                  .catch(() => setHistory(['Revision history unavailable; refresh and retry']));
              }}
            >
              Load revision history
            </Button>
            {history && <pre className="comparison-audit">{JSON.stringify(history, null, 2)}</pre>}
          </>
        )}
        {selectedDependency && (
          <>
            <h3>
              {selectedDependency.source_block_id} → {selectedDependency.target_block_id}
            </h3>
            <p>
              {words(selectedDependency.dependency_type)} · {words(selectedDependency.necessity)} ·{' '}
              {words(selectedDependency.origin)} · {words(selectedDependency.status)}
            </p>
            <p>{selectedDependency.reason}</p>
            <Evidence ids={selectedDependency.evidence_ids} w={w} />
          </>
        )}
        {selectedInterface && (
          <>
            <h3>
              {selectedInterface.source_block_id} → {selectedInterface.target_block_id}
            </h3>
            <p>
              {plain(selectedInterface.interface_type)} · {plain(selectedInterface.direction)} ·{' '}
              {words(selectedInterface.origin)} · {words(selectedInterface.status)}
            </p>
            <p>{selectedInterface.description}</p>
            <ul>
              {selectedInterface.parameters.map((p) => (
                <li key={p.name}>
                  {p.name}: {p.value ?? 'Unknown'} {p.unit || ''} · evidence{' '}
                  {p.evidence_ids.join(', ') || 'None'}
                </li>
              ))}
            </ul>
            <p>{selectedInterface.assumptions.join('; ')}</p>
            <Evidence ids={selectedInterface.evidence_ids} w={w} />
          </>
        )}
        {selectedAllocation && (
          <>
            <h3>
              {selectedAllocation.requirement_id} → {selectedAllocation.block_id}
            </h3>
            <p>
              {w.approved_requirements.find((r) => r.id === selectedAllocation.requirement_id)
                ?.content.description || 'Requirement no longer approved'}
            </p>
            <p>{w.blocks.find((b) => b.id === selectedAllocation.block_id)?.name}</p>
            <p>
              {selectedAllocation.reason} ·{' '}
              {plain(selectedAllocation.partial ? 'PARTIAL' : 'Full functional allocation')} ·{' '}
              {words(selectedAllocation.status)}
            </p>
            <Evidence ids={selectedAllocation.evidence_ids} w={w} />
          </>
        )}
      </DetailPanel>
      <DetailPanel
        open={!!issueEdit}
        onOpenChange={(v) => {
          if (!v) setIssueEdit(null);
        }}
        title="Review functional issue"
        description="Rule conditions remain visible until fixed; risk acceptance does not establish verification."
      >
        {issueEdit && (
          <form
            className="comparison-form"
            onSubmit={(e) => {
              e.preventDefault();
              void mutate(
                () => functionalApi.issueReview(projectId, issueEdit.id, issueStatus, issueReason),
                () => setIssueEdit(null),
              );
            }}
          >
            <p>{issueEdit.description}</p>
            <Choice
              label="Issue review status"
              value={issueStatus}
              options={issueStatuses}
              onChange={setIssueStatus}
            />
            <label>
              Issue review rationale
              <textarea
                value={issueReason}
                required
                onChange={(e) => setIssueReason(e.target.value)}
              />
            </label>
            {s.error && <p role="alert">{s.error}</p>}
            <Button disabled={!mutable} type="submit">
              Save issue review
            </Button>
          </form>
        )}
      </DetailPanel>
      <DetailPanel
        open={allocationOpen}
        onOpenChange={setAllocationOpen}
        title="Allocate approved requirement"
        description="Allocate functional responsibility without claiming verified compliance."
      >
        <form
          className="comparison-form"
          onSubmit={(e) => {
            e.preventDefault();
            void mutate(
              () => functionalApi.allocation(projectId, allocation),
              () => setAllocationOpen(false),
            );
          }}
        >
          <BlockChoice
            label="Allocation block"
            value={allocation.block_id}
            w={w}
            onChange={(block_id) => setAllocation({ ...allocation, block_id })}
          />
          <label>
            Approved requirement
            <select
              value={allocation.requirement_id}
              onChange={(e) => setAllocation({ ...allocation, requirement_id: e.target.value })}
            >
              <option value="">Select approved requirement</option>
              {w.approved_requirements.map((r) => (
                <option key={r.id} value={r.id}>
                  {r.id} · {r.content.title}
                </option>
              ))}
            </select>
          </label>
          <label>
            Allocation reason
            <textarea
              value={allocation.reason}
              required
              onChange={(e) => setAllocation({ ...allocation, reason: e.target.value })}
            />
          </label>
          <label className="checkbox-row">
            <input
              type="checkbox"
              checked={allocation.partial}
              onChange={(e) => setAllocation({ ...allocation, partial: e.target.checked })}
            />
            Partial functional allocation only
          </label>
          <EvidenceChecks
            w={w}
            value={allocation.evidence_ids}
            onChange={(evidence_ids) => setAllocation({ ...allocation, evidence_ids })}
          />
          {s.error && <p role="alert">{s.error}</p>}
          <Button disabled={!mutable} type="submit">
            Save requirement allocation
          </Button>
        </form>
      </DetailPanel>
      <DetailPanel
        open={approval}
        onOpenChange={setApproval}
        title="Approve functional architecture baseline"
        description="An explicit local engineer decision, not AI approval or a verified schematic."
        modal
      >
        <form
          className="comparison-form"
          onSubmit={(e) => {
            e.preventDefault();
            void mutate(
              () => functionalApi.approve(projectId, w.fingerprint, rationale, ack),
              () => {
                setApproval(false);
                setView('Baseline history');
              },
            );
          }}
        >
          <p role="alert">
            {openIssues.filter((i) => i.severity === 'CRITICAL').length} unresolved critical issues;{' '}
            {w.allocation_matrix.filter((r) => r.mandatory && r.status !== 'ALLOCATED').length}{' '}
            mandatory allocation gaps. Known assumptions, unreviewed records and interface unknowns
            remain in the audit baseline.
          </p>
          <label>
            Approval rationale
            <textarea required value={rationale} onChange={(e) => setRationale(e.target.value)} />
          </label>
          <label className="checkbox-row">
            <input type="checkbox" checked={ack} onChange={(e) => setAck(e.target.checked)} />I
            acknowledge the recorded unresolved issues, missing functions, interface unknowns,
            unreviewed records and assumptions. This approves functional intent, not electrical
            verification.
          </label>
          {s.error && <p role="alert">{s.error}</p>}
          <Button type="submit" variant="primary" disabled={!mutable || !rationale.trim()}>
            Confirm functional baseline approval
          </Button>
          <Button onClick={() => setApproval(false)}>Cancel</Button>
        </form>
      </DetailPanel>
    </>
  );
}
