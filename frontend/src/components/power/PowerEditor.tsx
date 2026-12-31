import { plain, readable } from '../../utils/format';
import type { Json, Schema, PowerWorkspace } from '../../types/power';
const human = readable;
/** "input_node_id" becomes "Input node". The full path stays as the accessible name. */
const titleOf = (key: string) => {
  const text = human(key.replace(/_ids?$/, ''));
  return /^\d+$/.test(text)
    ? `Item ${Number(text) + 1}`
    : text.charAt(0).toUpperCase() + text.slice(1);
};
const lowToHigh = ['minimum', 'nominal', 'typical', 'maximum', 'peak'];
/** Name first, then what it is, its connections, its values, and notes last. */
function rank(key: string, schema: Schema) {
  if (key === 'name') return 0;
  if (/type$/.test(key)) return 1;
  if (key === 'description') return 2;
  if (/_id$/.test(key)) return 3;
  if (lowToHigh.includes(key)) return 10 + lowToHigh.indexOf(key);
  if (key === 'assumptions') return 41;
  if (key === 'evidence_ids') return 40;
  if (schema.type === 'array') return 30;
  if (/voltage$/.test(key)) return 19;
  return schema.type === 'object' ? 20 : 5;
}
const ordered = (schema: Schema) =>
  Object.entries(schema.properties || {}).sort(([a, x], [b, y]) => rank(a, x) - rank(b, y));
const isQuantity = (schema: Schema) =>
  !!(schema.properties?.value && schema.properties.unit && schema.properties.origin);
/** Text the backend refuses when it is empty. The links it needs are the non-null "_id" fields. */
const requiredText = new Set(['name', 'condition', 'concurrency_reason']);
const NO_VALUE = 'UNKNOWN; engineer input required';
function defaultValue(s: Schema, key = ''): Json {
  if (s.anyOf) {
    if (s.anyOf.some((x) => x.type === 'null')) return null;
    return defaultValue(s.anyOf[0], key);
  }
  if (s.enum) return s.enum[0];
  if (s.type === 'object') {
    const value = Object.fromEntries(
      Object.entries(s.properties || {}).map(([k, x]) => [k, defaultValue(x, k)]),
    );
    if ('value' in value && 'unit' in value) {
      value.unit = key === 'efficiency' ? 'ratio' : key === 'current' ? 'A' : String(value.unit);
      value.origin = 'ENGINEER_ENTERED';
    }
    return value;
  }
  if (s.type === 'array') return [];
  if (s.type === 'number') return 0;
  if (s.type === 'boolean') return false;
  return '';
}
export function PowerEditor({
  schema,
  value,
  onChange,
  path = '',
  optional = false,
  workspace: w,
}: {
  schema: Schema;
  value: Json;
  onChange: (v: Json) => void;
  path?: string;
  optional?: boolean;
  workspace: PowerWorkspace;
}) {
  const key = path.split('.').at(-1) || '';
  const label = human(path) || 'Power input';
  const title = titleOf(key);
  if (schema.anyOf) {
    const nullable = schema.anyOf.some((x) => x.type === 'null');
    const actual = schema.anyOf.find((x) => x.type !== 'null')!;
    if (nullable && actual.type === 'number')
      return (
        <label>
          {title}
          <input
            aria-label={label}
            type="number"
            step="any"
            placeholder="Unknown"
            value={value === null ? '' : String(value)}
            onChange={(e) => onChange(e.target.value === '' ? null : Number(e.target.value))}
          />
        </label>
      );
    return (
      <PowerEditor
        schema={actual}
        value={value === null ? '' : value}
        onChange={(v) => onChange(v === '' && nullable ? null : v)}
        path={path}
        optional={nullable}
        workspace={w}
      />
    );
  }
  if (schema.type === 'object' && isQuantity(schema)) {
    const v = (value || {}) as Record<string, Json>;
    const { value: amount, unit, ...source } = schema.properties!;
    const field = (k: string, s: Schema) => (
      <PowerEditor
        key={k}
        schema={s}
        value={v[k] ?? defaultValue(s)}
        onChange={(x) => onChange({ ...v, [k]: x })}
        path={path ? `${path}.${k}` : k}
        workspace={w}
      />
    );
    return (
      <div className="quantity" role="group" aria-label={title}>
        <strong>{title}</strong>
        <div className="quantity-row">
          <PowerEditor
            schema={amount}
            value={v.value ?? defaultValue(amount)}
            onChange={(x) => {
              // The stored note must agree with the value: a typed number is no longer unknown.
              const note = String(v.rationale ?? '');
              const rationale =
                x === null ? NO_VALUE : note.startsWith('UNKNOWN') ? 'Entered by engineer' : note;
              onChange({ ...v, value: x, rationale });
            }}
            path={path ? `${path}.value` : 'value'}
            workspace={w}
          />
          {field('unit', unit)}
        </div>
        <details>
          <summary>Where does this value come from?</summary>
          {ordered({ ...schema, properties: source }).map(([k, s]) => field(k, s))}
        </details>
      </div>
    );
  }
  if (schema.type === 'object') {
    const v = (value || {}) as Record<string, Json>;
    return (
      <fieldset className="power-fieldset">
        {path && <legend>{title}</legend>}
        {ordered(schema).map(([k, s]) => (
          <PowerEditor
            key={k}
            schema={s}
            value={v[k] ?? defaultValue(s)}
            onChange={(x) => onChange({ ...v, [k]: x })}
            path={path ? `${path}.${k}` : k}
            workspace={w}
          />
        ))}
      </fieldset>
    );
  }
  if (schema.type === 'array') {
    const v = Array.isArray(value) ? value : [];
    if (schema.items?.type === 'string') {
      const kinds: Record<string, string[]> = {
        active_stage_ids: ['STAGE'],
        active_path_ids: ['PATH'],
        evidence_ids: [],
      };
      const choices =
        key === 'evidence_ids'
          ? w.functional.evidence.map((e) => ({ id: e.id, name: e.id }))
          : w.records
              .filter(
                (r) =>
                  !['REJECTED', 'SUPERSEDED'].includes(r.status) &&
                  (!kinds[key] || kinds[key].includes(r.entity.kind)),
              )
              .map((r) => ({ id: r.id, name: String(r.entity.input.name) }));
      if (key === 'evidence_ids' && !choices.length && !v.length) return null;
      if (key.endsWith('_ids'))
        return (
          <fieldset className="power-fieldset">
            <legend>{title}</legend>
            {choices.map((c) => (
              <label key={c.id}>
                <input
                  type="checkbox"
                  checked={v.includes(c.id)}
                  onChange={(e) =>
                    onChange(e.target.checked ? [...v, c.id] : v.filter((x) => x !== c.id))
                  }
                />
                {c.id} · {c.name}
              </label>
            ))}
          </fieldset>
        );
      return (
        <label>
          {title} (one per line)
          <textarea
            aria-label={label}
            value={v.join('\n')}
            onChange={(e) => onChange(e.target.value.split('\n').filter(Boolean))}
          />
        </label>
      );
    }
    return (
      <fieldset className="power-fieldset">
        <legend>{title}</legend>
        {v.map((x, i) => (
          <div key={i}>
            <PowerEditor
              schema={schema.items!}
              value={x}
              onChange={(n) => onChange(v.map((a, j) => (j === i ? n : a)))}
              path={`${path}.${i}`}
              workspace={w}
            />
            <button type="button" onClick={() => onChange(v.filter((_, j) => j !== i))}>
              Remove {title.toLowerCase()} {i + 1}
            </button>
          </div>
        ))}
        <button type="button" onClick={() => onChange([...v, defaultValue(schema.items!)])}>
          Add {title.toLowerCase()}
        </button>
      </fieldset>
    );
  }
  if (schema.enum)
    return (
      <label>
        {title}
        <select aria-label={label} value={String(value)} onChange={(e) => onChange(e.target.value)}>
          {schema.enum.map((x) => (
            <option value={x} key={x}>
              {/^[A-Z]{4,}$/.test(x) ? x.charAt(0) + x.slice(1).toLowerCase() : plain(x)}
            </option>
          ))}
        </select>
      </label>
    );
  if (schema.type === 'boolean')
    return (
      <label>
        <input
          type="checkbox"
          aria-label={label}
          checked={Boolean(value)}
          onChange={(e) => onChange(e.target.checked)}
        />
        {title}
      </label>
    );
  if (key.endsWith('_id')) {
    const kinds: Record<string, string[]> = {
      input_node_id: ['SOURCE', 'RAIL'],
      output_rail_id: ['RAIL'],
      rail_id: ['RAIL'],
      predecessor_rail_id: ['RAIL'],
      successor_rail_id: ['RAIL'],
      source_id: ['SOURCE'],
      input_source_id: ['SOURCE'],
      battery_id: ['BATTERY'],
      stage_id: ['STAGE'],
      load_id: ['LOAD'],
      mode_id: ['MODE'],
    };
    const choices = key.includes('block_id')
      ? w.functional.baselines
          .find((b) => b.status === 'CURRENT')
          ?.blocks.map((b) => ({ id: b.id, name: b.name })) || []
      : key === 'runtime_requirement_id'
        ? w.functional.approved_requirements.map((r) => ({ id: r.id, name: r.content.title }))
        : w.records
            .filter((r) => kinds[key]?.includes(r.entity.kind) && r.status !== 'REJECTED')
            .map((r) => ({ id: r.id, name: String(r.entity.input.name) }));
    return (
      <label>
        {optional ? title : `${title} (required)`}
        <select
          aria-label={label}
          required={!optional}
          value={String(value || '')}
          onChange={(e) => onChange(e.target.value)}
        >
          <option value="">Unknown / select</option>
          {choices.map((c) => (
            <option key={c.id} value={c.id}>
              {c.id} · {c.name}
            </option>
          ))}
        </select>
      </label>
    );
  }
  const required = requiredText.has(key) && !optional;
  return (
    <label>
      {required ? `${title} (required)` : title}
      <input
        aria-label={label}
        required={required}
        type={schema.type === 'number' ? 'number' : 'text'}
        step="any"
        value={String(value ?? '')}
        onChange={(e) =>
          onChange(schema.type === 'number' ? Number(e.target.value) : e.target.value)
        }
      />
    </label>
  );
}
