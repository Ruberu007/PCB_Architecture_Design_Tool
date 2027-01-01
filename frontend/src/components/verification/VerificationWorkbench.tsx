import { StepHint } from '../engineering/StepHint';
import { verificationHint } from '../../progress/step-hints';
import { useEngineerName } from '../../hooks/useEngineerName';
import { plain, when } from '../../utils/format';
import { useState } from 'react';
import { Link } from 'react-router-dom';
import { useVerificationWorkspace } from '../../hooks/useVerificationWorkspace';
import { verificationApi } from '../../api/verification';
import { parameterText } from '../../types/components';
import type { VerificationResult } from '../../types/verification';
import { Panel, Metric } from '../common/Panel';
import { Button } from '../common/Button';
import { DetailPanel } from '../common/DetailPanel';
import { StatusBadge } from '../common/StatusBadge';
import { VerificationForm, type EditForm } from './VerificationForms';
export function VerificationWorkbench({ projectId }: { projectId: string }) {
  const session = useVerificationWorkspace(projectId);
  const w = session.data;
  const [actor, setActor] = useEngineerName();
  const [search, setSearch] = useState('');
  const [filter, setFilter] = useState('');
  const [selected, setSelected] = useState('');
  const [runScope, setRunScope] = useState<string[]>([]);
  const [form, setForm] = useState<EditForm | null>(null);
  const [review, setReview] = useState<{
    id: string;
    requirement_id: string;
    evidence?: boolean;
  } | null>(null);
  const [action, setAction] = useState('REVIEWED');
  const [evidenceReviewStatus, setEvidenceReviewStatus] = useState('REVIEWED');
  const [rationale, setRationale] = useState('');
  const [risk, setRisk] = useState('');
  const [corrective, setCorrective] = useState('');
  const [approving, setApproving] = useState(false);
  const [ack, setAck] = useState(false);
  const [previousRun, setPreviousRun] = useState('');
  const [baselineVersion, setBaselineVersion] = useState<number | null>(null);
  const [audit, setAudit] = useState<Awaited<ReturnType<typeof verificationApi.history>>>([]);
  if (session.loading) return <p role="status">Loading requirement verification…</p>;
  if (!w)
    return (
      <div role="alert">
        {session.error || 'Verification unavailable'}
        <Button onClick={session.refresh}>Retry</Button>
      </div>
    );
  const requirementId = selected || w.requirements[0]?.id || '';
  const requirement = w.requirements.find((r) => r.id === requirementId);
  const result = w.results.find((r) => r.requirement_id === requirementId);
  const plan = w.plans.find((p) => p.input.requirement_id === requirementId);
  const active = w.runs.find((r) => ['QUEUED', 'RUNNING'].includes(r.status));
  const latest = w.runs.filter((r) => r.results.length).at(-1);
  const editable = !session.busy && !!actor.trim();
  const runnable = editable && w.prerequisite_met && !active;
  const mutation = (path: string, input: unknown, revision?: number) =>
    session.run(() =>
      verificationApi.mutate(
        projectId,
        path,
        { input, expected_revision: revision ?? null, expected_fingerprint: w.fingerprint, actor },
        revision === undefined ? 'POST' : 'PATCH',
      ),
    );
  const start = (ids: string[], affected_only: boolean) =>
    session.run(() =>
      verificationApi.mutate(projectId, 'run', {
        expected_fingerprint: w.fingerprint,
        requirement_ids: ids,
        affected_only,
      }),
    );
  const rows = w.requirements.filter((r) => {
    const v = w.results.find((v) => v.requirement_id === r.id);
    return (
      `${r.id} ${r.content.title}`.toLowerCase().includes(search.toLowerCase()) &&
      (!filter || (filter === 'STALE' ? v?.execution_state : (v?.outcome ?? 'NOT_RUN')) === filter)
    );
  });
  const evidenceViewer = (ids: string[]) =>
    ids.length ? (
      ids.map((id) => {
        const parameter = w.parameters.find((p) => p.evidence.id === id);
        const manual = w.evidence.find((e) => e.evidence.id === id || e.id === id);
        const evidence = parameter?.evidence ?? manual?.evidence;
        const source = manual?.source ?? w.sources.find((s) => s.id === evidence?.source_id);
        return (
          <details key={id} className="verification-details">
            <summary>
              {id} ·{' '}
              {plain(parameter?.parameter ?? manual?.input.parameter ?? 'Evidence reference')}
            </summary>
            {evidence ? (
              <>
                <p>{evidence.evidence_text}</p>
                <p>
                  Review: {plain(evidence.review_status)} · {plain(evidence.extraction_method)}
                </p>
                <p>
                  Location:{' '}
                  {Object.entries(evidence.locator)
                    .filter(([, v]) => v != null)
                    .map(([k, v]) => `${k}: ${v}`)
                    .join(' · ') || 'Not supplied'}
                </p>
                <p>
                  Source hash: <code>{evidence.source_hash}</code>
                </p>
              </>
            ) : (
              <p>Source details are unavailable; the reference is retained.</p>
            )}
            {source && (
              <>
                <p>
                  {source.manufacturer || source.publisher || 'Engineer record'} · {source.title} ·
                  revision {source.document_revision || 'Not supplied'}
                </p>
                {/^https?:\/\//.test(source.canonical_url) && (
                  <a href={source.canonical_url} target="_blank" rel="noreferrer">
                    Open source document
                  </a>
                )}
              </>
            )}
            {manual && (
              <p>
                {plain(manual.attachment_status)} · {manual.input.report_reference} ·{' '}
                {manual.input.date} · {manual.input.engineer}
              </p>
            )}
            {parameter && <p>Conditions: {JSON.stringify(parameter.conditions)}</p>}
          </details>
        );
      })
    ) : (
      <p>No supporting evidence linked.</p>
    );
  const inspectResult = (r: VerificationResult, archived = false) => (
    <>
      <div className="inline-badges">
        <StatusBadge status={r.outcome} />
        <StatusBadge status={r.execution_state} />
        <StatusBadge status={r.reviewed_status} />
      </div>
      <p>{r.summary}</p>
      <p>
        {plain(r.method)} · {plain(r.scope)} · {r.id}
      </p>
      {r.checks.map((check) => (
        <details className="verification-details" key={check.id} open>
          <summary>
            {check.spec.key} · {plain(check.spec.parameter)} · {plain(check.status)}
          </summary>
          <p>
            Required: {parameterText(check.spec.expected)} {check.spec.unit} ·{' '}
            {check.spec.operation}
          </p>
          <p>
            Actual: {parameterText(check.actual_value)} {check.actual_unit ?? 'unit not recorded'}
          </p>
          <p>{check.explanation}</p>
          <p>
            Implementations: {check.spec.selection_ids.join(', ') || 'Requirement mappings'} · peer{' '}
            {check.spec.peer_selection_id || 'Unmapped'} ·{' '}
            {check.spec.implementation_id || 'No specific interface / rail'}
          </p>
          <p>Conditions: {JSON.stringify(check.spec.conditions)}</p>
          {[...check.missing_information, ...check.limitations].map((v, i) => (
            <p key={i}>{v}</p>
          ))}
          {archived ? (
            <p>
              Frozen evidence references: {check.evidence_ids.join(', ') || 'None'}. Hashes and
              document revisions are preserved in the archived calculations.
            </p>
          ) : (
            evidenceViewer(check.evidence_ids)
          )}
        </details>
      ))}
      <h3>Assumptions and limits</h3>
      {[...r.assumptions, ...r.limitations].map((v, i) => (
        <p key={i}>{v}</p>
      ))}
      {!archived && (
        <>
          <Button
            disabled={!editable || r.execution_state !== 'COMPLETED'}
            onClick={() => {
              setReview(r);
              setRationale('');
              setRisk('');
              setCorrective('');
              setAction('REVIEWED');
            }}
          >
            Review result
          </Button>
          <Button disabled={!runnable} onClick={() => void start([r.requirement_id], false)}>
            Reverify requirement
          </Button>
        </>
      )}
    </>
  );
  const c = w.coverage;
  const archived = w.runs.find((r) => r.id === previousRun);
  const frozen = w.baselines.find((b) => b.version === baselineVersion);
  return (
    <>
      <StepHint path="/verification">{verificationHint(w)}</StepHint>
      <Panel
        title="Requirement verification"
        description={w.prerequisite_message}
        actions={
          <Button disabled={session.busy} onClick={session.refresh}>
            Refresh
          </Button>
        }
      >
        {session.error && <p role="alert">{session.error}</p>}
        <label className="form-field">
          Engineer name
          <input
            value={actor}
            onChange={(e) => setActor(e.target.value)}
            placeholder="Required for audited changes"
          />
        </label>
        <small>Local engineer attribution is unauthenticated.</small>
        <div className="graph-toolbar">
          <Button
            disabled={!editable || !w.requirements.length}
            onClick={() =>
              void session.run(() =>
                verificationApi.mutate(projectId, 'plans/generate', {
                  expected_fingerprint: w.fingerprint,
                  actor,
                }),
              )
            }
          >
            Generate plans
          </Button>
          <Button
            variant="primary"
            disabled={!runnable || !w.plans.length}
            onClick={() => void start([], false)}
          >
            Run verification
          </Button>
          <Button
            disabled={!runnable || !runScope.length}
            onClick={() => void start(runScope, false)}
          >
            Run selected requirements
          </Button>
          <Button disabled={!runnable || !w.plans.length} onClick={() => void start([], true)}>
            Reverify affected requirements
          </Button>
          <Button
            disabled={!editable || !latest || latest.status !== 'COMPLETED'}
            onClick={() => {
              setApproving(true);
              setRationale('');
              setAck(false);
            }}
          >
            Approve verification report
          </Button>
        </div>
        {active && (
          <p role="status">
            {active.id}: {plain(active.status)}{' '}
            <Button
              onClick={() =>
                void session.run(() =>
                  verificationApi.mutate(projectId, `runs/${active.id}/cancel`),
                )
              }
            >
              Cancel run
            </Button>
          </p>
        )}
        {w.baseline_refs && (
          <p className="mono">
            {w.baseline_refs.architecture_id} · {w.baseline_refs.functional_baseline_id} ·{' '}
            {w.baseline_refs.power_baseline_id} · {w.baseline_refs.component_baseline_id}@
            {w.baseline_refs.component_baseline_version}
          </p>
        )}
        <p>
          Analytical PASS does not establish a physical test or certification. Report approval
          preserves unresolved outcomes.
        </p>
        <Link to="/component-selection">Review component architecture</Link>
      </Panel>
      <div className="metrics-row">
        <Metric
          label="Total requirements"
          value={c.total_requirements}
          detail="All approved requirements"
        />
        <Metric
          label="Evaluated"
          value={c.evaluated}
          detail={`${c.evaluation_percent.toFixed(1)}% of ${c.total_requirements}; stale / not run excluded`}
        />
        {(['pass', 'fail', 'warning', 'not_verified'] as const).map((key) => (
          <Metric
            key={key}
            label={key.toUpperCase().replace('_', ' ')}
            value={c[key]}
            detail={`${c.total_requirements ? ((100 * c[key]) / c.total_requirements).toFixed(1) : '0'}% of all approved requirements`}
          />
        ))}
      </div>
      <Panel title="Verification coverage">
        <p>
          Planning: {c.with_plans}/{c.total_requirements} ({c.planning_percent.toFixed(1)}%).
          Evidence linked: {c.with_evidence}/{c.total_requirements}. Stale: {c.stale}. PASS among
          evaluated: {c.pass}/{c.evaluated} ({c.success_rate_percent.toFixed(1)}%). Evidence
          presence alone does not establish a pass.
        </p>
      </Panel>
      <Panel
        title="Requirement verification matrix"
        description="Select a requirement to inspect its plan, mappings, checks, evidence and calculations."
      >
        <div className="graph-toolbar">
          <label>
            Search requirements
            <input value={search} onChange={(e) => setSearch(e.target.value)} />
          </label>
          <label>
            Result filter
            <select value={filter} onChange={(e) => setFilter(e.target.value)}>
              {['', 'PASS', 'FAIL', 'WARNING', 'NOT_VERIFIED', 'NOT_RUN', 'STALE'].map((v) => (
                <option key={v} value={v}>
                  {plain(v || 'All results')}
                </option>
              ))}
            </select>
          </label>
        </div>
        <div className="table-scroll">
          <table>
            <caption className="sr-only">Requirement verification matrix</caption>
            <thead>
              <tr>
                {[
                  'Run selection',
                  'Requirement',
                  'Implementation',
                  'Plan',
                  'Result',
                  'Execution',
                  'Review',
                ].map((v) => (
                  <th scope="col" key={v}>
                    {v}
                  </th>
                ))}
              </tr>
            </thead>
            <tbody>
              {rows.map((r) => {
                const v = w.results.find((v) => v.requirement_id === r.id);
                const p = w.plans.find((p) => p.input.requirement_id === r.id);
                return (
                  <tr key={r.id}>
                    <td>
                      <input
                        aria-label={`Select ${r.id} for run`}
                        type="checkbox"
                        checked={runScope.includes(r.id)}
                        onChange={(e) =>
                          setRunScope(
                            e.target.checked
                              ? [...runScope, r.id]
                              : runScope.filter((id) => id !== r.id),
                          )
                        }
                      />
                    </td>
                    <td>
                      <button className="text-button" onClick={() => setSelected(r.id)}>
                        {r.id} · {r.content.title}
                      </button>
                    </td>
                    <td>
                      {w.links
                        .filter((l) => l.input.requirement_id === r.id)
                        .map((l) => l.input.implementation_id)
                        .join(', ') || 'Unmapped'}
                    </td>
                    <td>
                      {plain(p?.input.method ?? 'No plan')}
                      <small>{plain(p?.input.status)}</small>
                    </td>
                    <td>{v ? <StatusBadge status={v.outcome} /> : 'Not run yet'}</td>
                    <td>{plain(v?.execution_state ?? 'NOT_RUN')}</td>
                    <td>{plain(v?.reviewed_status ?? 'Pending')}</td>
                  </tr>
                );
              })}
              {!rows.length && (
                <tr>
                  <td colSpan={7}>No requirements match.</td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </Panel>
      {requirement && (
        <Panel
          title={`Selected requirement: ${requirement.id}`}
          description={requirement.content.title}
        >
          <p>{requirement.content.description}</p>
          <p>
            Approved target: {JSON.stringify(requirement.content.target)} {requirement.content.unit}{' '}
            · content revision {requirement.content_revision}
          </p>
          <div className="graph-toolbar">
            {plan && (
              <Button disabled={!editable} onClick={() => setForm({ kind: 'plan', record: plan })}>
                Review verification plan
              </Button>
            )}
            <Button disabled={!editable} onClick={() => setForm({ kind: 'link' })}>
              Map implementation
            </Button>
            <Button
              disabled={!editable || !w.baseline_refs}
              onClick={() => setForm({ kind: 'evidence' })}
            >
              Add test evidence
            </Button>
            <Button disabled={!editable} onClick={() => setForm({ kind: 'assumption' })}>
              Add assumption
            </Button>
            <Button
              disabled={!editable}
              onClick={() =>
                void session.run(() =>
                  verificationApi.mutate(projectId, 'analyze-ai', {
                    requirement_id: requirement.id,
                  }),
                )
              }
            >
              Request AI advice
            </Button>
          </div>
          {plan && (
            <details>
              <summary>
                Plan {plan.id} · {plain(plan.input.status)}
              </summary>
              <p>{plan.input.acceptance_criteria}</p>
              <p>{plan.input.required_inputs.join(' · ')}</p>
              {plan.input.required_evidence.map((e, i) => (
                <p key={i}>
                  {plain(e.evidence_type)} · {e.required_scope} · {e.rationale}
                </p>
              ))}
            </details>
          )}
          {w.links
            .filter((l) => l.input.requirement_id === requirement.id)
            .map((l) => (
              <p key={l.id}>
                {l.id} · {l.input.implementation_id} · {l.input.relationship} · {plain(l.origin)} ·{' '}
                {l.input.rationale}{' '}
                {!l.id.startsWith('DERIVED:') && (
                  <Button disabled={!editable} onClick={() => setForm({ kind: 'link', record: l })}>
                    Edit mapping
                  </Button>
                )}
              </p>
            ))}
          {result ? (
            inspectResult(result)
          ) : (
            <p>No result yet. Review the plan, then run verification.</p>
          )}
          <h3>Calculation inspector</h3>
          {w.calculations
            .filter((x) => result?.calculation_ids.includes(x.id))
            .map((x) => (
              <details key={x.id}>
                <summary>
                  {x.id} · {x.formula}
                </summary>
                <p>
                  Output: {parameterText(x.result)} {x.unit} · version {x.calculation_version} ·{' '}
                  {when(x.calculated_at)}
                </p>
                {x.inputs.map((input, index) => (
                  <p key={index}>
                    {input.reference} · {input.label}: {parameterText(input.value)} {input.unit} ·
                    document {input.document_revision ?? 'Not supplied'} · hash{' '}
                    {input.source_hash ?? 'Not supplied'} · {JSON.stringify(input.conditions)}
                  </p>
                ))}
                {x.assumptions.map((a, i) => (
                  <p key={i}>{a}</p>
                ))}
              </details>
            ))}
          {w.assumptions
            .filter((a) => a.input.requirement_ids.includes(requirement.id))
            .map((a) => (
              <article key={a.id}>
                <p>
                  {a.id} · {a.input.description} · impact: {a.input.impact} · source:{' '}
                  {a.input.source} · {a.input.accepted ? 'Accepted assumption' : 'Not accepted'}
                </p>
                <Button
                  disabled={!editable}
                  onClick={() => setForm({ kind: 'assumption', record: a })}
                >
                  Review assumption
                </Button>
              </article>
            ))}
          {w.ai_suggestions
            .filter((a) => a.input.requirement_id === requirement.id)
            .map((a) => (
              <details key={a.id}>
                <summary>
                  {a.id} · {plain(a.status)}
                </summary>
                <p>{a.input.explanation}</p>
                {[
                  ...a.input.suggested_checks,
                  ...a.input.missing_information,
                  ...a.input.evidence_requirements,
                  ...a.input.engineering_risks,
                ].map((note, i) => (
                  <p key={i}>{note}</p>
                ))}
              </details>
            ))}
          <h3>Engineer comments and decisions</h3>
          {w.reviews
            .filter((r) => r.input.requirement_ids.includes(requirement.id))
            .map((r) => (
              <p key={r.id}>
                {r.id} · {r.input.action} · {r.input.rationale} · risk:{' '}
                {r.input.known_risk || 'Not recorded'} · correction:{' '}
                {r.input.corrective_action || 'Not recorded'} · {plain(r.actor)}
              </p>
            ))}
        </Panel>
      )}
      <Panel
        title="Manual evidence records"
        description="Metadata-only external records need separate review and an affected verification run."
      >
        {!w.evidence.length && <p>No manual evidence recorded.</p>}
        {w.evidence.map((e) => (
          <article className="research-card" key={e.id}>
            <h3>
              {e.id} · {e.input.description}
            </h3>
            <p>
              {plain(e.review_status)} · {plain(e.input.method)} · {plain(e.input.scope)} ·{' '}
              {plain(e.attachment_status)}
            </p>
            <p>
              {parameterText(e.input.value)} {e.input.unit} · {e.input.report_reference} ·{' '}
              {e.input.subject_baseline}
            </p>
            <Button disabled={!editable} onClick={() => setForm({ kind: 'evidence', record: e })}>
              Edit evidence
            </Button>
            <Button
              disabled={!editable}
              onClick={() => {
                setReview({ id: e.id, requirement_id: e.input.requirement_ids[0], evidence: true });
                setRationale('');
              }}
            >
              Review evidence
            </Button>
            {evidenceViewer([e.evidence.id])}
          </article>
        ))}
      </Panel>
      <Panel title="Engineering issues">
        {!w.issues.length && (
          <p>No current run issues. This does not imply verification has run.</p>
        )}
        {w.issues.map((i) => (
          <article className="research-card" key={i.id}>
            <StatusBadge status={i.severity} />
            <strong>
              {i.requirement_id} · {plain(i.issue_type)}
            </strong>
            <p>{i.description}</p>
            <p>
              Related selections:{' '}
              {(i.related_selection_ids ?? [])
                .map((id) => {
                  const selection = w.selections.find((s) => s.id === id);
                  return `${id} · ${w.components.find((p) => p.id === selection?.input.component_id)?.manufacturer_part_number ?? 'Component identity unavailable'}`;
                })
                .join(', ') || 'See requirement mappings'}
            </p>
            <p>
              {plain(i.status)} · {plain(i.origin)} · {i.id}
            </p>
            <p>
              Next action: inspect the linked check, resolve failed constraints or supply missing
              evidence, then reverify.
            </p>
            {evidenceViewer(i.evidence_ids)}
          </article>
        ))}
      </Panel>
      <Panel
        title="Run and baseline history"
        actions={
          <Button
            disabled={session.busy}
            onClick={() =>
              void session.run(async () => {
                setAudit(await verificationApi.history(projectId));
              })
            }
          >
            Load audit history
          </Button>
        }
      >
        {w.runs.map((r) => (
          <p key={r.id}>
            <Button
              onClick={() => {
                setBaselineVersion(null);
                setPreviousRun(r.id);
              }}
            >
              {r.id} · {plain(r.status)}
            </Button>{' '}
            · {when(r.started_at)} · engine {r.engine_version} · {r.error_summary}
          </p>
        ))}
        {w.baselines.map((b) => (
          <p key={b.version}>
            <Button
              onClick={() => {
                setPreviousRun('');
                setBaselineVersion(b.version);
              }}
            >
              {b.id}@{b.version} · {plain(b.approval_status)}
            </Button>{' '}
            · {b.run_id} · {plain(b.actor)} · {b.rationale}
          </p>
        ))}
        {audit.map((a) => (
          <p key={a.id}>
            {a.id} · {a.entity_id} · {a.action} · {plain(a.actor)} · {a.rationale} ·{' '}
            {when(a.created_at)}
          </p>
        ))}
      </Panel>
      <DetailPanel
        error={session.error}
        open={!!form}
        onOpenChange={(open) => {
          if (!open) setForm(null);
        }}
        title={`Review ${form?.kind ?? 'verification input'}`}
        description="Changes are audited and invalidate prior verification results."
      >
        {form && (
          <VerificationForm
            key={`${form.kind}:${form.record?.id ?? requirementId}`}
            form={form}
            w={w}
            requirementId={requirementId}
            busy={!editable}
            save={async (path, input, revision) => {
              const ok = await mutation(path, input, revision);
              if (ok) setForm(null);
              return ok;
            }}
          />
        )}
      </DetailPanel>
      <DetailPanel
        error={session.error}
        modal
        open={!!review}
        onOpenChange={(open) => {
          if (!open) setReview(null);
        }}
        title={review?.evidence ? 'Review manual evidence' : 'Engineering review'}
        description="Human review does not change computed outcomes."
      >
        <form
          className="form-grid"
          onSubmit={(e) => {
            e.preventDefault();
            if (!review) return;
            void (async () => {
              const record = w.evidence.find((e) => e.id === review.id);
              const ok =
                review.evidence && record
                  ? await session.run(() =>
                      verificationApi.mutate(projectId, `evidence/${record.id}/review`, {
                        expected_fingerprint: w.fingerprint,
                        expected_revision: record.revision,
                        status: evidenceReviewStatus,
                        rationale,
                        actor,
                      }),
                    )
                  : await mutation('review', {
                      verification_id: review.id,
                      issue_id: null,
                      requirement_ids: [review.requirement_id],
                      action,
                      rationale,
                      known_risk: risk || null,
                      corrective_action: corrective || null,
                    });
              if (ok) setReview(null);
            })();
          }}
        >
          {review?.evidence && (
            <label>
              Evidence review status
              <select
                value={evidenceReviewStatus}
                onChange={(e) => setEvidenceReviewStatus(e.target.value)}
              >
                {['REVIEWED', 'REJECTED', 'NEEDS_REVERIFICATION', 'PENDING_REVIEW'].map(
                  (status) => (
                    <option value={status} key={status}>
                      {plain(status)}
                    </option>
                  ),
                )}
              </select>
            </label>
          )}
          {!review?.evidence && (
            <label>
              Review action
              <select value={action} onChange={(e) => setAction(e.target.value)}>
                {[
                  'REVIEWED',
                  'COMMENT',
                  'REQUEST_REVERIFICATION',
                  'ACKNOWLEDGE_WARNING',
                  'ACCEPT_RISK',
                  'EXCEPTION',
                  'UNDER_REVIEW',
                ].map((v) => (
                  <option value={v} key={v}>
                    {plain(v)}
                  </option>
                ))}
              </select>
            </label>
          )}
          <label>
            Review rationale
            <textarea
              required
              minLength={5}
              value={rationale}
              onChange={(e) => setRationale(e.target.value)}
            />
          </label>
          {!review?.evidence && ['ACCEPT_RISK', 'EXCEPTION'].includes(action) && (
            <>
              <label>
                Known risk
                <textarea required value={risk} onChange={(e) => setRisk(e.target.value)} />
              </label>
              <label>
                Corrective action
                <textarea
                  required
                  value={corrective}
                  onChange={(e) => setCorrective(e.target.value)}
                />
              </label>
            </>
          )}
          <Button type="submit" disabled={!editable}>
            Record review
          </Button>
        </form>
      </DetailPanel>
      <DetailPanel
        error={session.error}
        modal
        open={approving}
        onOpenChange={setApproving}
        title="Approve verification report"
        description="Every result needs current human review. Each unresolved result needs an explicit exception with risk and corrective action."
      >
        <p>
          Run {latest?.id}. PASS {c.pass}; FAIL {c.fail}; WARNING {c.warning}; NOT VERIFIED{' '}
          {c.not_verified}. Critical / high issues:{' '}
          {w.issues.filter((i) => ['CRITICAL', 'HIGH'].includes(i.severity)).length}.
        </p>
        {w.reviews
          .filter((r) => r.input.action === 'EXCEPTION')
          .map((r) => (
            <p key={r.id}>
              {r.input.verification_id} · {r.input.known_risk} · {r.input.corrective_action}
            </p>
          ))}
        <form
          className="form-grid"
          onSubmit={(e) => {
            e.preventDefault();
            void (async () => {
              const ok = await session.run(() =>
                verificationApi.mutate(projectId, 'approve', {
                  run_id: latest?.id,
                  expected_fingerprint: w.fingerprint,
                  expected_review_stamp: w.review_stamp,
                  actor,
                  rationale,
                  acknowledged: ack,
                }),
              );
              if (ok) setApproving(false);
            })();
          }}
        >
          <label>
            Approval rationale
            <textarea required value={rationale} onChange={(e) => setRationale(e.target.value)} />
          </label>
          <label>
            <input
              type="checkbox"
              required
              checked={ack}
              onChange={(e) => setAck(e.target.checked)}
            />
            I reviewed the outcomes and exceptions. Approval does not mean every requirement passed.
          </label>
          <Button type="submit" disabled={!editable || !ack}>
            Approve verification report
          </Button>
        </form>
      </DetailPanel>
      <DetailPanel
        error={session.error}
        open={!!archived || !!frozen}
        onOpenChange={(open) => {
          if (!open) {
            setPreviousRun('');
            setBaselineVersion(null);
          }
        }}
        title={
          frozen
            ? `${frozen.id}@${frozen.version} · ${frozen.approval_status}`
            : `Historical run ${archived?.id}`
        }
        description="Read-only frozen results. Historical outcomes do not establish current verification."
      >
        {(frozen?.run ?? archived)?.results.map((r) => (
          <section key={r.id}>
            <h3>{r.requirement_id}</h3>
            {inspectResult(r, true)}
          </section>
        ))}
        {(frozen?.run ?? archived)?.calculations.map((x) => (
          <details key={x.id}>
            <summary>
              {x.id} · {x.formula}
            </summary>
            <pre>{JSON.stringify(x, null, 2)}</pre>
          </details>
        ))}
      </DetailPanel>
    </>
  );
}
