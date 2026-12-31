import { plain, readable } from '../../utils/format';
import { useState, type ReactNode } from 'react';
import { Button } from '../common/Button';
import { ConditionsEditor } from '../components/ParameterForm';
import { ParameterValueEditor } from '../components/ParameterValueEditor';
import { emptyConditions, units } from '../../types/components';
import {
  methods,
  scopes,
  type Plan,
  type PlanInput,
  type ManualEvidence,
  type ManualInput,
  type VerificationWorkspace,
  type VerificationLink,
  type LinkInput,
  type Assumption,
  type AssumptionInput,
} from '../../types/verification';
const field = (name: string, child: ReactNode) => (
  <label className="form-field" key={name}>
    {name}
    {child}
  </label>
);
const choice = (value: string, change: (v: string) => void, values: readonly string[]) => (
  <select value={value} onChange={(e) => change(e.target.value)}>
    {values.map((v) => (
      <option value={v} key={v}>
        {plain(v)}
      </option>
    ))}
  </select>
);
export type EditForm =
  | { kind: 'plan'; record: Plan }
  | { kind: 'evidence'; record?: ManualEvidence }
  | { kind: 'link'; record?: VerificationLink }
  | { kind: 'assumption'; record?: Assumption };
export function VerificationForm({
  form,
  w,
  requirementId,
  busy,
  save,
}: {
  form: EditForm;
  w: VerificationWorkspace;
  requirementId: string;
  busy: boolean;
  save: (path: string, input: unknown, revision?: number) => Promise<boolean>;
}) {
  const [value, setValue] = useState<PlanInput | ManualInput | LinkInput | AssumptionInput>(
    () =>
      form.record?.input ??
      (form.kind === 'evidence'
        ? {
            requirement_ids: [requirementId],
            parameter:
              w.plans.find((p) => p.input.requirement_id === requirementId)?.input.planned_checks[0]
                ?.parameter ?? 'RECORDED_OBSERVATION',
            evidence_type: 'TEST_REPORT',
            method: 'TEST',
            scope:
              w.plans.find((p) => p.input.requirement_id === requirementId)?.input.scope ??
              'PHYSICAL_HARDWARE_LEVEL',
            description: '',
            value: { kind: 'UNKNOWN' },
            unit: 'none',
            conditions: { ...emptyConditions },
            date: '',
            engineer: '',
            subject_baseline: w.baseline_refs
              ? `${w.baseline_refs.component_baseline_id}@${w.baseline_refs.component_baseline_version}`
              : '',
            report_reference: '',
            attachment_reference: null,
            performed: false,
          }
        : form.kind === 'link'
          ? {
              requirement_id: requirementId,
              implementation_type: 'COMPONENT_SELECTION',
              implementation_id: '',
              relationship: 'IMPLEMENTS',
              evidence_ids: [],
              rationale: '',
            }
          : {
              requirement_ids: [requirementId],
              description: '',
              source: '',
              impact: '',
              accepted: false,
            }),
  );
  const update = (patch: object) => setValue({ ...value, ...patch });
  return (
    <form
      className="form-grid"
      onSubmit={(e) => {
        e.preventDefault();
        const paths = {
          plan: 'plans',
          evidence: 'evidence',
          link: 'links',
          assumption: 'assumptions',
        };
        void save(
          `${paths[form.kind]}${form.record ? `/${form.record.id}` : ''}`,
          value,
          form.record?.revision,
        );
      }}
    >
      {form.kind === 'plan' &&
        (() => {
          const v = value as PlanInput;
          return (
            <>
              <p>
                {v.requirement_id} · approved targets stay fixed. Map each check to its actual
                implementation and operating conditions.
              </p>
              {field(
                'Verification method',
                choice(v.method, (method) => update({ method }), methods),
              )}
              {field(
                'Verification scope',
                choice(v.scope, (scope) => update({ scope }), scopes),
              )}
              {field(
                'Acceptance criteria',
                <textarea
                  required
                  value={v.acceptance_criteria}
                  onChange={(e) => update({ acceptance_criteria: e.target.value })}
                />,
              )}
              {field(
                'Plan status',
                choice(v.status, (status) => update({ status }), [
                  'DRAFT',
                  'REVIEWED',
                  'NEEDS_MAPPING',
                ]),
              )}
              {v.planned_checks.map((c, index) => {
                const change = (patch: object) =>
                  update({
                    planned_checks: v.planned_checks.map((x, i) =>
                      i === index ? { ...x, ...patch } : x,
                    ),
                  });
                return (
                  <fieldset className="power-fieldset" key={c.key}>
                    <legend>
                      {c.key} · {plain(c.check_type)}
                    </legend>
                    {field(
                      'Parameter key',
                      <input
                        required
                        value={c.parameter}
                        onChange={(e) => change({ parameter: e.target.value })}
                      />,
                    )}
                    <p>
                      Approved criterion: {JSON.stringify(c.expected)} {c.unit} · {c.operation} ·
                      mandatory {String(c.mandatory)}
                    </p>
                    {c.key !== 'PRIMARY' &&
                      (c.expected.kind === 'UNKNOWN' || c.requirement_ids.length > 1) &&
                      field(
                        'Supplemental approved criterion',
                        <select
                          value={c.requirement_ids.find((id) => id !== v.requirement_id) ?? ''}
                          onChange={(e) => {
                            const criterion = w.plans
                              .find((p) => p.input.requirement_id === e.target.value)
                              ?.input.planned_checks.find(
                                (x) => x.key === 'PRIMARY' && x.parameter === c.parameter,
                              );
                            change(
                              criterion
                                ? {
                                    expected: criterion.expected,
                                    unit: criterion.unit,
                                    operation: criterion.operation,
                                    requirement_ids: [v.requirement_id, e.target.value],
                                  }
                                : {
                                    expected: { kind: 'UNKNOWN' },
                                    unit: 'none',
                                    operation: 'UNRESOLVED',
                                    requirement_ids: [v.requirement_id],
                                  },
                            );
                          }}
                        >
                          <option value="">Unresolved — no approved target</option>
                          {w.plans
                            .filter(
                              (p) =>
                                p.input.requirement_id !== v.requirement_id &&
                                p.input.planned_checks.some(
                                  (x) =>
                                    x.key === 'PRIMARY' &&
                                    x.parameter === c.parameter &&
                                    x.expected.kind !== 'UNKNOWN',
                                ),
                            )
                            .map((p) => (
                              <option key={p.id} value={p.input.requirement_id}>
                                {p.input.requirement_id} ·{' '}
                                {
                                  w.requirements.find((r) => r.id === p.input.requirement_id)
                                    ?.content.title
                                }
                              </option>
                            ))}
                        </select>,
                      )}
                    {field(
                      'Selected implementations',
                      <select
                        multiple
                        value={c.selection_ids}
                        onChange={(e) =>
                          change({
                            selection_ids: Array.from(e.target.selectedOptions, (o) => o.value),
                          })
                        }
                      >
                        {w.selections.map((s) => (
                          <option key={s.id} value={s.id}>
                            {s.id} ·{' '}
                            {
                              w.components.find((p) => p.id === s.input.component_id)
                                ?.manufacturer_part_number
                            }{' '}
                            × {s.input.quantity}
                          </option>
                        ))}
                      </select>,
                    )}
                    {field(
                      'Quantity treatment',
                      choice(c.quantity_mode, (quantity_mode) => change({ quantity_mode }), [
                        'EACH_COMPONENT',
                        'SUM_CAPACITY',
                        'PHYSICAL_QUANTITY',
                      ]),
                    )}
                    {field(
                      'Peer selection',
                      <select
                        value={c.peer_selection_id ?? ''}
                        onChange={(e) => change({ peer_selection_id: e.target.value || null })}
                      >
                        <option value="">Unmapped</option>
                        {w.selections.map((s) => (
                          <option key={s.id}>{s.id}</option>
                        ))}
                      </select>,
                    )}
                    {field(
                      'Interface / power implementation',
                      <select
                        value={c.implementation_id ?? ''}
                        onChange={(e) => change({ implementation_id: e.target.value || null })}
                      >
                        <option value="">Unmapped</option>
                        {w.implementation_options.map(([id, type]) => (
                          <option key={id} value={id}>
                            {id} · {type}
                          </option>
                        ))}
                      </select>,
                    )}
                    <ConditionsEditor
                      value={c.conditions}
                      onChange={(conditions) => change({ conditions })}
                    />
                    <details>
                      <summary>Peer endpoint conditions</summary>
                      <ConditionsEditor
                        value={c.peer_conditions}
                        onChange={(peer_conditions) => change({ peer_conditions })}
                      />
                    </details>
                    {field(
                      'Check rationale',
                      <textarea
                        required
                        value={c.rationale}
                        onChange={(e) => change({ rationale: e.target.value })}
                      />,
                    )}
                  </fieldset>
                );
              })}
              {field(
                'Engineering rationale',
                <textarea
                  required
                  value={v.rationale}
                  onChange={(e) => update({ rationale: e.target.value })}
                />,
              )}
            </>
          );
        })()}
      {form.kind === 'evidence' &&
        (() => {
          const v = value as ManualInput;
          return (
            <>
              <p>
                External report metadata is an engineer declaration. Files are not uploaded or
                authenticated by this form. Record measurements only when actually performed.
              </p>
              {field(
                'Requirement IDs (comma separated)',
                <input
                  required
                  value={v.requirement_ids.join(',')}
                  onChange={(e) =>
                    update({
                      requirement_ids: e.target.value
                        .split(',')
                        .map((x) => x.trim())
                        .filter(Boolean),
                    })
                  }
                />,
              )}
              {field(
                'Parameter',
                <input
                  required
                  value={v.parameter}
                  onChange={(e) => update({ parameter: e.target.value })}
                />,
              )}
              {field(
                'Evidence type',
                choice(v.evidence_type, (evidence_type) => update({ evidence_type }), [
                  'BENCH_MEASUREMENT',
                  'OSCILLOSCOPE_CAPTURE',
                  'TEST_REPORT',
                  'INSPECTION_RECORD',
                  'CERTIFICATION_RECORD',
                ]),
              )}
              {field(
                'Method',
                choice(v.method, (method) => update({ method }), methods),
              )}
              {field(
                'Scope',
                choice(v.scope, (scope) => update({ scope }), scopes),
              )}
              {field(
                'Description',
                <textarea
                  required
                  value={v.description}
                  onChange={(e) => update({ description: e.target.value })}
                />,
              )}
              <ParameterValueEditor value={v.value} onChange={(value) => update({ value })} />
              {field(
                'Unit',
                choice(v.unit, (unit) => update({ unit }), units),
              )}
              <ConditionsEditor
                value={v.conditions}
                onChange={(conditions) => update({ conditions })}
              />
              {(['date', 'engineer', 'subject_baseline', 'report_reference'] as const).map((key) =>
                field(
                  readable(key),
                  <input
                    key={key}
                    required
                    type={key === 'date' ? 'date' : 'text'}
                    value={v[key]}
                    onChange={(e) => update({ [key]: e.target.value })}
                  />,
                ),
              )}
              {field(
                'External attachment reference',
                <input
                  value={v.attachment_reference ?? ''}
                  onChange={(e) => update({ attachment_reference: e.target.value || null })}
                />,
              )}
              <label>
                <input
                  type="checkbox"
                  checked={v.performed}
                  onChange={(e) => update({ performed: e.target.checked })}
                />
                Actual test / inspection / certification performed
              </label>
            </>
          );
        })()}
      {form.kind === 'link' &&
        (() => {
          const v = value as LinkInput;
          return (
            <>
              {field(
                'Requirement',
                <select
                  value={v.requirement_id}
                  onChange={(e) => update({ requirement_id: e.target.value })}
                >
                  {w.requirements.map((r) => (
                    <option key={r.id}>{r.id}</option>
                  ))}
                </select>,
              )}
              {field(
                'Implementation',
                <select
                  required
                  value={`${v.implementation_type}:${v.implementation_id}`}
                  onChange={(e) => {
                    const [implementation_type, ...id] = e.target.value.split(':');
                    update({ implementation_type, implementation_id: id.join(':') });
                  }}
                >
                  <option value={`${v.implementation_type}:`}>
                    Select approved implementation
                  </option>
                  {w.implementation_options.map(([id, type]) => (
                    <option key={id} value={`${type}:${id}`}>
                      {id} · {type}
                    </option>
                  ))}
                </select>,
              )}
              {field(
                'Relationship',
                <input
                  required
                  value={v.relationship}
                  onChange={(e) => update({ relationship: e.target.value })}
                />,
              )}
              {field(
                'Evidence IDs (comma separated)',
                <input
                  value={v.evidence_ids.join(',')}
                  onChange={(e) =>
                    update({
                      evidence_ids: e.target.value
                        .split(',')
                        .map((x) => x.trim())
                        .filter(Boolean),
                    })
                  }
                />,
              )}
              {field(
                'Rationale',
                <textarea
                  required
                  value={v.rationale}
                  onChange={(e) => update({ rationale: e.target.value })}
                />,
              )}
            </>
          );
        })()}
      {form.kind === 'assumption' &&
        (() => {
          const v = value as AssumptionInput;
          return (
            <>
              {field(
                'Requirement IDs (comma separated)',
                <input
                  required
                  value={v.requirement_ids.join(',')}
                  onChange={(e) =>
                    update({
                      requirement_ids: e.target.value
                        .split(',')
                        .map((x) => x.trim())
                        .filter(Boolean),
                    })
                  }
                />,
              )}
              {(['description', 'source', 'impact'] as const).map((key) =>
                field(
                  key,
                  <textarea
                    key={key}
                    required
                    value={v[key]}
                    onChange={(e) => update({ [key]: e.target.value })}
                  />,
                ),
              )}
              <label>
                <input
                  type="checkbox"
                  checked={v.accepted}
                  onChange={(e) => update({ accepted: e.target.checked })}
                />
                Accept assumption (does not establish a verified fact)
              </label>
            </>
          );
        })()}
      <Button type="submit" variant="primary" disabled={busy}>
        Save {plain(form.kind)}
      </Button>
    </form>
  );
}
