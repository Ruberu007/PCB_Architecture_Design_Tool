import { plain, readable, when } from '../../utils/format';
import { useEffect, useState } from 'react';
import { useComparisonWorkspace } from '../../hooks/useComparisonWorkspace';
import { useRequirementWorkspace } from '../../hooks/useRequirementWorkspace';
import { researchApi } from '../../api/research';
import { comparisonApi } from '../../api/comparison';
import {
  emptyResearch,
  locatorLabel,
  sourceHref,
  type ResearchWorkspace,
} from '../../types/research';
import {
  architectureInput,
  type SystemArchitecture,
  type CoverageCell,
  type ArchitectureRisk,
  type ComparisonSession,
  type RatingInput,
} from '../../types/comparison';
import { Panel } from '../common/Panel';
import { Button } from '../common/Button';
import { DetailPanel } from '../common/DetailPanel';
import { ArchitectureEditor } from './ArchitectureEditor';
import { CriteriaEditor } from './CriteriaEditor';
import { RiskEditor } from './RiskEditor';
const label = readable;
function Badge({ value }: { value: string }) {
  return (
    <span
      className={`research-label ${value === 'SELECTED_BY_ENGINEER' ? 'human-selection' : value === 'AI_PROPOSED' ? 'ai-recommendation' : ''}`}
    >
      {label(value)}
    </span>
  );
}
function RatingEditor({
  cmp,
  architectureId,
  busy,
  onSave,
}: {
  cmp: ComparisonSession;
  architectureId: string;
  busy: boolean;
  onSave: (input: RatingInput) => void;
}) {
  const [criterion, setCriterion] = useState('');
  const [value, setValue] = useState('');
  const [rationale, setRationale] = useState('');
  const [evidence, setEvidence] = useState('');
  const selected = cmp.criteria.find((c) => c.id === criterion);
  return (
    <form
      className="comparison-form"
      onSubmit={(e) => {
        e.preventDefault();
        onSave({
          architecture_id: architectureId,
          criterion_id: criterion,
          value: value === '' ? null : Number(value),
          rationale,
          evidence_ids: evidence
            .split(',')
            .map((v) => v.trim())
            .filter(Boolean),
        });
      }}
    >
      <h3>Independent engineer rating or measurement</h3>
      <label>
        Criterion
        <select required value={criterion} onChange={(e) => setCriterion(e.target.value)}>
          <option value="">Select criterion</option>
          {cmp.criteria
            .filter(
              (c) =>
                c.evaluation_method === 'ENGINEER_RATED' ||
                c.evaluation_method === 'EVIDENCE_BASED',
            )
            .map((c) => (
              <option key={c.id} value={c.id}>
                {c.name} ·{' '}
                {c.normalization === 'ENGINEER_RATED'
                  ? '0–5 preference rating'
                  : c.unit || 'raw units'}
              </option>
            ))}
        </select>
      </label>
      <label>
        Value (leave empty if unknown)
        <input
          type="number"
          step="any"
          min={selected?.normalization === 'ENGINEER_RATED' ? 0 : undefined}
          max={selected?.normalization === 'ENGINEER_RATED' ? 5 : undefined}
          value={value}
          onChange={(e) => setValue(e.target.value)}
        />
      </label>
      <label>
        Rating rationale
        <textarea required value={rationale} onChange={(e) => setRationale(e.target.value)} />
      </label>
      <label>
        Rating evidence IDs
        <input value={evidence} onChange={(e) => setEvidence(e.target.value)} />
      </label>
      <p>
        Measurements require exact stored evidence values and units. Preference ratings are LOCAL
        ENGINEER judgments, separate from AI suggestions.
      </p>
      <Button type="submit" disabled={busy || !criterion}>
        Save engineer assessment
      </Button>
    </form>
  );
}
export function ComparisonWorkbench({ projectId }: { projectId: string }) {
  const session = useComparisonWorkspace(projectId);
  const baseline = useRequirementWorkspace();
  const [research, setResearch] = useState<ResearchWorkspace>(emptyResearch);
  const [researchError, setResearchError] = useState('');
  useEffect(() => {
    const c = new AbortController();
    let active = true;
    void researchApi
      .list(projectId, c.signal)
      .then((v) => {
        if (active) setResearch(v);
      })
      .catch(() => {
        if (active) setResearchError('Research context could not be loaded. Reload to retry.');
      });
    return () => {
      active = false;
      c.abort();
    };
  }, [projectId, session.data.workspace.fingerprint]);
  const { workspace: w, assessments } = session.data;
  const approved = baseline.data.requirements.filter((r) => r.review_status === 'APPROVED');
  const [chosen, setChosen] = useState<string[]>([]);
  const [comparisonId, setComparisonId] = useState('');
  const cmp = w.comparisons.find((c) => c.id === comparisonId) || w.comparisons.at(-1);
  const run = cmp?.evaluations.at(-1);
  const activeResults = run?.results || [];
  const [view, setView] = useState('Candidates');
  const [filter, setFilter] = useState('ALL');
  const [editor, setEditor] = useState<'new' | SystemArchitecture | null>(null);
  const [detail, setDetail] = useState<SystemArchitecture | null>(null);
  const [cell, setCell] = useState<CoverageCell | null>(null);
  const [riskTarget, setRiskTarget] = useState<{
    architecture: string;
    risk?: ArchitectureRisk;
  } | null>(null);
  const [selectTarget, setSelectTarget] = useState<SystemArchitecture | null>(null);
  const [rationale, setRationale] = useState('');
  const [ack, setAck] = useState(false);
  const [known, setKnown] = useState('');
  const [unverified, setUnverified] = useState('');
  const [references, setReferences] = useState<string[]>([]);
  const [refName, setRefName] = useState('Proposed reference-derived system');
  const [compareName, setCompareName] = useState('Architecture comparison');
  const [bandValues, setBandValues] = useState({ medium: 5, high: 10, critical: 17 });
  const busy = session.busy || session.loading;
  const error = session.error || researchError || baseline.error;
  const dialog = !!(editor || detail || cell || riskTarget || selectTarget);
  const currentSelection = w.selections.find((s) => s.status === 'CURRENT');
  const usable = w.architectures.filter((a) => a.status !== 'REJECTED').length;
  const hint = currentSelection
    ? ''
    : usable < 2
      ? `Step 1 of 4: create at least two candidates. You have ${usable}.`
      : !cmp
        ? 'Step 2 of 4: tick 2 to 4 candidates, then select “Create comparison session”.'
        : run?.status !== 'CURRENT'
          ? 'Step 3 of 4: open “Decision matrix”, then select “Evaluate comparison”.'
          : 'Step 4 of 4: in “Decision matrix”, select one architecture and write the reason.';
  const lookup = (id: string) => w.architectures.find((a) => a.id === id);
  const assess = (id: string) => assessments.find((a) => a.architecture_id === id);
  const mutate = async (fn: () => Promise<unknown>, close?: () => void) => {
    if (await session.run(fn)) close?.();
  };
  const evidenceDetails = (ids: string[]) => (
    <>
      {ids.map((id) => {
        const e = research.evidence.find((e) => e.id === id);
        const s = research.sources.find((s) => s.id === e?.source_id);
        return (
          <article key={id} className="research-card">
            <h3>
              {id} · {e?.claim || 'Evidence no longer available'}
            </h3>
            {e && (
              <>
                <Badge value={e.review_status} />
                <Badge value={e.support_level} />
                <blockquote>{e.evidence_text}</blockquote>
                <p>{locatorLabel(e.locator)}</p>
                {s && (
                  <a
                    href={sourceHref(s.canonical_url, e.locator)}
                    target="_blank"
                    rel="noopener noreferrer"
                  >
                    {s.id} · {s.title}
                  </a>
                )}
              </>
            )}
          </article>
        );
      })}
    </>
  );
  return (
    <div className="research-workspace">
      <div className="research-actions">
        <Button disabled={busy} onClick={session.refresh}>
          Refresh comparison
        </Button>
        <Button disabled={busy} onClick={() => setEditor('new')}>
          Create architecture manually
        </Button>
        <Button
          disabled={busy || !approved.length}
          onClick={() => void mutate(() => comparisonApi.generate(projectId))}
        >
          AI suggest candidate
        </Button>
      </div>
      <p className="engineering-note">
        An AI recommendation is not your selection. A reference architecture is not a complete
        system. “Unknown” does not mean “passed”. A high score never overrides a failed mandatory
        requirement. System integration is still not verified.
      </p>
      {hint && !session.loading && (
        <p className="step-hint" role="status">
          {hint}
        </p>
      )}
      {error && !dialog && (
        <div role="alert" className="research-error">
          {error}
          <Button onClick={session.refresh}>Retry</Button>
        </div>
      )}
      {session.loading && <p role="status">Loading system architectures…</p>}
      {busy && !session.loading && <p role="status">Saving or evaluating…</p>}
      {currentSelection && (
        <Panel title="SELECTED BY ENGINEER">
          <strong>
            {currentSelection.architecture_id} · {currentSelection.baseline.name}
          </strong>
          <p>{currentSelection.rationale}</p>
          <p>
            {plain(currentSelection.actor)} · {when(currentSelection.selected_at)} · version{' '}
            {currentSelection.architecture_revision} · UNVERIFIED
          </p>
        </Panel>
      )}
      {w.selections.some((s) => s.status === 'STALE_REVIEW_REQUIRED') && !currentSelection && (
        <p role="alert">
          The previous selected baseline is STALE / REVIEW REQUIRED. Reevaluate and explicitly
          select again.
        </p>
      )}
      <div className="research-tabs" role="tablist" aria-label="Architecture comparison views">
        {[
          'Candidates',
          'Coverage',
          'Decision matrix',
          'Criteria',
          'Risks',
          'AI recommendation',
          'Selection history',
        ].map((v) => (
          <button role="tab" aria-selected={view === v} key={v} onClick={() => setView(v)}>
            {v}
          </button>
        ))}
      </div>
      {view === 'Candidates' && (
        <>
          <Panel title="Derive from approved manufacturer references">
            <label className="research-field">
              Proposed system name
              <input value={refName} onChange={(e) => setRefName(e.target.value)} />
            </label>
            <div className="research-selection">
              {research.architectures
                .filter((a) => a.status === 'ENGINEER_APPROVED')
                .map((a) => (
                  <label key={a.id}>
                    <input
                      type="checkbox"
                      checked={references.includes(a.id)}
                      onChange={(e) =>
                        setReferences(
                          e.target.checked
                            ? [...references, a.id]
                            : references.filter((id) => id !== a.id),
                        )
                      }
                    />
                    {a.id} · {a.name}
                  </label>
                ))}
            </div>
            {!research.architectures.some((a) => a.status === 'ENGINEER_APPROVED') && (
              <p>
                No approved references available. Research sources and approve their evidence first,
                or create a conceptual candidate manually.
              </p>
            )}
            <Button
              disabled={busy || !references.length || !refName.trim()}
              onClick={() =>
                void mutate(() => comparisonApi.fromReferences(projectId, refName, references))
              }
            >
              {references.length > 1 ? 'Create composite architecture' : 'Create from reference'}
            </Button>
            <p>Combining references preserves patterns and adds an unverified integration risk.</p>
          </Panel>
          {!w.architectures.length && <p>No system architecture candidates yet.</p>}
          {w.architectures.map((a) => {
            const result = assess(a.id);
            return (
              <article key={a.id} className="research-card">
                <h3>
                  {a.id} · {a.name}
                </h3>
                <Badge value={a.origin} />
                <Badge value={a.status} />
                <p>{a.description}</p>
                <p>
                  Contributing references: {a.reference_ids.join(', ') || 'None · proposed concept'}
                </p>
                <p>
                  Coverage: {result?.coverage.filter((c) => c.status === 'SUPPORTED').length || 0}{' '}
                  supported / {approved.length} approved requirements · Evidence:{' '}
                  {new Set(a.capabilities.flatMap((c) => c.evidence_ids)).size}
                </p>
                <p>
                  Mandatory eligibility: {plain(result ? label(result.eligibility) : 'UNKNOWN')} ·
                  Preliminary feasibility: {plain(result ? label(result.feasibility) : 'UNKNOWN')}
                </p>
                <p>
                  {result?.risk_ids.length || 0} open risks · {result?.unresolved.length || 0}{' '}
                  unresolved issues · Missing capability mappings:{' '}
                  {result?.coverage
                    .filter((c) => c.missing_capability)
                    .map((c) => c.requirement_id)
                    .join(', ') || 'None'}
                </p>
                <div className="research-actions">
                  <label>
                    <input
                      type="checkbox"
                      checked={chosen.includes(a.id)}
                      disabled={
                        busy ||
                        a.status === 'REJECTED' ||
                        (!chosen.includes(a.id) && chosen.length >= 4)
                      }
                      onChange={(e) =>
                        setChosen(
                          e.target.checked ? [...chosen, a.id] : chosen.filter((id) => id !== a.id),
                        )
                      }
                    />
                    Add {a.id} to comparison
                  </label>
                  <Button onClick={() => setDetail(a)}>View details {a.id}</Button>
                  <Button disabled={busy} onClick={() => setEditor(a)}>
                    Edit {a.id}
                  </Button>
                  <Button
                    variant="danger"
                    disabled={busy || a.status === 'REJECTED'}
                    onClick={() =>
                      void mutate(() =>
                        comparisonApi.transition(projectId, a.id, a.revision, 'REJECTED'),
                      )
                    }
                  >
                    Reject {a.id}
                  </Button>
                  <Button disabled={busy} onClick={() => setRiskTarget({ architecture: a.id })}>
                    Add risk for {a.id}
                  </Button>
                </div>
              </article>
            );
          })}
          <Panel title="Create comparison">
            <label className="research-field">
              Comparison name
              <input value={compareName} onChange={(e) => setCompareName(e.target.value)} />
            </label>
            <p>Choose 2–4 candidates. Selected: {chosen.join(', ') || 'none'}</p>
            <Button
              disabled={busy || chosen.length < 2 || chosen.length > 4 || !compareName.trim()}
              onClick={() =>
                void mutate(async () => {
                  const c = await comparisonApi.compare(projectId, compareName, chosen);
                  setComparisonId(c.id);
                  setView('Decision matrix');
                })
              }
            >
              Create comparison session
            </Button>
          </Panel>
        </>
      )}
      {view !== 'Candidates' && view !== 'Selection history' && (
        <label className="research-field">
          Comparison session
          <select value={cmp?.id || ''} onChange={(e) => setComparisonId(e.target.value)}>
            <option value="">Select comparison</option>
            {w.comparisons.map((c) => (
              <option key={c.id} value={c.id}>
                {c.id} · {c.name} · {label(c.status)}
              </option>
            ))}
          </select>
        </label>
      )}
      {cmp && ['Coverage', 'Decision matrix', 'Criteria', 'AI recommendation'].includes(view) && (
        <div className="research-actions">
          <Button
            disabled={busy}
            onClick={() => void mutate(() => comparisonApi.evaluate(projectId, cmp.id))}
          >
            Evaluate comparison
          </Button>
          <Badge value={cmp.status} />
          {run && (
            <p>
              {run.id} · {when(run.evaluated_at)} · {label(run.status)}
            </p>
          )}
        </div>
      )}
      {view === 'Coverage' && (
        <>
          <h2>Requirement coverage matrix</h2>
          <label className="research-field">
            Coverage filter
            <select value={filter} onChange={(e) => setFilter(e.target.value)}>
              {['ALL', 'MANDATORY', 'NOT_SUPPORTED', 'UNKNOWN', 'CONFLICTING'].map((v) => (
                <option value={v} key={v}>
                  {plain(v)}
                </option>
              ))}
            </select>
          </label>
          {!run && <p>Evaluate a comparison to generate requirement coverage.</p>}
          <div className="table-scroll">
            <table>
              <thead>
                <tr>
                  <th>Approved requirement</th>
                  {activeResults.map((a) => (
                    <th key={a.architecture_id}>{a.architecture_id}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {approved
                  .filter(
                    (r) =>
                      filter === 'ALL' ||
                      (filter === 'MANDATORY'
                        ? r.content.priority === 'MANDATORY'
                        : activeResults.some((a) =>
                            a.coverage.some(
                              (c) => c.requirement_id === r.id && c.status === filter,
                            ),
                          )),
                  )
                  .map((r) => (
                    <tr key={r.id}>
                      <th>
                        {r.id} · {r.content.title}
                        <br />
                        {plain(r.content.priority)}
                      </th>
                      {activeResults.map((a) => {
                        const c = a.coverage.find((c) => c.requirement_id === r.id);
                        return (
                          <td key={a.architecture_id}>
                            {c ? (
                              <Button onClick={() => setCell(c)}>
                                {label(c.status)}
                                {c.missing_capability ? ' · Missing capability' : ''}
                              </Button>
                            ) : (
                              'UNKNOWN'
                            )}
                          </td>
                        );
                      })}
                    </tr>
                  ))}
              </tbody>
            </table>
          </div>
        </>
      )}
      {view === 'Decision matrix' && (
        <>
          <h2>Weighted decision matrix</h2>
          <p>
            Totals appear only when all enabled weights are assessed and there is no mandatory
            failure. Partial contributions are not comparable totals.
          </p>
          {!run && (
            <p>
              No persisted evaluation. Configure criteria and supply independent
              measurements/ratings before evaluating.
            </p>
          )}
          <div className="table-scroll">
            <table>
              <thead>
                <tr>
                  <th>Criterion</th>
                  <th>Weight</th>
                  {activeResults.map((a) => (
                    <th key={a.architecture_id}>
                      {a.architecture_id} · {lookup(a.architecture_id)?.name}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {cmp?.criteria
                  .filter((c) => c.enabled)
                  .map((c) => (
                    <tr key={c.id}>
                      <th>{c.name}</th>
                      <td>{c.weight}%</td>
                      {activeResults.map((a) => {
                        const score = a.scores.find((s) => s.criterion_id === c.id);
                        return (
                          <td key={a.architecture_id}>
                            {score?.normalized == null ? 'Unknown' : score.normalized.toFixed(2)}
                            <small>{plain(score?.method)}</small>
                            <small>{score?.rationale}</small>
                          </td>
                        );
                      })}
                    </tr>
                  ))}
                {[
                  'Completeness',
                  'Weighted total',
                  'Mandatory eligibility',
                  'Preliminary feasibility',
                  'Unresolved issues',
                ].map((key, i) => (
                  <tr key={key}>
                    <th colSpan={2}>{key}</th>
                    {activeResults.map((a) => (
                      <td key={a.architecture_id}>
                        {i === 0
                          ? `${a.score_completeness.toFixed(1)}%`
                          : i === 1
                            ? a.weighted_score == null
                              ? 'INCOMPLETE / NOT RANKABLE'
                              : `${a.weighted_score.toFixed(2)} / 100`
                            : i === 2
                              ? label(a.eligibility)
                              : i === 3
                                ? label(a.feasibility)
                                : a.unresolved.join('; ') || 'None recorded'}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
          {run && (
            <details>
              <summary>Frozen evaluation inputs and normalization parameters</summary>
              <pre className="comparison-audit">{JSON.stringify(run.inputs, null, 2)}</pre>
            </details>
          )}
          {cmp && cmp.evaluations.length > 1 && (
            <details>
              <summary>Evaluation history ({cmp.evaluations.length} runs)</summary>
              {cmp.evaluations.map((previous) => (
                <details key={previous.id}>
                  <summary>
                    {previous.id} · {when(previous.evaluated_at)} · {plain(previous.status)}
                  </summary>
                  <pre className="comparison-audit">{JSON.stringify(previous, null, 2)}</pre>
                </details>
              ))}
            </details>
          )}
          {run?.status !== 'CURRENT' && run && (
            <p role="alert">
              Historical results are STALE. Reevaluate before selection or recommendation.
            </p>
          )}
          {activeResults.map((a) => {
            const architecture = lookup(a.architecture_id);
            return (
              architecture && (
                <div className="research-card" key={a.architecture_id}>
                  <h3>{architecture.name}</h3>
                  <Badge value={a.eligibility} />
                  <p>{a.unresolved.join('; ')}</p>
                  <Button
                    disabled={busy || run?.status !== 'CURRENT'}
                    onClick={() => {
                      setSelectTarget(architecture);
                      setRationale('');
                      setAck(false);
                    }}
                  >
                    Select {a.architecture_id} manually
                  </Button>
                </div>
              )
            );
          })}
        </>
      )}
      {view === 'Criteria' && cmp && (
        <>
          <CriteriaEditor
            key={`${cmp.id}-${cmp.revision}`}
            comparison={cmp}
            busy={busy}
            onSave={(criteria) =>
              void mutate(() => comparisonApi.criteria(projectId, cmp.id, cmp.revision, criteria))
            }
          />
          {cmp.architecture_ids.map((id) => (
            <Panel key={`${cmp.id}-${id}`} title={`${id} · ${lookup(id)?.name}`}>
              <RatingEditor
                cmp={cmp}
                architectureId={id}
                busy={busy}
                onSave={(input) =>
                  void mutate(() => comparisonApi.rating(projectId, cmp.id, input))
                }
              />
              {cmp.ratings
                .filter((r) => r.architecture_id === id)
                .map((r) => (
                  <p key={r.criterion_id}>
                    {r.criterion_id}: {r.value ?? 'Unknown'} · {r.rationale} · {plain(r.actor)} ·{' '}
                    {when(r.timestamp)}
                  </p>
                ))}
            </Panel>
          ))}
        </>
      )}
      {view === 'Risks' && (
        <>
          <h2>Risk register</h2>
          <p>
            Likelihood × impact = 1–25 severity score. Unknown inputs stay unknown. AI estimates are
            not reviewed failures.
          </p>
          <div className="research-actions">
            {['CRITICAL', 'HIGH', 'MEDIUM', 'LOW', 'UNKNOWN'].map((severity) => (
              <span key={severity}>
                {severity}:{' '}
                {
                  w.risks.filter(
                    (r) =>
                      r.severity === severity && !['DISMISSED', 'MITIGATED'].includes(r.status),
                  ).length
                }{' '}
              </span>
            ))}
          </div>
          <form
            className="comparison-form"
            onSubmit={(e) => {
              e.preventDefault();
              void mutate(() => comparisonApi.bands(projectId, bandValues));
            }}
          >
            <h3>Risk severity thresholds</h3>
            <p>Saved thresholds: {JSON.stringify(w.severity_bands)}</p>
            {(['medium', 'high', 'critical'] as const).map((k) => (
              <label key={k}>
                {k}
                <input
                  type="number"
                  min={2}
                  max={25}
                  value={bandValues[k]}
                  onChange={(e) => setBandValues({ ...bandValues, [k]: Number(e.target.value) })}
                />
              </label>
            ))}
            <Button type="submit" disabled={busy}>
              Save severity bands
            </Button>
          </form>
          {!w.risks.length && (
            <p>No risks recorded. Absence of recorded risk is not evidence of safety.</p>
          )}
          {w.risks.map((r) => (
            <article key={r.id} className="research-card">
              <h3>
                {r.id} · {r.architecture_id} · {plain(r.category)}
              </h3>
              <p>{r.description}</p>
              <Badge value={r.severity} />
              <Badge value={r.status} />
              <Badge value={r.origin} />
              <p>
                Likelihood: {r.likelihood ?? 'Unknown'} · Impact: {r.impact ?? 'Unknown'} · Score:{' '}
                {r.score ?? 'Unknown'}{' '}
                {r.origin === 'AI_IDENTIFIED' && r.status !== 'APPROVED'
                  ? '· AI ESTIMATE / NOT REVIEWED'
                  : ''}
              </p>
              <p>Mitigation: {r.mitigation || 'Not assigned'}</p>
              {evidenceDetails(r.evidence_ids)}
              <div className="research-actions">
                <Button
                  disabled={busy}
                  onClick={() => setRiskTarget({ architecture: r.architecture_id, risk: r })}
                >
                  Edit risk {r.id}
                </Button>
                {['APPROVED', 'DISMISSED', 'MITIGATED'].map((status) => (
                  <Button
                    disabled={busy || r.status === status}
                    key={status}
                    onClick={() =>
                      void mutate(() =>
                        comparisonApi.riskReview(projectId, r.architecture_id, r, status),
                      )
                    }
                  >
                    {label(status)} {r.id}
                  </Button>
                ))}
              </div>
            </article>
          ))}
        </>
      )}
      {view === 'AI recommendation' && (
        <>
          <h2>AI RECOMMENDATION</h2>
          <p>
            Suggestions never alter weights, deterministic results, requirement approval, evidence
            review or final human selection.
          </p>
          <Button
            disabled={busy || !cmp || run?.status !== 'CURRENT'}
            onClick={() => cmp && void mutate(() => comparisonApi.analyze(projectId, cmp.id))}
          >
            Request AI recommendation
          </Button>
          {!cmp?.recommendations.length && (
            <p>No recommendation generated. “Insufficient evidence” is a valid result.</p>
          )}
          {cmp?.recommendations.map((r) => (
            <article key={r.id} className="research-card">
              <h3>
                {r.id} · AI RECOMMENDATION · {label(r.outcome)}
              </h3>
              <Badge value={r.review_status} />
              <p>
                Suggested alternatives:{' '}
                {r.recommended_architecture_ids.join(', ') || 'INSUFFICIENT EVIDENCE'}
              </p>
              <p>{r.rationale}</p>
              <p>
                {r.provider} / {r.model} · {r.confidence} reasoning confidence · evaluation{' '}
                {r.evaluation_id}
              </p>
              {r.evaluation_id !== run?.id || run.status !== 'CURRENT' ? (
                <p role="alert">Historical recommendation: inputs require review.</p>
              ) : null}
              {(['strengths', 'weaknesses', 'risks', 'unresolved_questions'] as const).map((k) => (
                <section key={k}>
                  <h3>{label(k)}</h3>
                  {r[k].map((v, i) => (
                    <p key={i}>{v}</p>
                  ))}
                </section>
              ))}
              <details>
                <summary>View supporting evidence</summary>
                {evidenceDetails(r.evidence_ids)}
              </details>
              <Button
                disabled={busy}
                onClick={() =>
                  void mutate(() =>
                    comparisonApi.reviewRecommendation(projectId, cmp.id, r.id, 'REVIEWED'),
                  )
                }
              >
                Review recommendation {r.id}
              </Button>
              <Button onClick={() => setView('Decision matrix')}>Compare alternatives</Button>
            </article>
          ))}
        </>
      )}
      {view === 'Selection history' && (
        <>
          <h2>Engineering selection baselines</h2>
          {!w.selections.length && <p>No human selection recorded.</p>}
          {[...w.selections].reverse().map((s) => (
            <article key={s.id} className="research-card">
              <h3>
                {s.id} · {s.architecture_id} · revision {s.architecture_revision}
              </h3>
              <Badge value={s.status === 'CURRENT' ? 'SELECTED_BY_ENGINEER' : s.status} />
              <p>{s.rationale}</p>
              <p>
                {plain(s.actor)} · {when(s.selected_at)} · {s.comparison_id} / {s.evaluation_id}
              </p>
              <p>Explicit acknowledgment: {s.acknowledged ? 'Yes' : 'Not required'}</p>
              <p>Known risks: {s.known_risks.join('; ') || 'None recorded'}</p>
              <p>Unverified requirements: {s.unverified_requirements.join('; ')}</p>
              <p>
                Requirement revisions:{' '}
                {s.requirement_revisions.map(([id, r]) => `${id} r${r}`).join(', ')}
              </p>
              <p>
                Evidence revisions:{' '}
                {s.evidence_revisions.map(([id, r]) => `${id} r${r}`).join(', ')}
              </p>
            </article>
          ))}
        </>
      )}
      <DetailPanel
        open={!!editor}
        onOpenChange={(v) => {
          if (!v) setEditor(null);
        }}
        title={editor === 'new' ? 'Create system architecture' : `Edit ${editor?.id || ''}`}
        description="Engineer-created system proposal. Manufacturer source designs remain unchanged."
      >
        {error && <p role="alert">{error}</p>}
        {editor && (
          <ArchitectureEditor
            key={editor === 'new' ? 'new' : `${editor.id}-${editor.revision}`}
            initial={editor === 'new' ? undefined : architectureInput(editor)}
            requirements={approved}
            evidence={research.evidence}
            references={research.architectures}
            busy={busy}
            onSave={(input) =>
              void mutate(
                () =>
                  editor === 'new'
                    ? comparisonApi.create(projectId, input)
                    : comparisonApi.edit(projectId, editor.id, input, editor.revision, 'DRAFT'),
                () => setEditor(null),
              )
            }
          />
        )}
      </DetailPanel>
      <DetailPanel
        open={!!detail}
        onOpenChange={(v) => {
          if (!v) setDetail(null);
        }}
        title={detail?.name || 'Architecture'}
        description="Capability mappings, provenance and unverified assumptions."
      >
        {error && <p role="alert">{error}</p>}
        {detail && (
          <>
            <p>
              {detail.id} · {plain(detail.origin)} · NOT VERIFIED
            </p>
            <p>{detail.description}</p>
            <p>References: {detail.reference_ids.join(', ')}</p>
            {detail.capabilities.map((c) => (
              <article key={c.id} className="research-card">
                <h3>
                  {c.id} · {plain(c.kind)} · {c.name}
                </h3>
                <p>{c.description}</p>
                <p>{c.requirement_ids.join(', ')}</p>
                {evidenceDetails(c.evidence_ids)}
              </article>
            ))}
            {detail.assumptions.map((s) => (
              <article key={s.id}>
                <p>
                  {s.id}: {s.text} · NOT VERIFIED · {plain(s.status)}
                </p>
                {['ACCEPTED_FOR_PLANNING', 'REJECTED', 'INVESTIGATE'].map((status) => (
                  <Button
                    key={status}
                    disabled={busy}
                    onClick={() =>
                      void mutate(
                        () => comparisonApi.assumption(projectId, detail.id, s.id, status),
                        () => setDetail(null),
                      )
                    }
                  >
                    {label(status)}
                  </Button>
                ))}
              </article>
            ))}
            {detail.limitations.map((s, i) => (
              <p key={i}>Limitation: {s}</p>
            ))}
            <Button
              disabled={busy}
              onClick={() =>
                void mutate(
                  () =>
                    comparisonApi.transition(projectId, detail.id, detail.revision, 'UNDER_REVIEW'),
                  () => setDetail(null),
                )
              }
            >
              Request revision / return to comparison
            </Button>
          </>
        )}
      </DetailPanel>
      <DetailPanel
        open={!!cell}
        onOpenChange={(v) => {
          if (!v) setCell(null);
        }}
        title={cell ? `${cell.requirement_id} × ${cell.architecture_id}` : 'Coverage'}
        description="Evidence support is not technical verification."
      >
        {cell && (
          <>
            <Badge value={cell.status} />
            <p>{approved.find((r) => r.id === cell.requirement_id)?.content.description}</p>
            <p>{cell.explanation}</p>
            <p>Missing capability: {cell.missing_capability ? 'Yes' : 'Mapped'}</p>
            {cell.missing_information.map((v, i) => (
              <p key={i}>{v}</p>
            ))}
            {evidenceDetails(cell.evidence_ids)}
          </>
        )}
      </DetailPanel>
      <DetailPanel
        open={!!riskTarget}
        onOpenChange={(v) => {
          if (!v) setRiskTarget(null);
        }}
        title={riskTarget?.risk ? `Edit ${riskTarget.risk.id}` : 'Add architecture risk'}
        description="Risk ratings are estimates. Review is separate from technical verification."
      >
        {error && <p role="alert">{error}</p>}
        {riskTarget && (
          <RiskEditor
            key={riskTarget.risk?.id || riskTarget.architecture}
            initial={
              riskTarget.risk
                ? {
                    category: riskTarget.risk.category,
                    description: riskTarget.risk.description,
                    likelihood: riskTarget.risk.likelihood,
                    impact: riskTarget.risk.impact,
                    mitigation: riskTarget.risk.mitigation,
                    evidence_ids: riskTarget.risk.evidence_ids,
                  }
                : undefined
            }
            busy={busy}
            onSave={(input) =>
              void mutate(
                () =>
                  comparisonApi.risk(projectId, riskTarget.architecture, input, riskTarget.risk),
                () => setRiskTarget(null),
              )
            }
          />
        )}
      </DetailPanel>
      <DetailPanel
        open={!!selectTarget}
        onOpenChange={(v) => {
          if (!v) setSelectTarget(null);
        }}
        title="Human architecture selection"
        description="This records an explicit local engineer decision, not AI approval or system verification."
      >
        {error && <p role="alert">{error}</p>}
        {selectTarget && cmp && run && (
          <form
            className="comparison-form"
            onSubmit={(e) => {
              e.preventDefault();
              void mutate(
                () =>
                  comparisonApi.select(projectId, selectTarget.id, {
                    comparison_id: cmp.id,
                    evaluation_id: run.id,
                    expected_fingerprint: w.fingerprint,
                    rationale,
                    acknowledged: ack,
                    known_risks: known.split('\n').filter(Boolean),
                    unverified_requirements: unverified.split('\n').filter(Boolean),
                  }),
                () => {
                  setSelectTarget(null);
                  setView('Selection history');
                },
              );
            }}
          >
            <h3>
              {selectTarget.id} · {selectTarget.name}
            </h3>
            <p role="alert">
              Mandatory failures, unresolved conflicts, unknowns and open risks remain applicable
              regardless of weighted score.
            </p>
            <p>
              {plain(activeResults.find((r) => r.architecture_id === selectTarget.id)?.eligibility)}
            </p>
            {activeResults
              .find((r) => r.architecture_id === selectTarget.id)
              ?.unresolved.map((v, i) => (
                <p key={i}>{v}</p>
              ))}
            {activeResults
              .find((r) => r.architecture_id === selectTarget.id)
              ?.coverage.filter((c) => c.mandatory && c.missing_capability)
              .map((c) => (
                <label key={c.requirement_id}>
                  <input
                    type="checkbox"
                    required
                    checked={unverified.split('\n').includes(c.requirement_id)}
                    onChange={(e) =>
                      setUnverified((value) =>
                        e.target.checked
                          ? [...value.split('\n').filter(Boolean), c.requirement_id].join('\n')
                          : value
                              .split('\n')
                              .filter((v) => v !== c.requirement_id)
                              .join('\n'),
                      )
                    }
                  />
                  I acknowledge the missing mandatory capability for {c.requirement_id};
                  investigation is required.
                </label>
              ))}
            <label>
              Selection rationale
              <textarea
                required
                maxLength={4000}
                value={rationale}
                onChange={(e) => setRationale(e.target.value)}
              />
            </label>
            <label>
              Known unresolved risks
              <textarea value={known} onChange={(e) => setKnown(e.target.value)} />
            </label>
            <label>
              Known unverified requirements
              <textarea value={unverified} onChange={(e) => setUnverified(e.target.value)} />
            </label>
            <label>
              <input type="checkbox" checked={ack} onChange={(e) => setAck(e.target.checked)} />I
              explicitly acknowledge mandatory failures, conflicts, unknowns, open risks and
              incomplete scoring. This is a planning decision, not technical verification.
            </label>
            <div className="research-actions">
              <Button type="submit" variant="primary" disabled={busy || !rationale.trim()}>
                Confirm selection
              </Button>
              <Button onClick={() => setSelectTarget(null)}>Cancel</Button>
            </div>
          </form>
        )}
      </DetailPanel>
    </div>
  );
}
