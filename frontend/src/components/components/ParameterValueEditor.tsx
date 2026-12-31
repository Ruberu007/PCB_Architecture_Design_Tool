import { plain } from '../../utils/format';
import type { ParameterValue } from '../../types/components';
export function ParameterValueEditor({
  value,
  onChange,
}: {
  value: ParameterValue;
  onChange: (v: ParameterValue) => void;
}) {
  const changeKind = (kind: string) => {
    const v: ParameterValue =
      kind === 'NUMERIC'
        ? { kind, minimum: null, typical: null, maximum: null }
        : kind === 'RANGE'
          ? { kind, minimum: null, maximum: null }
          : kind === 'BOOLEAN'
            ? { kind, value: false }
            : kind === 'ENUM' || kind === 'TEXT'
              ? { kind, value: '' }
              : kind === 'LIST'
                ? { kind, values: [] }
                : kind === 'DIMENSION'
                  ? { kind, values: [] }
                  : kind === 'CURVE'
                    ? { kind, points: [] }
                    : kind === 'TABLE'
                      ? { kind, columns: [], rows: [] }
                      : { kind: 'UNKNOWN' };
    onChange(v);
  };
  return (
    <fieldset className="power-fieldset">
      <legend>Typed parameter value</legend>
      <label>
        Value type
        <select value={value.kind} onChange={(e) => changeKind(e.target.value)}>
          {[
            'UNKNOWN',
            'NUMERIC',
            'RANGE',
            'BOOLEAN',
            'ENUM',
            'TEXT',
            'LIST',
            'DIMENSION',
            'CURVE',
            'TABLE',
          ].map((k) => (
            <option value={k} key={k}>
              {plain(k)}
            </option>
          ))}
        </select>
      </label>
      {value.kind === 'NUMERIC' &&
        (['minimum', 'typical', 'maximum'] as const).map((k) => (
          <label key={k}>
            {k}
            <input
              type="number"
              step="any"
              placeholder="Unknown"
              value={value[k] ?? ''}
              onChange={(e) =>
                onChange({ ...value, [k]: e.target.value === '' ? null : Number(e.target.value) })
              }
            />
          </label>
        ))}
      {value.kind === 'RANGE' &&
        (['minimum', 'maximum'] as const).map((k) => (
          <label key={k}>
            {k}
            <input
              required
              type="number"
              step="any"
              value={value[k] ?? ''}
              onChange={(e) =>
                onChange({ ...value, [k]: e.target.value === '' ? null : Number(e.target.value) })
              }
            />
          </label>
        ))}
      {value.kind === 'BOOLEAN' && (
        <label>
          <input
            type="checkbox"
            checked={value.value}
            onChange={(e) => onChange({ ...value, value: e.target.checked })}
          />
          True
        </label>
      )}
      {(value.kind === 'TEXT' || value.kind === 'ENUM') && (
        <label>
          Value
          <input
            required
            value={value.value}
            onChange={(e) => onChange({ ...value, value: e.target.value })}
          />
        </label>
      )}
      {value.kind === 'LIST' && (
        <label>
          Values (one per line)
          <textarea
            value={value.values.join('\n')}
            onChange={(e) =>
              onChange({ ...value, values: e.target.value.split('\n').filter(Boolean) })
            }
          />
        </label>
      )}
      {value.kind === 'DIMENSION' && (
        <label>
          Dimensions in axis order (comma separated)
          <input
            required
            defaultValue={value.values.join(',')}
            onChange={(e) => {
              const rows = parseCells(e.target.value);
              const valid = rows && rows.length === 1 && rows[0].length <= 3;
              e.target.setCustomValidity(valid ? '' : 'Enter one to three finite dimensions');
              if (valid) onChange({ ...value, values: rows[0] });
            }}
          />
        </label>
      )}
      {value.kind === 'CURVE' && (
        <label>
          Characterized points (one x,y pair per line)
          <textarea
            required
            defaultValue={value.points.map((p) => p.join(',')).join('\n')}
            onChange={(e) => {
              const rows = parseCells(e.target.value, 2);
              e.target.setCustomValidity(rows ? '' : 'Each point needs two finite numbers');
              if (rows) onChange({ ...value, points: rows });
            }}
          />
        </label>
      )}
      {value.kind === 'TABLE' && (
        <>
          <label>
            Column names (comma separated)
            <input
              required
              defaultValue={value.columns.join(',')}
              onChange={(e) => {
                const columns = e.target.value.split(',').map((s) => s.trim());
                const valid = columns.every(Boolean);
                e.target.setCustomValidity(valid ? '' : 'Give each column a name');
                if (valid) onChange({ ...value, columns });
              }}
            />
          </label>
          <label>
            Table rows (comma separated numbers, one row per line)
            <textarea
              required
              defaultValue={value.rows.map((r) => r.join(',')).join('\n')}
              onChange={(e) => {
                const rows = parseCells(e.target.value, value.columns.length);
                e.target.setCustomValidity(
                  rows ? '' : 'Each row needs one finite value per named column',
                );
                if (rows) onChange({ ...value, rows });
              }}
            />
          </label>
        </>
      )}
    </fieldset>
  );
}

function parseCells(text: string, columns?: number): number[][] | null {
  if (!text.trim()) return null;
  const rows = text.split('\n').map((s) => s.split(',').map((t) => t.trim()));
  if (
    rows.some(
      (row) =>
        !row.length ||
        (columns !== undefined && row.length !== columns) ||
        row.some((v) => !v || !Number.isFinite(Number(v))),
    )
  )
    return null;
  return rows.map((row) => row.map(Number));
}
