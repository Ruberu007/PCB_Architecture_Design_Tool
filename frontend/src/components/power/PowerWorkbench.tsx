import { approveEach } from '../../utils/requirement-review';
import { StepHint } from '../engineering/StepHint';
import { powerHint } from '../../progress/step-hints';
import { plain, readable, when, soften } from '../../utils/format';
import { useState } from 'react';
import { Link } from 'react-router-dom';
import { usePowerWorkspace } from '../../hooks/usePowerWorkspace';
import { powerApi } from '../../api/power';
import { Panel, Metric } from '../common/Panel';
import { DetailPanel } from '../common/DetailPanel';
import { Button } from '../common/Button';
import { PowerTree } from './PowerTree';
import { PowerEditor } from './PowerEditor';
import {
  display,
  type Json,
  type PowerRecord,
  type PowerWorkspace,
  type NodeBudget,
} from '../../types/power';
const labels: Record<string, string> = {
  SOURCE: 'Power sources',
  RAIL: 'Voltage rails',
  STAGE: 'Conversion stages',
  LOAD: 'Functional loads',
  MODE: 'Operating modes',
  PROFILE: 'Load current profiles',
  SCENARIO: 'Operating scenarios',
  PATH: 'Source selection',
  SEQUENCE: 'Power sequencing',
  BATTERY: 'Battery parameters',
  CHARGING: 'Charging requirements',
};
const q = (v: Json | undefined): string => {
  if (v === null || v === undefined) return 'Unknown';
  if (Array.isArray(v)) return v.length ? v.map(q).join('; ') : 'None declared';
  if (typeof v === 'object') {
    if ('value' in v) return display(v.value as number | null, String(v.unit));
    return Object.entries(v)
      .map(([k, x]) => `${readable(k)}: ${q(x)}`)
      .join(' · ');
  }
  return String(v);
};
/** The known values of one input, for a quick check before approval. */
const inputSummary = (record: PowerRecord) =>
  Object.entries(record.entity.input)
    .filter(([key]) => !['name', 'assumptions', 'evidence_ids'].includes(key))
    .map(([key, value]) => [key, q(value)])
    .filter(([, text]) => text && text !== 'Unknown' && text !== 'None declared')
    .map(([key, text]) => `${readable(key)}: ${text}`)
    .join(' · ') || 'No values entered';
function BudgetTable({ nodes }: { nodes: NodeBudget[] }) {
  return (
    <div className="table-scroll">
      <table>
        <caption>Scenario budget · declared inputs, SI units</caption>
        <thead>
          <tr>
            {[
              'Node',
              'Typical W',
              'Maximum W',
              'Peak W',
              'Typical A',
              'Maximum A',
              'Peak A',
              'Loss W',
              'Power margin W',
              'Power margin %',
              'Power status',
              'Margin A',
              'Margin %',
              'Status',
            ].map((x) => (
              <th key={x}>{x}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {nodes.map((n) => (
            <tr key={n.id}>
              <td>{n.id}</td>
              <td>{display(n.power.typical)}</td>
              <td>{display(n.power.maximum)}</td>
              <td>{display(n.power.peak)}</td>
              <td>{display(n.current.typical)}</td>
              <td>{display(n.current.maximum)}</td>
              <td>{display(n.current.peak)}</td>
              <td>{display(n.loss.typical)}</td>
              <td>{display(n.margin_w)}</td>
              <td>{display(n.power_margin_percent)}</td>
              <td>{plain(n.power_margin_status)}</td>
              <td>{display(n.margin_a)}</td>
              <td>{display(n.margin_percent)}</td>
              <td>{plain(n.margin_status)}</td>
            </tr>
          ))}
        </tbody>
      </table>
    </div>
  );
}
export function PowerWorkbench({ projectId }: { projectId: string }) {
  const session = usePowerWorkspace(projectId);
  const w = session.data;
  const a = w.architecture;
  const calc = w.calculations[0];
  const [tab, setTab] = useState('SOURCE');
  const [editing, setEditing] = useState<{
    kind: string;
    input: Record<string, Json>;
    record?: PowerRecord;
  } | null>(null);
  const [rationale, setRationale] = useState('');
  const [confirmation, setConfirmation] = useState(false);
  const [ack, setAck] = useState(false);
  const [scenario, setScenario] = useState('');
  const [selected, setSelected] = useState<string | null>(null);
  const [history, setHistory] = useState<{ id: string; rows: unknown[] } | null>(null);
  const mutate = (path: string, body?: unknown, method = 'POST') =>
    session.run(() => powerApi.mutate(projectId, path, body, method));
  const canEdit = w.prerequisite_met && a?.status !== 'STALE' && !session.busy;
  const open = (kind: string, record?: PowerRecord) => {
    setRationale('');
    setEditing({ kind, input: structuredClone(record?.entity.input || w.templates[kind]), record });
  };
  const waiting = w.records.filter((r) => ['DRAFT', 'PENDING_REVIEW'].includes(r.status));
  const [group, setGroup] = useState(false);
  const [outcome, setOutcome] = useState('');
  const approveWaiting = () =>
    session.run(async () => {
      const result = await approveEach(waiting, (r) =>
        powerApi.mutate(projectId, `power-records/${r.id}/review`, {
          status: 'APPROVED',
          expected_revision: r.revision,
          rationale,
        }),
      );
      setOutcome(
        `${result.approved} of ${waiting.length} inputs approved.${result.problem ? ` ${result.problem}` : ''}`,
      );
      setGroup(false);
    });
  const record = w.records.find((r) => r.id === selected);
  const budget = calc?.scenarios.find((s) => s.id === scenario) || calc?.scenarios[0];
  if (session.loading) return <p role="status">Loading power architecture…</p>;
  return (
    <>
      <StepHint path="/power-architecture">{powerHint(w)}</StepHint>
      {session.error && (
        <div role="alert" className="engineering-note">
          {session.error}
          <Button onClick={session.refresh}>Retry</Button>
        </div>
      )}
      {!w.prerequisite_met && (
        <div className="engineering-note">
          A current selected architecture and approved functional baseline are required.{' '}
          <Link to="/architecture-comparison">Architecture Comparison</Link> ·{' '}
          <Link to="/functional-blocks">Functional Blocks</Link>. Historical power records remain
          inspectable.
        </div>
      )}
      <div className="metrics-row">
        <Metric
          label="Power architecture"
          value={a?.id || 'Not started'}
          detail={a?.status || 'No power baseline'}
        />
        <Metric
          label="Average source power"
          value={display(calc?.average_power_w, 'W')}
          detail={calc?.status || 'Not calculated'}
        />
        <Metric
          label="Peak source power"
          value={display(calc?.peak_power_w, 'W')}
          detail="Scenario concurrency governs peaks"
        />
        <Metric
          label="Power warnings"
          value={String(calc?.issues.length ?? 0)}
          detail={calc?.feasibility || 'Not evaluated'}
        />
      </div>
      <div className="engineering-note">
        AI suggestions are not verified electrical values. Calculated estimates are not
        measurements. Average current is not peak current. An approved plan is not verified
        hardware.
      </div>
      <Panel
        title="Power architecture overview"
        description={
          a
            ? `${a.name} · Selected ${a.selected_architecture_id} · Functional baseline ${a.functional_baseline_id} · Warning margin ${a.warning_margin_percent}%`
            : 'Create a power architecture from the approved functional baseline.'
        }
      >
        {!a || a.status === 'STALE' ? (
          <form
            className="comparison-form"
            onSubmit={(e) => {
              e.preventDefault();
              const f = new FormData(e.currentTarget);
              void mutate('power-architecture', {
                name: f.get('name'),
                description: f.get('description'),
                warning_margin_percent: Number(f.get('margin')),
              });
            }}
          >
            <label>
              Name
              <input name="name" required maxLength={160} />
            </label>
            <label>
              Description
              <input name="description" maxLength={8000} />
            </label>
            <label>
              Warning margin %
              <input name="margin" type="number" min="0" max="100" defaultValue="20" required />
            </label>
            <Button type="submit" disabled={!w.prerequisite_met || session.busy}>
              Create power architecture
            </Button>
          </form>
        ) : (
          <div className="graph-toolbar">
            <Button disabled={!canEdit} onClick={() => void mutate('power-architecture/suggest')}>
              Suggest power architecture
            </Button>
            <Button disabled={!canEdit} onClick={() => void mutate('power-architecture/calculate')}>
              Calculate power budget
            </Button>
            <Button disabled={!canEdit} onClick={() => void mutate('power-architecture/validate')}>
              Validate power architecture
            </Button>
          </div>
        )}
      </Panel>
      {a && a.status !== 'STALE' && (
        <Panel
          title="Power architecture settings"
          description="Changing the configured warning margin invalidates prior calculations and approval."
        >
          <form
            key={a.revision}
            className="comparison-form"
            onSubmit={(e) => {
              e.preventDefault();
              const f = new FormData(e.currentTarget);
              void mutate(
                'power-architecture',
                {
                  name: f.get('name'),
                  description: f.get('description'),
                  warning_margin_percent: Number(f.get('margin')),
                  expected_revision: a.revision,
                },
                'PATCH',
              );
            }}
          >
            <label>
              Architecture name
              <input name="name" defaultValue={a.name} required maxLength={160} />
            </label>
            <label>
              Architecture description
              <input name="description" defaultValue={a.description} maxLength={8000} />
            </label>
            <label>
              Warning margin %
              <input
                name="margin"
                type="number"
                min="0"
                max="100"
                step="any"
                defaultValue={a.warning_margin_percent}
                required
              />
            </label>
            <Button type="submit" disabled={!canEdit}>
              Update power settings
            </Button>
          </form>
        </Panel>
      )}
      <Panel
        title="Power distribution tree"
        description="Backend graph · select a node or edge to inspect and edit. Layout is presentation only."
      >
        <PowerTree key={w.fingerprint} records={w.records} onSelect={setSelected} />
      </Panel>
      <Panel
        title="Engineering inputs"
        description="Every numeric input preserves unit, origin, evidence and rationale. Empty values mean “unknown”."
      >
        <label className="power-input-select">
          Input category
          <select value={tab} onChange={(e) => setTab(e.target.value)}>
            {Object.entries(labels).map(([key, label]) => (
              <option key={key} value={key}>
                {plain(label)}
              </option>
            ))}
          </select>
        </label>
        <div className="power-input-navigation" role="group" aria-label="Power input categories">
          {Object.entries(labels).map(([k, l]) => (
            <Button key={k} onClick={() => setTab(k)} aria-pressed={tab === k}>
              {l}
            </Button>
          ))}
        </div>
        {waiting.length > 0 && (
          <div className="toolbar">
            <Button
              disabled={!canEdit}
              onClick={() => {
                setRationale('');
                setOutcome('');
                setGroup(true);
              }}
            >
              Approve waiting inputs ({waiting.length})
            </Button>
            <small>The calculation uses only approved inputs.</small>
          </div>
        )}
        {outcome && <p role="status">{outcome}</p>}
        <h3>{labels[tab]}</h3>
        <Button disabled={!canEdit} onClick={() => open(tab)}>
          Add {tab.toLowerCase()}
        </Button>
        <div className="table-scroll">
          <table>
            <caption>{labels[tab]} register</caption>
            <thead>
              <tr>
                {[
                  'ID / name',
                  'Electrical inputs / relationships',
                  'Provenance',
                  'Review',
                  'Actions',
                ].map((x) => (
                  <th key={x}>{x}</th>
                ))}
              </tr>
            </thead>
            <tbody>
              {w.records
                .filter((r) => r.entity.kind === tab)
                .map((r) => (
                  <tr key={r.id}>
                    <td>
                      <button onClick={() => setSelected(r.id)}>
                        {r.id} · {String(r.entity.input.name)}
                      </button>
                    </td>
                    <td>
                      {Object.entries(r.entity.input)
                        .filter(([k]) => k !== 'name')
                        .map(([k, v]) => (
                          <div key={k}>
                            <strong>{readable(k)}: </strong>
                            {q(v)}
                          </div>
                        ))}
                    </td>
                    <td>
                      {plain(r.origin)} · revision {r.revision}
                    </td>
                    <td>{plain(r.status)}</td>
                    <td>
                      <Button disabled={!canEdit} onClick={() => open(tab, r)}>
                        Edit
                      </Button>
                      <Button
                        disabled={!canEdit}
                        onClick={() => {
                          setSelected(r.id);
                          setRationale('');
                        }}
                      >
                        Review
                      </Button>
                      {r.status === 'DRAFT' && r.revision === 1 && (
                        <Button
                          disabled={!canEdit}
                          onClick={() => void mutate(`power-records/${r.id}`, undefined, 'DELETE')}
                        >
                          Delete draft
                        </Button>
                      )}
                    </td>
                  </tr>
                ))}
            </tbody>
          </table>
        </div>
      </Panel>
      <Panel
        title="Power budget"
        description="Typical, maximum and peak estimates are separate. Stale calculations retain their original frozen inputs."
      >
        <p>
          {calc?.id || 'No calculation'} · {plain(calc?.status || 'NOT_VERIFIED')} ·{' '}
          {plain(calc?.feasibility || 'Insufficient data')}
        </p>
        {calc && (
          <>
            <label>
              Scenario
              <select value={budget?.id || ''} onChange={(e) => setScenario(e.target.value)}>
                {calc.scenarios.map((s) => (
                  <option key={s.id} value={s.id}>
                    {s.name} · {s.duty_percent}%
                  </option>
                ))}
              </select>
            </label>
            {budget && (
              <>
                <p>
                  Completeness {display(budget.completeness_percent, '%')} · Source{' '}
                  {display(budget.total_source_power.typical, 'W')} · Conversion losses{' '}
                  {display(budget.total_conversion_loss.typical, 'W')}
                </p>
                <BudgetTable nodes={[...budget.sources, ...budget.rails, ...budget.stages]} />
              </>
            )}
          </>
        )}
      </Panel>
      <Panel
        title="Battery analysis"
        description="Nominal energy and usable fraction are approximations; capacity does not guarantee runtime."
      >
        {!calc?.runtimes.length ? (
          <p>No battery runtime calculation. Add battery parameters and calculate.</p>
        ) : (
          calc.runtimes.map((r) => (
            <article className="research-card" key={r.battery_id}>
              <h3>
                {r.battery_id} · {plain(r.status)}
              </h3>
              <dl>
                {Object.entries(r)
                  .filter(([k]) => !['assumptions', 'battery_id'].includes(k))
                  .map(([k, v]) => (
                    <div key={k}>
                      <dt>{readable(k)}</dt>
                      <dd>{typeof v === 'number' || v === null ? display(v) : String(v)}</dd>
                    </div>
                  ))}
              </dl>
              <p>{r.assumptions.join(' ')}</p>
            </article>
          ))
        )}
      </Panel>
      <Panel
        title="Calculation details"
        description="Formula inputs and outputs use SI units. Original quantities and evidence remain in the frozen input records."
      >
        {calc?.traces.map((t) => (
          <details key={t.id}>
            <summary>
              {t.id} · {t.entity_id} · {plain(t.calculation_type)} · {display(t.result, t.unit)} ·{' '}
              {plain(t.status)}
            </summary>
            <p>{t.formula}</p>
            <dl>
              {Object.entries(t.inputs).map(([k, v]) => (
                <div key={k}>
                  <dt>{k}</dt>
                  <dd>{display(v)}</dd>
                </div>
              ))}
            </dl>
            <p>{t.assumptions.join(' ')}</p>
            <p>{soften(t.warnings.join(' '))}</p>
            <details>
              <summary>Frozen input provenance</summary>
              <pre>
                {JSON.stringify(
                  calc.inputs.filter(
                    (r) =>
                      r.id === t.entity_id ||
                      ['SOURCE', 'RAIL', 'STAGE', 'SCENARIO', 'PROFILE'].includes(r.entity.kind),
                  ),
                  null,
                  2,
                )}
              </pre>
            </details>
          </details>
        ))}
      </Panel>
      <Panel
        title="Engineering issues"
        description="Risk acceptance records a human decision and never changes an electrical calculation."
      >
        {calc?.issues.map((i) => (
          <article className="research-card" key={i.id}>
            <strong>
              {plain(i.severity)} · {plain(i.category)} · {plain(i.status)}
            </strong>
            <p>{soften(i.description)}</p>
            <p>
              {i.related_ids.join(', ')} · {i.rationale}
            </p>
            <form
              onSubmit={(e) => {
                e.preventDefault();
                const f = new FormData(e.currentTarget);
                void mutate(`power-architecture/issues/${encodeURIComponent(i.id)}/review`, {
                  status: f.get('status'),
                  rationale: f.get('rationale'),
                });
              }}
            >
              <label>
                Issue decision
                <select name="status">
                  <option value="UNDER_REVIEW">Under review</option>
                  <option value="ACCEPTED_RISK">Accepted risk</option>
                  <option value="NOT_APPLICABLE">Not applicable</option>
                </select>
              </label>
              <label>
                Issue rationale
                <input name="rationale" required maxLength={2000} />
              </label>
              <Button type="submit" disabled={!canEdit}>
                Save issue review
              </Button>
            </form>
          </article>
        ))}
      </Panel>
      <Panel
        title="Human power architecture review"
        description="Validate current inputs before approving. Approval preserves a planning baseline and acknowledged exceptions."
      >
        <p>
          {w.records.filter((r) => r.status === 'APPROVED').length} approved records ·{' '}
          {w.records.filter((r) => r.status !== 'APPROVED').length} unapproved ·{' '}
          {calc?.issues.filter((i) => i.severity === 'CRITICAL').length ?? 0} critical issues
        </p>
        <Button
          disabled={!canEdit || calc?.status !== 'CURRENT'}
          onClick={() => {
            setRationale('');
            setAck(false);
            setConfirmation(true);
          }}
        >
          Approve power architecture
        </Button>
        {w.baselines.map((b) => (
          <details key={b.id}>
            <summary>
              {b.id} · {plain(b.status)} · {when(b.approved_at)}
            </summary>
            <p>{b.rationale}</p>
            <p>
              {b.records.length} frozen records · Calculation {b.calculation.id} ·{' '}
              {plain(b.calculation.feasibility)}
            </p>
          </details>
        ))}
      </Panel>
      <DetailPanel
        error={session.error}
        open={!!editing}
        onOpenChange={(v) => {
          if (!v) setEditing(null);
        }}
        title={
          editing
            ? `${editing.record ? 'Edit' : 'Add'} ${editing.kind.toLowerCase()}`
            : 'Power input'
        }
        description="Known values require explicit provenance and rationale. Editing resets review and invalidates calculations."
      >
        {editing && (
          <form
            className="comparison-form power-form"
            onSubmit={(e) => {
              e.preventDefault();
              void mutate(
                editing.record ? `power-records/${editing.record.id}` : 'power-records',
                {
                  entity: { kind: editing.kind, input: editing.input },
                  expected_revision: editing.record?.revision ?? null,
                  rationale,
                },
                editing.record ? 'PATCH' : 'POST',
              ).then((ok) => {
                if (ok) setEditing(null);
              });
            }}
          >
            <PowerEditor
              schema={
                w.schema.anyOf?.find((s) => s.properties?.kind.enum?.[0] === editing.kind)
                  ?.properties?.input || {}
              }
              value={editing.input}
              onChange={(v) => setEditing({ ...editing, input: v as Record<string, Json> })}
              workspace={w}
            />
            <label>
              Reason for this entry or change
              <input
                aria-label="Edit rationale"
                required
                value={rationale}
                maxLength={2000}
                onChange={(e) => setRationale(e.target.value)}
              />
            </label>
            <Button type="submit" disabled={!canEdit}>
              Save power input
            </Button>
          </form>
        )}
      </DetailPanel>
      <DetailPanel
        error={session.error}
        open={!!record}
        onOpenChange={(v) => {
          if (!v) setSelected(null);
        }}
        title={record ? `${record.id} · ${record.entity.input.name}` : 'Power details'}
        description="Inspect declared inputs, connectivity, evidence and review history."
      >
        {record && (
          <>
            <p>
              {plain(record.entity.kind)} · {plain(record.status)} · {plain(record.origin)} ·
              revision {record.revision}
            </p>
            <InputDetails record={record} workspace={w} />
            <details>
              <summary>Original input</summary>
              <pre>{JSON.stringify(record.original, null, 2)}</pre>
            </details>
            <Button
              disabled={session.busy}
              onClick={() =>
                void session.run(async () => {
                  const rows = await powerApi.history(projectId, record.id);
                  setHistory({ id: record.id, rows });
                })
              }
            >
              Load revision history
            </Button>
            {history?.id === record.id && <pre>{JSON.stringify(history.rows, null, 2)}</pre>}
            <Button
              disabled={!canEdit}
              onClick={() => {
                open(record.entity.kind, record);
                setSelected(null);
              }}
            >
              Edit selected node
            </Button>
            <label>
              Review rationale
              <input
                required
                value={rationale}
                maxLength={2000}
                onChange={(e) => setRationale(e.target.value)}
              />
            </label>
            {['APPROVED', 'REJECTED', 'PENDING_REVIEW'].map((status) => (
              <Button
                key={status}
                disabled={!canEdit || !rationale.trim()}
                onClick={() =>
                  void mutate(`power-records/${record.id}/review`, {
                    status,
                    expected_revision: record.revision,
                    rationale,
                  }).then((ok) => {
                    if (ok) setSelected(null);
                  })
                }
              >
                {readable(status)}
              </Button>
            ))}
          </>
        )}
      </DetailPanel>
      <DetailPanel
        modal
        error={session.error}
        open={group}
        onOpenChange={(open) => {
          if (!open && !session.busy) setGroup(false);
        }}
        title={`Approve ${waiting.length} power inputs?`}
        description="Check every value. Approving means you accept these inputs for planning. It does not verify them."
        footer={
          <>
            <Button disabled={session.busy} onClick={() => setGroup(false)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              disabled={!canEdit || !rationale.trim() || !waiting.length}
              onClick={() => void approveWaiting()}
            >
              Approve {waiting.length}
            </Button>
          </>
        }
      >
        <ul className="approve-list">
          {waiting.map((r) => (
            <li key={r.id}>
              <strong>
                {r.id} · {String(r.entity.input.name)}
              </strong>
              <small>{inputSummary(r)}</small>
            </li>
          ))}
        </ul>
        <label className="form-field">
          Reason
          <input
            value={rationale}
            maxLength={2000}
            onChange={(e) => setRationale(e.target.value)}
          />
        </label>
      </DetailPanel>
      <DetailPanel
        error={session.error}
        open={confirmation}
        onOpenChange={setConfirmation}
        title="Approve power architecture baseline"
        description="Human planning approval does not verify hardware. Frozen inputs, calculations and unresolved issues will be preserved."
        modal
      >
        <form
          className="comparison-form"
          onSubmit={(e) => {
            e.preventDefault();
            void mutate('power-architecture/approve', {
              expected_fingerprint: w.fingerprint,
              rationale,
              acknowledged: ack,
            }).then((ok) => {
              if (ok) setConfirmation(false);
            });
          }}
        >
          <label>
            Approval rationale
            <textarea
              required
              value={rationale}
              maxLength={4000}
              onChange={(e) => setRationale(e.target.value)}
            />
          </label>
          <label>
            <input type="checkbox" checked={ack} onChange={(e) => setAck(e.target.checked)} />I
            acknowledge unknown inputs, unreviewed records, unresolved engineering issues and
            estimate assumptions.
          </label>
          <Button type="submit" disabled={!canEdit || !ack}>
            Confirm power baseline approval
          </Button>
        </form>
      </DetailPanel>
    </>
  );
}
function InputDetails({
  record,
  workspace: w,
}: {
  record: PowerRecord;
  workspace: PowerWorkspace;
}) {
  const calc = w.calculations[0];
  return (
    <>
      <dl>
        {Object.entries(record.entity.input).map(([k, v]) => (
          <div key={k}>
            <dt>{readable(k)}</dt>
            <dd>{q(v)}</dd>
          </div>
        ))}
      </dl>
      <pre>{JSON.stringify(record.entity.input, null, 2)}</pre>
      <h3>Connected records</h3>
      {w.records
        .filter((r) => JSON.stringify(r.entity).includes(record.id))
        .map((r) => (
          <p key={r.id}>
            {r.id} · {String(r.entity.input.name)}
          </p>
        ))}
      <h3>Scenario estimates</h3>
      {calc?.scenarios.map((s) => {
        const n = [...s.sources, ...s.rails, ...s.stages].find((n) => n.id === record.id);
        return n ? (
          <p key={s.id}>
            {s.name}: {display(n.power.typical, 'W')} · peak {display(n.current.peak, 'A')} · loss{' '}
            {display(n.loss.typical, 'W')}
          </p>
        ) : null;
      })}
      <h3>Evidence sources</h3>
      {w.functional.sources.map((s) => (
        <p key={s.id}>
          <a href={s.url} target="_blank" rel="noreferrer">
            {s.id} · {s.title}
          </a>
        </p>
      ))}
    </>
  );
}
