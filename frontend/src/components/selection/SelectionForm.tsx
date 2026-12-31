import { plain } from '../../utils/format';
import type { FormEvent } from 'react';
import { Button } from '../common/Button';
import type { Kind, SelectionEntity, SelectionWorkspace } from '../../types/selection';
export function SelectionForm({
  kind,
  record,
  workspace: w,
  busy,
  onSave,
}: {
  kind: Kind | 'replacement';
  record?: SelectionEntity;
  workspace: SelectionWorkspace;
  busy: boolean;
  onSave: (input: unknown, actor: string) => void;
}) {
  const old = (record?.input || {}) as unknown as Record<string, unknown>;
  const value = (key: string, fallback = '') =>
    typeof old[key] === 'string' ? String(old[key]) : fallback;
  const list = (key: string) => (Array.isArray(old[key]) ? (old[key] as string[]).join('\n') : '');
  const current = w.selections.filter(
    (s) => !s.deleted && !['SUPERSEDED', 'REJECTED'].includes(s.input.status),
  );
  const base = w.candidates.baselines.find((b) => b.id === w.candidate_baseline_id);
  const parts = w.candidates.components.filter(
    (c) =>
      c.identity_status === 'IDENTITY_CONFIRMED' &&
      base?.candidates.some(
        (x) => x.component_id === c.id && ['REVIEWED', 'NEEDS_INVESTIGATION'].includes(x.status),
      ),
  );
  const select = (
    name: string,
    label: string,
    options: { id: string; label: string }[],
    optional = false,
  ) => (
    <label>
      {label}
      <select name={name} defaultValue={value(name)} required={!optional}>
        {optional && <option value="">Not specified</option>}
        {options.map((o) => (
          <option key={o.id} value={o.id}>
            {o.label}
          </option>
        ))}
      </select>
    </label>
  );
  const options = (name: string, label: string, values: string[], fallback?: string) => (
    <label>
      {label}
      <select name={name} defaultValue={value(name, fallback || values[0])}>
        {values.map((id) => (
          <option value={id} key={id}>
            {plain(id)}
          </option>
        ))}
      </select>
    </label>
  );
  const note = (name: string, label: string, required = true, multi = false) => (
    <label>
      {label}
      <textarea
        name={name}
        defaultValue={multi ? list(name) : value(name)}
        required={required}
        maxLength={4000}
      />
    </label>
  );
  const selections = (name = 'selection_id', label = 'Selected component', optional = false) =>
    select(
      name,
      label,
      current.map((s) => ({
        id: s.id,
        label: `${s.id} · ${w.candidates.components.find((c) => c.id === s.input.component_id)?.manufacturer_part_number || s.input.component_id}`,
      })),
      optional,
    );
  const blocks = (name = 'block_id', optional = false) =>
    select(
      name,
      'Functional block',
      w.candidates.blocks.map((b) => ({ id: b.id, label: `${b.id} · ${b.name}` })),
      optional,
    );
  const evidence = (
    <label>
      Reviewed supporting evidence
      <select
        multiple
        name="evidence_ids"
        defaultValue={Array.isArray(old.evidence_ids) ? (old.evidence_ids as string[]) : []}
      >
        {w.candidates.parameters
          .filter((p) => p.review_status === 'REVIEWED')
          .map((p) => (
            <option key={p.evidence.id} value={p.evidence.id}>
              {p.evidence.id} · {p.component_id} · {p.parameter} · {p.excerpt.slice(0, 90)}
            </option>
          ))}
      </select>
    </label>
  );
  function submit(e: FormEvent<HTMLFormElement>) {
    e.preventDefault();
    const f = new FormData(e.currentTarget);
    const s = (key: string) => String(f.get(key) || '');
    const array = (key: string) =>
      s(key)
        .split(/[\n,]+/)
        .map((x) => x.trim())
        .filter(Boolean);
    const ids = f.getAll('evidence_ids').map(String);
    let input: unknown;
    switch (kind) {
      case 'selections':
      case 'replacement':
        input = {
          component_id: s('component_id'),
          status: s('status'),
          role: s('role'),
          origin: s('origin'),
          quantity: Number(s('quantity')),
          rationale: s('rationale'),
          evidence_ids: ids,
          acknowledged_unknowns: f.has('acknowledged_unknowns'),
          reference_designators: array('reference_designators'),
        };
        break;
      case 'allocations':
        input = {
          selection_id: s('selection_id'),
          block_id: s('block_id'),
          allocation_type: s('allocation_type'),
          status: s('status'),
          capability_description: s('capability_description'),
          rationale: s('rationale'),
          evidence_ids: ids,
        };
        break;
      case 'decisions':
        input = {
          selection_id: s('selection_id'),
          decision_type: s('decision_type'),
          rationale: s('rationale'),
          alternatives_considered: array('alternatives_considered'),
          tradeoffs: array('tradeoffs'),
          known_risks: array('known_risks'),
          unresolved_questions: array('unresolved_questions'),
          evidence_ids: ids,
        };
        break;
      case 'alternatives':
        input = {
          selection_id: s('selection_id'),
          component_id: s('component_id'),
          status: s('status'),
          classification: s('classification'),
          substitution_constraints: array('substitution_constraints'),
          rationale: s('rationale'),
          evidence_ids: ids,
        };
        break;
      case 'dependencies':
        input = {
          requirement_key: s('requirement_key') || null,
          selection_id: s('selection_id'),
          dependency_type: s('dependency_type'),
          description: s('description'),
          related_block_id: s('related_block_id') || null,
          related_selection_id: s('related_selection_id') || null,
          allocation_id: s('allocation_id') || null,
          integrated: f.has('integrated'),
          status: s('status'),
          rationale: s('rationale'),
          evidence_ids: ids,
        };
        break;
      case 'exceptions': {
        const issue = w.validation.issues.find((i) => i.key === s('issue_key'))!;
        input = {
          issue_key: issue.key,
          selection_id: issue.selection_id,
          requirement_ids: issue.requirement_ids,
          exception_type: s('exception_type'),
          technical_justification: s('technical_justification'),
          known_risk: s('known_risk'),
          corrective_action: s('corrective_action'),
        };
        break;
      }
      case 'issue-reviews':
        input = { issue_key: s('issue_key'), status: s('status'), rationale: s('rationale') };
        break;
    }
    onSave(input, s('actor'));
  }
  return (
    <form className="comparison-form" onSubmit={submit}>
      <p className="engineering-note">
        This is an explicit local engineer action. The actor label is unauthenticated. Original
        compatibility failures and unknowns remain visible.
      </p>
      {(kind === 'selections' || kind === 'replacement') && (
        <>
          {select(
            'component_id',
            'Reviewed candidate',
            parts.map((c) => ({
              id: c.id,
              label: `${c.manufacturer} · ${c.manufacturer_part_number} · ${c.id}`,
            })),
          )}
          <label>
            Quantity
            <input
              type="number"
              name="quantity"
              min={1}
              max={100000}
              step={1}
              required
              defaultValue={Number(old.quantity) || 1}
            />
          </label>
          {options('role', 'Selection role', [
            'PRIMARY',
            'SUPPORTING',
            'ALTERNATIVE',
            'OPTIONAL',
            'INTEGRATED_FUNCTION',
          ])}
          {options(
            'status',
            'Selection status',
            ['PROPOSED', 'UNDER_REVIEW', 'SELECTED', 'REJECTED'],
            'SELECTED',
          )}
          {options('origin', 'Selection origin', [
            'ENGINEER_SELECTED',
            'ENGINEER_IMPORTED',
            'AI_RECOMMENDATION_ACCEPTED',
          ])}
          {note(
            'reference_designators',
            'Physical reference designators (optional, one per line)',
            false,
            true,
          )}
          <label>
            <input
              type="checkbox"
              name="acknowledged_unknowns"
              defaultChecked={old.acknowledged_unknowns === true}
            />
            I acknowledge unresolved compatibility, warnings and known failures; selection does not
            verify them
          </label>
        </>
      )}
      {!['selections', 'replacement', 'exceptions', 'issue-reviews'].includes(kind) && selections()}
      {kind === 'allocations' && (
        <>
          {blocks()}
          {options('allocation_type', 'Allocation type', [
            'PRIMARY',
            'SUPPORTING',
            'INTEGRATED_FUNCTION',
          ])}
          {options('status', 'Implementation status', [
            'NOT_VERIFIED',
            'PARTIALLY_IMPLEMENTED',
            'IMPLEMENTED',
          ])}
          {note('capability_description', 'Capability and quantity/channel coverage rationale')}
        </>
      )}
      {kind === 'decisions' && (
        <>
          {options('decision_type', 'Decision type', [
            'SELECT_COMPONENT',
            'REJECT_COMPONENT',
            'CHANGE_COMPONENT',
            'APPROVE_ALTERNATIVE',
            'REJECT_ALTERNATIVE',
            'ACCEPT_RISK',
            'REQUEST_REVALIDATION',
            'SUPERSEDE_SELECTION',
          ])}
          {note(
            'alternatives_considered',
            'Alternative component IDs considered (one per line)',
            false,
            true,
          )}
          {note('tradeoffs', 'Trade-offs (one per line)', false, true)}
          {note('known_risks', 'Known risks (one per line)', false, true)}
          {note('unresolved_questions', 'Unresolved questions (one per line)', false, true)}
        </>
      )}
      {kind === 'alternatives' && (
        <>
          {select(
            'component_id',
            'Alternative component',
            parts.map((c) => ({
              id: c.id,
              label: `${c.manufacturer} · ${c.manufacturer_part_number}`,
            })),
          )}
          {options('status', 'Alternative status', [
            'PROPOSED',
            'UNDER_REVIEW',
            'APPROVED_ALTERNATIVE',
            'REJECTED',
          ])}
          {options('classification', 'Substitution classification', [
            'NOT_VERIFIED',
            'FUNCTIONAL_ALTERNATIVE',
            'REDESIGN_REQUIRED',
            'NOT_COMPATIBLE',
            'DROP_IN_CANDIDATE',
          ])}
          {note('substitution_constraints', 'Substitution constraints (one per line)', true, true)}
          <p>
            Pinout: NOT VERIFIED unless reviewed matching evidence supports a drop-in candidate.
            Approval does not guarantee interchangeability.
          </p>
        </>
      )}
      {kind === 'dependencies' && (
        <>
          {select(
            'requirement_key',
            'Integration requirement',
            w.validation.integration.map((d) => ({
              id: d.key,
              label: `${d.selection_id} · ${d.dependency_type} · ${d.related_block_id || 'Power mapping'}`,
            })),
            true,
          )}
          {options('dependency_type', 'Dependency type', [
            'POWER_SUPPLY',
            'CLOCK',
            'RESET',
            'PROGRAMMING',
            'DEBUG',
            'RF_INTERFACE',
            'ANTENNA',
            'SIM_INTERFACE',
            'LEVEL_SHIFTING',
            'TERMINATION',
            'PROTECTION',
            'EXTERNAL_MEMORY',
            'REFERENCE_VOLTAGE',
            'HOST_COMMUNICATION',
            'OTHER',
          ])}
          {note('description', 'Required supporting function')}
          {blocks('related_block_id', true)}
          {selections('related_selection_id', 'Related selected component', true)}
          {select(
            'allocation_id',
            'Actual implementation allocation',
            w.allocations
              .filter((a) => !a.deleted)
              .map((a) => ({
                id: a.id,
                label: `${a.id} · ${a.input.selection_id} · ${a.input.block_id}`,
              })),
            true,
          )}
          <label>
            <input name="integrated" type="checkbox" defaultChecked={old.integrated === true} />
            Integrated implementation justified by reviewed evidence
          </label>
          {options('status', 'Integration status', [
            'NOT_VERIFIED',
            'PARTIALLY_SATISFIED',
            'MISSING',
            'SATISFIED',
            'NOT_APPLICABLE',
          ])}
        </>
      )}
      {kind === 'exceptions' && (
        <>
          {select(
            'issue_key',
            'Current issue to waive',
            w.validation.issues
              .filter((i) => i.waivable && i.blocking && !i.exception_id)
              .map((i) => ({ id: i.key, label: `${i.severity} · ${i.description}` })),
          )}
          {note('exception_type', 'Exception type')}
          {note('technical_justification', 'Technical justification')}
          {note('known_risk', 'Known risk')}
          {note('corrective_action', 'Required corrective action')}
          <p>
            Use BLOCK_NOT_APPLICABLE only for an explicitly justified block disposition. Failed
            requirement IDs and selected component are copied from the detected issue. An exception
            never changes FAIL into PASS.
          </p>
        </>
      )}
      {kind === 'issue-reviews' && (
        <>
          {select(
            'issue_key',
            'Engineering issue',
            w.validation.issues.map((i) => ({ id: i.key, label: i.description })),
          )}
          {options('status', 'Issue review status', ['UNDER_REVIEW', 'OPEN'])}
        </>
      )}
      {!['exceptions'].includes(kind) && note('rationale', 'Engineering rationale')}
      {!['exceptions', 'issue-reviews'].includes(kind) && evidence}
      <label>
        Local engineer label
        <input
          name="actor"
          required
          maxLength={120}
          placeholder="Engineer name or local audit marker"
        />
      </label>
      <Button type="submit" disabled={busy}>
        Confirm engineer action
      </Button>
    </form>
  );
}
