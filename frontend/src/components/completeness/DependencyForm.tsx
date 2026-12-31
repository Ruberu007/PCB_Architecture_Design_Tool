import { plain } from '../../utils/format';
import { useState } from 'react';
import type { CompletenessWorkspace, ManufacturerDependencyInput } from '../../types/completeness';
export function DependencyForm({
  workspace: w,
  disabled,
  save,
}: {
  workspace: CompletenessWorkspace;
  disabled: boolean;
  save: (input: ManufacturerDependencyInput, id?: string, revision?: number) => Promise<boolean>;
}) {
  const [v, setV] = useState<ManufacturerDependencyInput>({
    name: '',
    target_function_id: null,
    category: 'OTHER',
    selection_id: '',
    classification: 'UNKNOWN',
    applicability: 'UNKNOWN',
    condition: '',
    implementation_status: 'NOT_VERIFIED',
    implementation_type: 'UNKNOWN',
    implementation_selection_ids: [],
    requirement_ids: [],
    block_ids: [],
    interface_ids: [],
    power_rail_ids: [],
    evidence_ids: [],
    rationale: '',
  });
  const [message, setMessage] = useState('');
  const [edit, setEdit] = useState('');
  const set = (key: keyof ManufacturerDependencyInput, value: unknown) =>
    setV((old) => ({ ...old, [key]: value }));
  const select = (key: keyof ManufacturerDependencyInput, label: string, options: string[]) => (
    <label key={key}>
      {label}
      <select value={String(v[key] || '')} onChange={(e) => set(key, e.target.value)}>
        {options.map((s) => (
          <option value={s} key={s}>
            {plain(s)}
          </option>
        ))}
      </select>
    </label>
  );
  const refs = (
    key: keyof ManufacturerDependencyInput,
    label: string,
    options: { id: string; name: string }[],
  ) => (
    <label key={key}>
      {label}
      <select
        multiple
        value={v[key] as string[]}
        onChange={(e) =>
          set(
            key,
            Array.from(e.target.selectedOptions, (x) => x.value),
          )
        }
      >
        {options.map((s) => (
          <option key={s.id} value={s.id}>
            {s.name}
          </option>
        ))}
      </select>
    </label>
  );
  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        void save(
          v,
          edit.startsWith('DERIVED:') ? undefined : edit || undefined,
          w.dependencies.find((d) => d.id === edit)?.revision,
        ).then((ok) =>
          setMessage(
            ok
              ? 'Classification saved. Re-run analysis to apply it.'
              : 'Classification could not be saved. Inspect the error above.',
          ),
        );
      }}
    >
      <h3>Manufacturer dependency classification</h3>
      <label>
        Edit existing classification
        <select
          value={edit}
          onChange={(e) => {
            setEdit(e.target.value);
            const d = w.dependencies.find((d) => d.id === e.target.value);
            if (d) setV(d.input);
          }}
        >
          <option value="">New classification</option>
          {w.dependencies.map((d) => (
            <option key={d.id} value={d.id}>
              {d.id} · {d.input.name}
            </option>
          ))}
        </select>
      </label>
      <p>
        Select existing reviewed manufacturer evidence for the exact selected part. Classification
        is an engineer interpretation; optional reference-design circuitry remains optional.
      </p>
      <label>
        Required function name
        <input required value={v.name} onChange={(e) => set('name', e.target.value)} />
      </label>
      <label>
        Applies to existing function
        <select
          value={v.target_function_id || ''}
          onChange={(e) => {
            const f = w.functions.find((f) => f.id === e.target.value);
            setV((old) => ({
              ...old,
              target_function_id: f?.id || null,
              name: f?.name || old.name,
              category: f?.category || old.category,
              requirement_ids: f?.requirement_ids || [],
              block_ids: f?.block_ids || [],
              interface_ids: f?.interface_ids || [],
              power_rail_ids: f?.power_rail_ids || [],
            }));
          }}
        >
          <option value="">Additional supporting function</option>
          {w.functions
            .filter((f) => f.origin !== 'MANUFACTURER_EVIDENCE')
            .map((f) => (
              <option key={f.id} value={f.id}>
                {f.id} · {f.name}
              </option>
            ))}
        </select>
      </label>
      <label>
        Exact selected component
        <select
          required
          value={v.selection_id}
          onChange={(e) => set('selection_id', e.target.value)}
        >
          <option value="">Select component</option>
          {w.selections
            .filter((s) => s.input.status === 'SELECTED' && !s.deleted)
            .map((s) => {
              const c = w.components.find((c) => c.id === s.input.component_id);
              return (
                <option key={s.id} value={s.id}>
                  {s.id} · {c?.manufacturer} {c?.manufacturer_part_number}
                </option>
              );
            })}
        </select>
      </label>
      {select('category', 'Category', [
        'POWER',
        'CLOCK',
        'RESET',
        'PROGRAMMING',
        'DEBUG',
        'INTERFACE',
        'RF',
        'ANTENNA',
        'PROTECTION',
        'ANALOG',
        'OTHER',
      ])}
      {select('classification', 'Dependency classification', [
        'MANDATORY_EXTERNAL',
        'CONDITIONALLY_MANDATORY',
        'RECOMMENDED',
        'OPTIONAL',
        'REFERENCE_DESIGN_ONLY',
        'UNKNOWN',
      ])}
      {select('applicability', 'Applicability', ['UNKNOWN', 'APPLICABLE', 'NOT_APPLICABLE'])}
      <label>
        Condition and applicability rationale
        <textarea required value={v.condition} onChange={(e) => set('condition', e.target.value)} />
      </label>
      {select('implementation_status', 'Implementation status', [
        'NOT_VERIFIED',
        'IMPLEMENTED',
        'PARTIALLY_IMPLEMENTED',
        'NOT_IMPLEMENTED',
        'NOT_APPLICABLE',
      ])}
      {select('implementation_type', 'Implementation type', [
        'UNKNOWN',
        'DEDICATED_COMPONENT',
        'MULTIPLE_COMPONENTS',
        'INTEGRATED_FUNCTION',
        'ARCHITECTURAL_FUNCTION',
        'EXTERNAL_SYSTEM',
        'NOT_IMPLEMENTED',
      ])}
      {refs(
        'implementation_selection_ids',
        'Existing implementation selections',
        w.selections
          .filter((s) => s.input.status === 'SELECTED' && !s.deleted)
          .map((s) => ({ id: s.id, name: s.id })),
      )}
      {refs(
        'evidence_ids',
        'Reviewed evidence',
        w.evidence
          .filter((e) => e.review_status === 'APPROVED')
          .map((e) => ({ id: e.id, name: `${e.id} · ${e.claim}` })),
      )}
      <label>
        Engineering rationale
        <textarea
          required
          maxLength={4000}
          value={v.rationale}
          onChange={(e) => set('rationale', e.target.value)}
        />
      </label>
      <button disabled={disabled || !v.evidence_ids.length}>Save Dependency Classification</button>
      {message && <p role="status">{message}</p>}
    </form>
  );
}
