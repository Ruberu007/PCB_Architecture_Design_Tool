import { StepHint } from '../engineering/StepHint';
import { completenessHint } from '../../progress/step-hints';
import { useEngineerName } from '../../hooks/useEngineerName';
import { plain, readable, when } from '../../utils/format';
import { useState } from 'react';
import { Link } from 'react-router-dom';
import { completenessApi } from '../../api/completeness';
import { useCompletenessWorkspace } from '../../hooks/useCompletenessWorkspace';
import { Metric, Panel } from '../common/Panel';
import { StatusBadge } from '../common/StatusBadge';
import { DependencyForm } from './DependencyForm';
const words = readable;
const split = (x: string) =>
  x
    .split('\n')
    .map((x) => x.trim())
    .filter(Boolean);
export function CompletenessWorkbench({ projectId }: { projectId: string }) {
  const h = useCompletenessWorkspace(projectId),
    w = h.data;
  const [actor, setActor] = useEngineerName(),
    [selected, setSelected] = useState(''),
    [view, setView] = useState('Findings');
  const [filters, setFilters] = useState<Record<string, string>>({}),
    [rationale, setRationale] = useState(''),
    [risk, setRisk] = useState(''),
    [correction, setCorrection] = useState('');
  const [action, setAction] = useState('ADD_ENGINEERING_EVIDENCE'),
    [proposed, setProposed] = useState(''),
    [checks, setChecks] = useState(''),
    [options, setOptions] = useState(''),
    [ack, setAck] = useState(false),
    [showDependency, setShowDependency] = useState(false);
  if (!w)
    return (
      <Panel title="Hardware Completeness">
        {h.error ? <p role="alert">{h.error}</p> : <p>Loading hardware completeness…</p>}
        <button onClick={h.refresh}>Retry</button>
      </Panel>
    );
  const mutate = (path: string, input: unknown) =>
    h.run(() =>
      completenessApi.mutate(projectId, path, {
        input,
        actor,
        expected_fingerprint: w.fingerprint,
        expected_review_stamp: w.review_stamp,
      }),
    );
  const finding = w.findings.find((f) => f.id === selected) || w.findings[0],
    latest = w.runs.at(-1),
    m = w.metrics;
  const disabled = h.busy || !actor.trim() || !w.prerequisite_met;
  const part = (ids: string[]) =>
    ids
      .map((id) => {
        const s = w.selections.find((s) => s.id === id);
        const c = w.components.find((c) => c.id === s?.input.component_id);
        return `${id}${c ? ` · ${c.manufacturer} ${c.manufacturer_part_number}` : ''}`;
      })
      .join(', ') || 'Not confirmed';
  const evidence = (ids: string[]) => (
    <>
      {ids.length === 0 ? (
        <p>No supporting evidence linked.</p>
      ) : (
        ids.map((id) => {
          const e = w.evidence.find((e) => e.id === id);
          const s = w.sources.find((s) => s.id === e?.source_id);
          return (
            <div className="engineering-note" key={id}>
              <strong>
                {id} · {plain(e?.review_status || 'Frozen reference')}
              </strong>
              <p>{e?.evidence_text || 'Inspect the frozen run input for archived evidence.'}</p>
              {e && (
                <p>
                  Locator: {JSON.stringify(e.locator)} · Source hash: {e.source_hash}
                </p>
              )}
              {s && (
                <p>
                  <a href={s.url} target="_blank" rel="noreferrer">
                    {s.title}
                  </a>{' '}
                  · revision {s.document_revision || 'unspecified'} · {plain(s.status)}
                </p>
              )}
            </div>
          );
        })
      )}
    </>
  );
  return (
    <div className="verification-workbench">
      <StepHint path="/verification?view=completeness">{completenessHint(w)}</StepHint>
      <Panel
        title="Hardware Completeness"
        description="Architecture assessment using available evidence. Approval records review of the assessment; it does not establish production readiness."
      >
        <label>
          Engineer name
          <input value={actor} onChange={(e) => setActor(e.target.value)} maxLength={120} />
        </label>
        <div className="toolbar">
          <button
            disabled={h.busy || !w.prerequisite_met}
            onClick={() =>
              void h.run(() =>
                completenessApi.mutate(projectId, 'analyze', {
                  expected_fingerprint: w.fingerprint,
                  affected_only: false,
                }),
              )
            }
          >
            Run Analysis
          </button>
          <button
            disabled={h.busy || !w.prerequisite_met}
            onClick={() =>
              void h.run(() =>
                completenessApi.mutate(projectId, 'analyze', {
                  expected_fingerprint: w.fingerprint,
                  affected_only: true,
                }),
              )
            }
          >
            Re-run Affected Analysis
          </button>
          <button onClick={() => setView('Findings')}>Review Findings</button>
          <button
            disabled={h.busy || !w.prerequisite_met}
            onClick={() => void h.run(() => completenessApi.mutate(projectId, 'analyze-ai'))}
          >
            AI Investigation
          </button>
          <button onClick={h.refresh} disabled={h.busy}>
            Refresh
          </button>
        </div>
        {!w.prerequisite_met && <p className="engineering-note">{w.prerequisite_message}</p>}
        {h.error && <p role="alert">{h.error}</p>}
        <StatusBadge status={m.status} />
        <p>
          Latest analysis:{' '}
          {latest ? `${latest.id} · ${latest.status} · ${when(latest.completed_at)}` : 'Not run'}
        </p>
        <div className="metrics-grid">
          {(
            [
              ['Required Functions', m.required_functions],
              ['Implemented', m.implemented],
              ['Partially Implemented', m.partially_implemented],
              ['Missing', m.missing],
              [
                'Unallocated Required Blocks',
                w.functions.filter(
                  (f) =>
                    f.origin === 'M5_APPROVED_BLOCK' &&
                    f.obligation_type !== 'OPTIONAL' &&
                    f.applicability !== 'NOT_APPLICABLE' &&
                    f.selection_ids.length === 0,
                ).length,
              ],
              ['Not Verified', m.not_verified],
              ['Confirmed Missing Findings', m.confirmed_missing],
              ['Likely Missing Findings', m.likely_missing],
              ['Unverified Dependencies', m.unverified_dependencies],
              ['Open Critical Findings', m.open_critical],
              ['Resolved Findings', m.resolved],
            ] as const
          ).map(([label, value]) => (
            <Metric key={label} label={label} value={latest ? value : '—'} />
          ))}
        </div>
        <p className="engineering-note">
          Unallocated required blocks are gaps in the recorded implementation. Confirm integrated,
          external or non-component implementation before making a missing-hardware determination. A
          zero missing count does not establish hardware completeness.
        </p>
        <p>
          Functional coverage: {m.functional_coverage_percent?.toFixed(1) ?? '—'}% · Dependency
          review coverage: {m.dependency_review_percent?.toFixed(1) ?? '—'}% · Finding resolution
          rate: {m.resolution_rate_percent?.toFixed(1) ?? '—'}%
        </p>
      </Panel>
      <div className="toolbar" aria-label="Completeness views">
        {[
          'Findings',
          'Function Coverage',
          'Dependencies',
          'Power',
          'Interfaces',
          'RF',
          'Manufacturer Evidence',
          'Verification Gaps',
          'History',
          'Approval',
        ].map((v) => (
          <button key={v} aria-pressed={view === v} onClick={() => setView(v)}>
            {v}
          </button>
        ))}
      </div>
      {['Findings', 'Verification Gaps'].includes(view) && (
        <Panel
          title={
            view === 'Findings' ? 'Missing Hardware Findings' : 'Verification-driven Investigations'
          }
        >
          <div className="toolbar">
            {[
              'category',
              'severity',
              'determination',
              'origin',
              'review_status',
              'resolution_status',
            ].map((key) => (
              <label key={key}>
                {words(key)}
                <select
                  aria-label={`Filter ${words(key)}`}
                  value={filters[key] || ''}
                  onChange={(e) => setFilters({ ...filters, [key]: e.target.value })}
                >
                  <option value="">All</option>
                  {[...new Set(w.findings.map((f) => f[key as keyof typeof f] as string))].map(
                    (v) => (
                      <option value={v} key={v}>
                        {plain(v)}
                      </option>
                    ),
                  )}
                </select>
              </label>
            ))}
          </div>
          <div className="table-scroll">
            <table>
              <thead>
                <tr>
                  {[
                    'Finding',
                    'Category',
                    'Description',
                    'Component',
                    'Severity',
                    'Determination',
                    'Evidence',
                    'Review',
                    'Resolution',
                  ].map((t) => (
                    <th key={t}>{t}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {w.findings
                  .filter(
                    (f) =>
                      (view !== 'Verification Gaps' || f.origin === 'VERIFICATION_DERIVED') &&
                      Object.entries(filters).every(([k, v]) => !v || f[k as keyof typeof f] === v),
                  )
                  .map((f) => (
                    <tr key={f.id}>
                      <td>
                        <button
                          onClick={() => {
                            setSelected(f.id);
                            setRationale('');
                          }}
                        >
                          {f.id}
                        </button>
                      </td>
                      <td>{plain(f.category)}</td>
                      <td>
                        {f.title}
                        <small>{plain(f.state)}</small>
                      </td>
                      <td>{part(f.selection_ids)}</td>
                      <td>{plain(f.severity)}</td>
                      <td>{words(f.determination)}</td>
                      <td>{f.evidence_ids.join(', ') || 'None'}</td>
                      <td>{words(f.review_status)}</td>
                      <td>{words(f.resolution_status)}</td>
                    </tr>
                  ))}
              </tbody>
            </table>
          </div>
          {!w.findings.length && (
            <p>
              {latest
                ? 'No findings in this run. Inspect function coverage and scope.'
                : 'Run analysis to generate findings.'}
            </p>
          )}
        </Panel>
      )}
      {finding && ['Findings', 'Verification Gaps'].includes(view) && (
        <Panel title={`Selected Finding: ${finding.id}`}>
          <h3>{finding.title}</h3>
          <p>{finding.description}</p>
          <p>
            Rule: {finding.rule_id} · Applicability: {plain(finding.applicability)} · Origin:{' '}
            {plain(finding.origin)} · Confidence: {finding.confidence}
          </p>
          <p>
            Requirements: {finding.requirement_ids.join(', ') || '—'} · Blocks:{' '}
            {finding.block_ids.join(', ') || '—'}
          </p>
          <p>Selected components: {part(finding.selection_ids)}</p>
          <p>
            Interfaces: {finding.interface_ids.join(', ') || '—'} · Power rails:{' '}
            {finding.power_rail_ids.join(', ') || '—'}
          </p>
          <p>Verification references: {finding.verification_ids.join(', ') || '—'}</p>
          <p>
            Existing implementation:{' '}
            {plain(
              w.functions.find((f) => f.id === finding.function_id)?.implementation_status ||
                'See the verification result',
            )}
          </p>
          <h3>Recommended investigation</h3>
          <p>{finding.investigation}</p>
          {evidence(finding.evidence_ids)}
          <label>
            Review rationale
            <textarea
              value={rationale}
              onChange={(e) => setRationale(e.target.value)}
              maxLength={4000}
            />
          </label>
          <label>
            Known unresolved risk
            <textarea value={risk} onChange={(e) => setRisk(e.target.value)} maxLength={4000} />
          </label>
          <label>
            Corrective action
            <textarea
              value={correction}
              onChange={(e) => setCorrection(e.target.value)}
              maxLength={4000}
            />
          </label>
          <div className="toolbar">
            {[
              ['Confirm Finding', 'CONFIRMED_BY_ENGINEER'],
              ['Reject Finding', 'REJECTED_BY_ENGINEER'],
              ['Request More Evidence', 'NEEDS_MORE_EVIDENCE'],
              ['Defer Finding', 'DEFERRED'],
              ['Under Review', 'UNDER_REVIEW'],
            ].map(([label, decision]) => (
              <button
                key={decision}
                disabled={disabled || !rationale.trim() || latest?.status !== 'COMPLETED'}
                onClick={() =>
                  void mutate(`findings/${finding.id}/review`, {
                    decision,
                    rationale,
                    evidence_ids: [],
                    accept_risk: false,
                    known_risk: null,
                    corrective_action: null,
                  })
                }
              >
                {label}
              </button>
            ))}
            <button
              disabled={
                disabled ||
                !rationale.trim() ||
                !risk.trim() ||
                !correction.trim() ||
                latest?.status !== 'COMPLETED'
              }
              onClick={() =>
                void mutate(`findings/${finding.id}/review`, {
                  decision: 'CONFIRMED_BY_ENGINEER',
                  rationale,
                  evidence_ids: [],
                  accept_risk: true,
                  known_risk: risk,
                  corrective_action: correction,
                })
              }
            >
              Accept Unresolved Risk
            </button>
          </div>
          <button
            disabled={disabled || !rationale.trim() || latest?.status !== 'COMPLETED'}
            onClick={() =>
              void mutate(`findings/${finding.id}/review`, {
                decision: 'UNDER_REVIEW',
                rationale,
                evidence_ids: [],
                accept_risk: false,
                comment_only: true,
                known_risk: null,
                corrective_action: null,
              })
            }
          >
            Add Engineering Comment
          </button>
          <h3>Create Resolution Plan</h3>
          <label>
            Action
            <select value={action} onChange={(e) => setAction(e.target.value)}>
              {[
                'ADD_COMPONENT',
                'USE_INTEGRATED_FUNCTION',
                'MODIFY_EXISTING_ALLOCATION',
                'UPDATE_POWER_ARCHITECTURE',
                'UPDATE_INTERFACE_ARCHITECTURE',
                'ADD_ENGINEERING_EVIDENCE',
                'PERFORM_PHYSICAL_TEST',
                'REVIEW_REQUIREMENT',
                'ACCEPT_RISK',
                'NO_ACTION_REQUIRED',
              ].map((a) => (
                <option value={a} key={a}>
                  {plain(a)}
                </option>
              ))}
            </select>
          </label>
          <label>
            Proposed action
            <textarea value={proposed} onChange={(e) => setProposed(e.target.value)} />
          </label>
          <label>
            Implementation options (one per line)
            <textarea value={options} onChange={(e) => setOptions(e.target.value)} />
          </label>
          <label>
            Required verification (one per line)
            <textarea value={checks} onChange={(e) => setChecks(e.target.value)} />
          </label>
          <button
            disabled={
              disabled || !proposed.trim() || !checks.trim() || latest?.status !== 'COMPLETED'
            }
            onClick={() =>
              void mutate(`findings/${finding.id}/resolution`, {
                action,
                required_function: finding.title,
                proposed_action: proposed,
                implementation_options: split(options),
                verification_requirements: split(checks),
              })
            }
          >
            Create Resolution Plan
          </button>
          <p>
            <Link to="/component-selection">Open Component Selection</Link> ·{' '}
            <Link to="/power-architecture">Open Power Architecture</Link> ·{' '}
            <Link to="/verification">Requirement Verification</Link>
          </p>
          {w.resolutions
            .filter((r) => r.finding_id === finding.id)
            .map((r) => (
              <div className="engineering-note" key={r.id}>
                <strong>
                  {r.id} · {plain(r.status)}
                </strong>
                <p>
                  {r.input.required_function}: {r.input.proposed_action}
                </p>
                <p>Options: {r.input.implementation_options.join('; ')}</p>
                <p>Verification: {r.input.verification_requirements.join('; ')}</p>
                <p>
                  Affected interfaces: {finding.interface_ids.join(', ')} · Rails:{' '}
                  {finding.power_rail_ids.join(', ')}
                </p>
              </div>
            ))}
          <h3>Review history</h3>
          {w.reviews
            .filter((r) => r.finding_id === finding.id)
            .map((r) => (
              <p key={r.id}>
                {r.id} · {plain(r.input.decision)} · {r.input.rationale} · {plain(r.actor)} ·{' '}
                {when(r.created_at)} · {r.run_id}
                {r.input.accept_risk &&
                  ` · Accepted risk: ${r.input.known_risk}; corrective action: ${r.input.corrective_action}`}
              </p>
            ))}
        </Panel>
      )}
      {[
        'Function Coverage',
        'Dependencies',
        'Power',
        'Interfaces',
        'RF',
        'Manufacturer Evidence',
      ].includes(view) && (
        <Panel title={view}>
          {view === 'Power' && (
            <>
              <h3>Approved power records</h3>
              {w.power_records.map((r) => (
                <p key={r.id}>
                  {r.id} · {plain(r.entity.kind)} · {r.entity.input.name} · {plain(r.status)}
                </p>
              ))}
              <Link to="/power-architecture">Inspect power budget and source paths</Link>
            </>
          )}
          <button onClick={() => setShowDependency(!showDependency)} disabled={!w.prerequisite_met}>
            Classify Manufacturer Dependency
          </button>
          {showDependency && (
            <DependencyForm
              workspace={w}
              disabled={disabled}
              save={(input, id, revision) =>
                h.run(() =>
                  completenessApi.mutate(
                    projectId,
                    id ? `dependencies/${id}` : 'dependencies',
                    {
                      input,
                      actor,
                      expected_fingerprint: w.fingerprint,
                      expected_revision: revision ?? null,
                    },
                    id ? 'PATCH' : 'POST',
                  ),
                )
              }
            />
          )}
          <div className="table-scroll">
            <table>
              <thead>
                <tr>
                  <th>Function / Origin</th>
                  <th>Required by</th>
                  <th>Component / Implementation</th>
                  <th>Applicability / Status</th>
                  <th>Reason / Evidence</th>
                </tr>
              </thead>
              <tbody>
                {w.functions
                  .filter(
                    (f) =>
                      view === 'Function Coverage' ||
                      (view === 'Dependencies' && f.dependency_ids.length > 0) ||
                      (view === 'Power' && /POWER|BATTERY|CHARG|SUPPLY/.test(f.category)) ||
                      (view === 'Interfaces' && f.interface_ids.length > 0) ||
                      (view === 'RF' && /RF|ANTENNA|GNSS|CELLULAR|BLE|WIFI/.test(f.category)) ||
                      (view === 'Manufacturer Evidence' && f.origin === 'MANUFACTURER_EVIDENCE'),
                  )
                  .map((f) => (
                    <tr key={f.id}>
                      <td>
                        {f.name}
                        <p>
                          {f.id} · {plain(f.origin)}
                        </p>
                      </td>
                      <td>
                        {plain(f.obligation_type)}
                        <p>
                          {f.requirement_ids.join(', ')} {f.block_ids.join(', ')}
                        </p>
                      </td>
                      <td>
                        {part(f.selection_ids)}
                        <p>{words(f.implementation_type)}</p>
                      </td>
                      <td>
                        {plain(f.applicability)}
                        <p>{words(f.implementation_status)}</p>
                      </td>
                      <td>
                        {f.reason}
                        {evidence(f.evidence_ids)}
                      </td>
                    </tr>
                  ))}
              </tbody>
            </table>
          </div>
          {view === 'Manufacturer Evidence' &&
            w.dependencies.map((d) => (
              <p key={d.id}>
                {d.id} · {d.input.name} · {d.input.classification} ·{' '}
                {d.evidence_valid ? 'Current evidence' : 'Evidence or assessment stale; reclassify'}{' '}
                · Condition: {d.input.condition}
              </p>
            ))}
        </Panel>
      )}
      {w.ai_suggestions.length > 0 && (
        <Panel title="AI advisory investigations">
          {w.ai_suggestions.map((a) => (
            <div key={a.id}>
              <strong>
                {a.id} · {plain(a.status)} · {a.input.suggested_function}
              </strong>
              <p>{a.input.rationale}</p>
              <p>{a.input.recommended_investigation}</p>
              {evidence(a.input.evidence_ids)}
            </div>
          ))}
        </Panel>
      )}
      {view === 'History' && (
        <Panel title="Analysis and baseline history">
          <details>
            <summary>Deterministic rule catalog</summary>
            {w.rules?.map((r) => (
              <p key={r.id}>
                {r.id} · {r.description} · {plain(r.applicability)} ·{' '}
                {r.evidence_requirements.join('; ')}
              </p>
            ))}
          </details>
          <details>
            <summary>Root cause groups ({w.groups.length})</summary>
            <pre>{JSON.stringify(w.groups, null, 2)}</pre>
          </details>
          {w.runs.map((r) => (
            <details key={r.id}>
              <summary>
                {r.id} · {plain(r.status)} · {when(r.completed_at)} · {r.rule_set_version}
              </summary>
              <p>
                Verification: {r.verification_baseline_id}@{r.verification_baseline_version}
              </p>
              <p>Unchanged function inputs: {r.reused_function_ids.join(', ') || 'None'}</p>
              <pre>{JSON.stringify(r.baseline_refs, null, 2)}</pre>
              <details>
                <summary>Frozen engineering inputs</summary>
                <pre>{JSON.stringify(r.input_snapshot, null, 2)}</pre>
              </details>
            </details>
          ))}
          {w.baselines.map((b) => (
            <p key={b.version}>
              {b.id}@{b.version} · {plain(b.approval_status)} · {plain(b.actor)} · {b.rationale}
            </p>
          ))}
        </Panel>
      )}
      {view === 'Approval' && (
        <Panel title="Approve Completeness Assessment">
          <p>
            Status: {plain(m.status)} · Confirmed missing: {m.confirmed_missing} · Likely missing:{' '}
            {m.likely_missing} · Unverified: {m.unverified_dependencies} · Critical open:{' '}
            {m.open_critical}
          </p>
          <p>
            Accepted risks:{' '}
            {w.findings.filter((f) => f.resolution_status === 'ACCEPTED_RISK').length} · Resolution
            plans: {w.resolutions.length}
          </p>
          <p>
            Every unresolved finding requires an explicit accepted risk with corrective action. A
            resolution proposal does not establish implementation or verification.
          </p>
          <label>
            Approval rationale
            <textarea value={rationale} onChange={(e) => setRationale(e.target.value)} />
          </label>
          <label>
            <input type="checkbox" checked={ack} onChange={(e) => setAck(e.target.checked)} />I
            reviewed this assessment and its exceptions. Approval does not establish a
            production-ready PCB.
          </label>
          <button
            disabled={disabled || !ack || !rationale.trim() || latest?.status !== 'COMPLETED'}
            onClick={() =>
              void mutate('approve', { run_id: latest?.id, rationale, acknowledged: ack })
            }
          >
            Approve Completeness Assessment
          </button>
          {w.baselines.map((b) => (
            <p key={b.version}>
              {b.id}@{b.version} · {plain(b.approval_status)}
            </p>
          ))}
        </Panel>
      )}
    </div>
  );
}
