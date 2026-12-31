import { StepHint } from '../engineering/StepHint';
import { selectionHint } from '../../progress/step-hints';
import { plain, readable, when, soften } from '../../utils/format';
import { useState } from 'react';
import { Link } from 'react-router-dom';
import { useSelectionWorkspace } from '../../hooks/useSelectionWorkspace';
import { selectionApi } from '../../api/selection';
import { parameterText } from '../../types/components';
import type { Kind, SelectionEntity, Selection } from '../../types/selection';
import { Panel, Metric } from '../common/Panel';
import { Button } from '../common/Button';
import { DetailPanel } from '../common/DetailPanel';
import { SelectionForm } from './SelectionForm';
export function SelectionWorkbench({ projectId }: { projectId: string }) {
  const session = useSelectionWorkspace(projectId);
  const w = session.data;
  const [form, setForm] = useState<{
    kind: Kind | 'replacement';
    record?: SelectionEntity;
    remove?: boolean;
  } | null>(null);
  const [details, setDetails] = useState<string | null>(null);
  const [approving, setApproving] = useState(false);
  const [comparing, setComparing] = useState(false);
  const [compare, setCompare] = useState<string[]>([]);
  const [audit, setAudit] = useState<Awaited<ReturnType<typeof selectionApi.history>>>([]);
  if (session.loading) return <p role="status">Loading component selection…</p>;
  if (!w)
    return (
      <div role="alert">
        {session.error || 'Component selection is unavailable'}
        <Button onClick={session.refresh}>Retry</Button>
      </div>
    );
  const editable = w.prerequisite_met && !session.busy;
  const part = (id: string) => w.candidates.components.find((c) => c.id === id);
  const name = (s: Selection) =>
    part(s.input.component_id)?.manufacturer_part_number || s.input.component_id;
  const active = w.selections.filter(
    (s) => !s.deleted && s.input.status === 'SELECTED' && s.input.role !== 'ALTERNATIVE',
  );
  const summary = w.validation.summary;
  const currentValidation = w.saved_validations
    .filter((v) => v.status === 'CURRENT' && v.fingerprint === w.fingerprint)
    .at(-1);
  const recordList = (kind: Kind, records: SelectionEntity[], title: string) => (
    <Panel
      title={title}
      actions={
        <Button disabled={!editable} onClick={() => setForm({ kind })}>
          Add {title.toLowerCase()}
        </Button>
      }
    >
      {records.filter((r) => !r.deleted).length === 0 && <p>No {title.toLowerCase()} recorded.</p>}
      {records
        .filter((r) => !r.deleted)
        .map((r) => (
          <article className="research-card" key={r.id}>
            <strong>
              {r.id} · revision {r.revision}
            </strong>
            <p>
              {Object.entries(r.input)
                .filter(
                  ([k, v]) =>
                    typeof v === 'string' &&
                    !['rationale', 'description', 'technical_justification'].includes(k),
                )
                .map(([k, v]) => `${readable(k)}: ${plain(v)}`)
                .join(' · ')}
            </p>
            <p>
              {'rationale' in r.input
                ? r.input.rationale
                : 'technical_justification' in r.input
                  ? r.input.technical_justification
                  : ''}
            </p>
            {'evidence_ids' in r.input && (
              <p>Evidence: {r.input.evidence_ids.join(', ') || 'None — unresolved'}</p>
            )}
            <small>
              {plain(r.actor)} · {when(r.updated_at)} ·{' '}
              {r.upstream_stamp === w.upstream_stamp ||
              r.upstream_stamp === w.technical_stamp ||
              w.selections.some(
                (s) => r.upstream_stamp === `${w.upstream_stamp}:${s.id}:${s.revision}`,
              )
                ? 'Current input reference'
                : 'Review revision applicability'}
            </small>
            {!['decisions', 'exceptions', 'issue-reviews'].includes(kind) && (
              <div className="graph-toolbar">
                <Button disabled={!editable} onClick={() => setForm({ kind, record: r })}>
                  Review / edit {r.id}
                </Button>
                <Button
                  disabled={!editable}
                  onClick={() => setForm({ kind, record: r, remove: true })}
                >
                  Remove {r.id}
                </Button>
              </div>
            )}
          </article>
        ))}
    </Panel>
  );
  const selected = w.selections.find((s) => s.id === details);
  return (
    <>
      <StepHint path="/component-selection">{selectionHint(w)}</StepHint>
      {session.error && (
        <div role="alert" className="engineering-note">
          {session.error}
          <Button onClick={session.refresh}>Retry</Button>
        </div>
      )}
      {!w.prerequisite_met && (
        <p className="engineering-note">
          {w.prerequisite_message}. <Link to="/components">Review component candidates</Link> ·{' '}
          <Link to="/power-architecture">Power Architecture</Link> ·{' '}
          <Link to="/functional-blocks">Functional Blocks</Link>
        </p>
      )}
      <div className="engineering-note">
        An AI recommendation is not your selection. A selected part is not electrically verified
        yet. An approved selection is not a production-ready BOM.
      </div>
      <Panel
        title="Component selection"
        actions={
          <>
            <Button onClick={() => setComparing((v) => !v)}>Compare Candidates</Button>
            <Button
              disabled={!editable}
              onClick={() => void session.run(() => selectionApi.mutate(projectId, 'validate'))}
            >
              Validate Component Architecture
            </Button>
            <Button
              disabled={!editable || !currentValidation?.can_approve}
              onClick={() => setApproving(true)}
            >
              Approve Component Architecture
            </Button>
          </>
        }
      >
        <p>
          Architecture {w.architecture_id || 'Unknown'} · Functional{' '}
          {w.candidates.functional_baseline_id || 'Unknown'} · Power{' '}
          {w.candidates.power_baseline_id || 'Unknown'} · Candidates{' '}
          {w.candidate_baseline_id || 'Unknown'}
        </p>
        <p>
          Status: {plain(w.baselines.at(-1)?.approval_status || 'DRAFT')} · Current validation:{' '}
          {currentValidation?.id || 'Required'}
        </p>
      </Panel>
      <div className="metrics-row">
        {[
          ['Functional blocks', summary.functional_blocks],
          ['Implemented blocks', summary.implemented],
          ['Partially implemented', summary.partial],
          ['Not implemented', summary.not_implemented],
          ['Not verified', summary.not_verified],
          ['Selected component types', summary.component_types],
          ['Physical components', summary.physical_components],
          ['Power review required', summary.power_review_required],
          ['Critical issues', summary.critical_issues],
        ].map(([label, value]) => (
          <Metric
            key={label}
            label={String(label)}
            value={String(value)}
            detail="Deterministic current inputs"
          />
        ))}
      </div>
      <Panel
        title="Functional block allocation"
        description="Many-to-many allocation. One physical selection may implement several functions; channel coverage requires reviewed evidence."
        actions={
          <Button
            disabled={!editable || !active.length}
            onClick={() => setForm({ kind: 'allocations' })}
          >
            Allocate component
          </Button>
        }
      >
        <div className="table-scroll">
          <table>
            <thead>
              <tr>
                <th>Block</th>
                <th>Implementation</th>
                <th>Selected components / quantity</th>
                <th>Action</th>
              </tr>
            </thead>
            <tbody>
              {w.candidates.blocks.map((b) => {
                const row = w.validation.completeness.find((r) => r.block_id === b.id);
                return (
                  <tr key={b.id}>
                    <th>
                      {b.id} · {b.name}
                    </th>
                    <td>{plain(row?.status || 'NOT_IMPLEMENTED')}</td>
                    <td>
                      {row?.selection_ids.map((id) => {
                        const s = w.selections.find((s) => s.id === id);
                        return (
                          <p key={id}>
                            {id} · {plain(s ? name(s) : 'UNKNOWN')} · quantity {s?.input.quantity}
                          </p>
                        );
                      })}
                      {!row?.selection_ids.length && 'No component allocated'}
                    </td>
                    <td>
                      <Button disabled={!editable} onClick={() => setForm({ kind: 'selections' })}>
                        Select component
                      </Button>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </Panel>
      {comparing && (
        <Panel
          title="Component candidate comparison"
          description="Records from the candidate parts stage and independent compatibility results. Unknown availability and cost remain unknown."
        >
          <Link to="/components">Open full evidence-backed candidate comparison</Link>
          <div className="graph-toolbar">
            {w.candidates.components.map((c) => (
              <label key={c.id}>
                <input
                  type="checkbox"
                  checked={compare.includes(c.id)}
                  onChange={() =>
                    setCompare(
                      compare.includes(c.id)
                        ? compare.filter((id) => id !== c.id)
                        : [...compare, c.id],
                    )
                  }
                />
                {c.manufacturer} · {c.manufacturer_part_number}
              </label>
            ))}
          </div>
          <div className="table-scroll">
            <table>
              <thead>
                <tr>
                  <th>Parameter</th>
                  {compare.map((id) => (
                    <th key={id}>{part(id)?.manufacturer_part_number}</th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {[
                  'Manufacturer',
                  'Identity',
                  'Package',
                  'Lifecycle',
                  'Availability / cost',
                  'Compatibility',
                ].map((key) => (
                  <tr key={key}>
                    <th>{key}</th>
                    {compare.map((id) => {
                      const c = part(id);
                      return (
                        <td key={id}>
                          {key === 'Manufacturer'
                            ? c?.manufacturer
                            : key === 'Identity'
                              ? c?.identity_status
                              : key === 'Package'
                                ? `${c?.package || 'Unknown'} (declared; fit requires evidence)`
                                : key === 'Lifecycle'
                                  ? c?.lifecycle
                                  : key === 'Availability / cost'
                                    ? 'Unknown'
                                    : w.candidates.evaluations
                                        .filter((e) => e.component_id === id)
                                        .map((e) => (
                                          <div key={e.id}>
                                            <strong>
                                              {e.functional_block_id} · {plain(e.status)} ·{' '}
                                              {plain(e.suitability)}
                                            </strong>
                                            {e.results.map((r) => (
                                              <p key={r.id}>
                                                {plain(r.parameter)}: {plain(r.status)} ·{' '}
                                                {r.explanation} · Evidence{' '}
                                                {r.evidence_ids.join(', ') || 'None'}
                                              </p>
                                            ))}
                                          </div>
                                        ))}
                        </td>
                      );
                    })}
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Panel>
      )}
      <Panel
        title="Selected components"
        description="Quantity is counted once per active selection, independently of the number of functional allocations."
        actions={
          <Button disabled={!editable} onClick={() => setForm({ kind: 'selections' })}>
            Select reviewed candidate
          </Button>
        }
      >
        {!w.selections.some((s) => !s.deleted) && <p>No human component selections recorded.</p>}
        <div className="table-scroll">
          <table>
            <thead>
              <tr>
                <th>Selection / MPN</th>
                <th>Quantity / role</th>
                <th>Functional blocks</th>
                <th>Compatibility / power</th>
                <th>Decision</th>
                <th>Actions</th>
              </tr>
            </thead>
            <tbody>
              {w.selections
                .filter((s) => !s.deleted)
                .map((s) => (
                  <tr key={s.id}>
                    <th>
                      {s.id}
                      <p>{part(s.input.component_id)?.manufacturer}</p>
                      {name(s)}
                    </th>
                    <td>
                      {s.input.quantity} · {plain(s.input.role)}
                      <p>
                        {s.input.reference_designators.join(', ') ||
                          'Reference designators unassigned'}
                      </p>
                    </td>
                    <td>
                      {w.allocations
                        .filter((a) => !a.deleted && a.input.selection_id === s.id)
                        .map((a) => (
                          <p key={a.id}>
                            {a.input.block_id} · {plain(a.input.status)}
                          </p>
                        ))}
                    </td>
                    <td>
                      {w.candidates.evaluations
                        .filter((e) => e.component_id === s.input.component_id)
                        .map((e) => (
                          <p key={e.id}>
                            {e.functional_block_id}: {plain(e.status)} · {plain(e.suitability)}
                          </p>
                        ))}
                      Power:{' '}
                      {plain(
                        w.validation.power_impacts.find((p) => p.selection_id === s.id)?.status ||
                          'NOT_VERIFIED',
                      )}
                    </td>
                    <td>
                      {plain(s.input.status)}
                      {s.upstream_stamp !== w.upstream_stamp && <p>Needs validation again</p>}
                      <p>{s.input.rationale}</p>
                      <small>
                        {plain(s.actor)} · rev {s.revision}
                      </small>
                    </td>
                    <td>
                      <div className="selection-actions">
                        <Button onClick={() => setDetails(s.id)}>View {s.id}</Button>
                        <Button
                          disabled={!editable || s.input.status === 'SUPERSEDED'}
                          onClick={() => setForm({ kind: 'selections', record: s })}
                        >
                          Review {s.id}
                        </Button>
                        <Button
                          disabled={!editable || s.input.status === 'SUPERSEDED'}
                          onClick={() => setForm({ kind: 'replacement', record: s })}
                        >
                          Change component {s.id}
                        </Button>
                        <Button
                          disabled={!editable || s.input.status === 'SUPERSEDED'}
                          onClick={() => setForm({ kind: 'selections', record: s, remove: true })}
                        >
                          Remove {s.id}
                        </Button>
                      </div>
                    </td>
                  </tr>
                ))}
            </tbody>
          </table>
        </div>
      </Panel>
      {recordList('allocations', w.allocations, 'Allocation records')}
      {recordList('decisions', w.decisions, 'Engineering decisions')}
      {recordList('alternatives', w.alternatives, 'Alternative components')}
      <Panel
        title="Integration dependencies"
        description="Derived from approved functional interfaces/dependencies and explicit engineer implementation records. Interface names alone do not establish compatibility."
      >
        {w.validation.integration.map((d) => (
          <article className="research-card" key={d.key}>
            <strong>
              {d.selection_id} · {plain(d.dependency_type)} · {plain(d.status)}
            </strong>
            <p>{d.description}</p>
            <p>
              Related block: {d.related_block_id || 'Requires explicit mapping'} · Evidence:{' '}
              {d.evidence_ids.join(', ') || 'None'}
            </p>
          </article>
        ))}
      </Panel>
      {recordList('dependencies', w.dependencies, 'Dependency reviews')}
      <Panel
        title="Power impact assessment"
        description="Compares current reviewed component parameters and physical quantity with frozen power assumptions. No approved power record is changed."
      >
        {w.validation.power_impacts.map((p) => (
          <article className="research-card" key={p.selection_id}>
            <strong>
              {p.selection_id} · {plain(p.status)}
            </strong>
            <p>
              Power {p.power_baseline_id || 'Unknown'} · Rails {p.rail_ids.join(', ') || 'Unknown'}{' '}
              · Loads {p.load_ids.join(', ') || 'Unknown'}
            </p>
            {p.observed_differences.map((x, i) => (
              <p key={i}>{x}</p>
            ))}
            {p.proposed_updates.map((x, i) => (
              <p key={i}>{x}</p>
            ))}
          </article>
        ))}
      </Panel>
      <Panel
        title="Engineering issues"
        description="Original deterministic results persist. Review status cannot erase FAIL; controlled exceptions preserve risk and corrective action."
      >
        {!w.validation.issues.length && <p>No detected selection issues.</p>}
        {w.validation.issues.map((i) => (
          <article className="research-card" key={i.key}>
            <strong>
              {plain(i.severity)} · {plain(i.issue_type)} · {plain(i.status)}
            </strong>
            <p>{soften(i.description)}</p>
            <small>
              {i.key} · {i.requirement_ids.join(', ')} ·{' '}
              {i.blocking ? 'Blocks approval' : 'Advisory'}{' '}
              {i.exception_id && `· Exception ${i.exception_id}`}
            </small>
          </article>
        ))}
      </Panel>
      {recordList('issue-reviews', w.issue_reviews, 'Issue reviews')}
      {recordList('exceptions', w.exceptions, 'Engineering exceptions')}
      <Panel
        title="AI selection review"
        description="Advisory only; cannot select, approve, modify power architecture or override failures."
      >
        {active.map((s) => (
          <Button
            key={s.id}
            disabled={!editable}
            onClick={() =>
              void session.run(() =>
                selectionApi.mutate(projectId, 'review-ai', { selection_id: s.id }),
              )
            }
          >
            Request advisory review {s.id}
          </Button>
        ))}
        {w.ai_reviews.map((r) => (
          <article className="research-card" key={r.id}>
            <strong>
              {r.id} · {r.input.selection_id} · {plain(r.status)}
            </strong>
            {Object.entries(r.input)
              .filter(([key]) => key !== 'selection_id')
              .map(([key, value]) => (
                <p key={key}>
                  {readable(key)}: {Array.isArray(value) ? value.join('; ') : value}
                </p>
              ))}
          </article>
        ))}
      </Panel>
      <Panel
        title="Baseline history"
        description="Approved alternatives and unresolved issues remain frozen with each revision. These are engineering planning baselines, not production BOMs."
      >
        {w.baselines.map((b, index) => (
          <details key={`${b.id}:${b.version}`}>
            <summary>
              {b.id} · Revision {b.version} · {plain(b.approval_status)}
            </summary>
            <p>
              {b.rationale} · {b.approved_by} · {when(b.approved_at)}
            </p>
            <p>
              Functional {b.functional_baseline_id} · Power {b.power_baseline_id} · Candidates{' '}
              {b.candidate_baseline_id}
            </p>
            {b.selections.map((s) => (
              <p key={s.id}>
                {s.id} ·{' '}
                {b.components.find((c) => c.id === s.input.component_id)
                  ?.manufacturer_part_number || s.input.component_id}{' '}
                · quantity {s.input.quantity} · {plain(s.input.role)}
              </p>
            ))}
            <p>
              Physical components: {b.validation.summary.physical_components} · Exceptions:{' '}
              {b.exceptions.length}
            </p>
            {index > 0 && (
              <div>
                <strong>Changes from revision {w.baselines[index - 1].version}</strong>
                {b.selections.map((s) => {
                  const previous = w.baselines[index - 1].selections.find((x) => x.id === s.id);
                  return (
                    <p key={s.id}>
                      {s.id}:{' '}
                      {previous
                        ? previous.input.quantity === s.input.quantity
                          ? 'retained'
                          : 'quantity changed'
                        : 'new/replacement selection'}
                    </p>
                  );
                })}
                {w.baselines[index - 1].selections
                  .filter((old) => !b.selections.some((s) => s.id === old.id))
                  .map((s) => (
                    <p key={s.id}>{s.id}: removed/superseded</p>
                  ))}
              </div>
            )}
          </details>
        ))}
        <Button
          onClick={() =>
            void session.run(async () => setAudit(await selectionApi.history(projectId)))
          }
        >
          Load audit history
        </Button>
        {audit.map((a) => (
          <article key={a.id}>
            <strong>
              {a.id} · {a.entity_id} · {a.action}
            </strong>
            <p>{a.rationale}</p>
            <small>
              {plain(a.actor)} · {when(a.created_at)}
            </small>
          </article>
        ))}
      </Panel>
      <DetailPanel
        error={session.error}
        open={!!selected}
        onOpenChange={(open) => {
          if (!open) setDetails(null);
        }}
        title={selected ? `Selected component details · ${selected.id}` : 'Selection'}
        description="Exact identity, reviewed evidence and retained engineering decisions."
      >
        {selected && (
          <>
            <h3>
              {part(selected.input.component_id)?.manufacturer} · {name(selected)}
            </h3>
            <p>
              Quantity {selected.input.quantity} · {plain(selected.input.role)} ·{' '}
              {plain(selected.input.status)}
            </p>
            <p>{selected.input.rationale}</p>
            {w.instances
              ?.filter((instance) => instance.selection_id === selected.id)
              .map((instance) => (
                <p key={instance.id}>
                  {instance.id} ·{' '}
                  {instance.reference_designator || 'Reference designator unassigned'}
                </p>
              ))}
            <p>
              Functional blocks:{' '}
              {w.allocations
                .filter((a) => !a.deleted && a.input.selection_id === selected.id)
                .map((a) => a.input.block_id)
                .join(', ') || 'Unallocated'}
            </p>
            {w.candidates.parameters
              .filter((p) => p.component_id === selected.input.component_id)
              .map((p) => (
                <article key={p.id}>
                  <strong>
                    {plain(p.parameter)}: {parameterText(p.value)} {p.unit} ·{' '}
                    {plain(p.review_status)}
                  </strong>
                  <blockquote>{p.excerpt}</blockquote>
                  <p>
                    {p.evidence.id} · Source {p.source_id} · page {p.locator.page || 'N/A'}
                  </p>
                </article>
              ))}
            {w.candidates.sources
              .filter((source) => part(selected.input.component_id)?.source_ids.includes(source.id))
              .map((source) => (
                <p key={source.id}>
                  <a href={source.canonical_url} target="_blank" rel="noreferrer">
                    {source.id} · {source.title}
                  </a>
                </p>
              ))}
            {w.decisions
              .filter((d) => d.input.selection_id === selected.id)
              .map((d) => (
                <p key={d.id}>
                  {d.id} · {plain(d.input.decision_type)}: {d.input.rationale} · {plain(d.actor)}
                </p>
              ))}
          </>
        )}
      </DetailPanel>
      <DetailPanel
        error={session.error}
        modal
        open={!!form}
        onOpenChange={(open) => {
          if (!open) setForm(null);
        }}
        title={
          form
            ? `${form.remove ? 'Remove' : form.record ? 'Review / change' : 'Add'} ${form.kind}`
            : 'Engineer action'
        }
        description="Explicit engineer action with rationale and audit history."
      >
        {form && (
          <SelectionForm
            key={`${form.kind}:${form.record?.id || 'new'}:${form.remove}`}
            kind={form.kind}
            record={form.record}
            workspace={w}
            busy={!editable}
            onSave={(input, actor) => {
              const path =
                form.kind === 'replacement'
                  ? `replace/${form.record!.id}`
                  : `records/${form.kind}${form.record ? `/${form.record.id}` : ''}`;
              void session
                .run(() =>
                  selectionApi.mutate(
                    projectId,
                    path,
                    {
                      input,
                      actor,
                      expected_fingerprint: w.fingerprint,
                      expected_revision: form.record?.revision || null,
                    },
                    form.remove
                      ? 'DELETE'
                      : form.record && form.kind !== 'replacement'
                        ? 'PATCH'
                        : 'POST',
                  ),
                )
                .then((ok) => {
                  if (ok) setForm(null);
                });
            }}
          />
        )}
      </DetailPanel>
      <DetailPanel
        error={session.error}
        modal
        open={approving}
        onOpenChange={setApproving}
        title="Approve component architecture"
        description="Human approval freezes selections, allocations, evidence, issues, exceptions and decisions. It does not establish electrical or production readiness."
      >
        <p>
          {summary.component_types} component types · {summary.physical_components} physical
          instances · {summary.implemented}/{summary.functional_blocks} implemented blocks ·{' '}
          {w.validation.issues.filter((i) => i.blocking && !i.exception_id).length} blocking issues
          without exception
        </p>
        <form
          className="comparison-form"
          onSubmit={(e) => {
            e.preventDefault();
            const f = new FormData(e.currentTarget);
            void session
              .run(() =>
                selectionApi.mutate(projectId, 'approve', {
                  expected_fingerprint: w.fingerprint,
                  rationale: f.get('rationale'),
                  actor: f.get('actor'),
                  acknowledged: f.has('acknowledged'),
                }),
              )
              .then((ok) => {
                if (ok) setApproving(false);
              });
          }}
        >
          <label>
            Approval rationale
            <textarea name="rationale" required maxLength={4000} />
          </label>
          <label>
            Approving local engineer
            <input name="actor" required maxLength={120} />
          </label>
          <label>
            <input type="checkbox" name="acknowledged" required />I reviewed selections,
            completeness, failures, power impacts, dependencies and all exceptions
          </label>
          <Button type="submit" disabled={!editable || !currentValidation?.can_approve}>
            Confirm component architecture approval
          </Button>
        </form>
      </DetailPanel>
    </>
  );
}
