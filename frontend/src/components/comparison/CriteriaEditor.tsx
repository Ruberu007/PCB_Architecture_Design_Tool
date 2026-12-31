import { plain } from '../../utils/format';
import { useState } from 'react';
import { Button } from '../common/Button';
import type { Criterion, ComparisonSession } from '../../types/comparison';
export function CriteriaEditor({
  comparison,
  busy,
  onSave,
}: {
  comparison: ComparisonSession;
  busy: boolean;
  onSave: (criteria: Criterion[]) => void;
}) {
  const [items, setItems] = useState(comparison.criteria);
  const total = items.filter((c) => c.enabled).reduce((sum, c) => sum + c.weight, 0);
  const valid =
    Number.isFinite(total) &&
    Math.abs(total - 100) < 0.000001 &&
    items.every((c) => Number.isFinite(c.weight) && c.weight >= 0 && c.weight <= 100) &&
    new Set(items.map((c) => c.id)).size === items.length;
  const change = (i: number, key: keyof Criterion, value: unknown) =>
    setItems(items.map((c, j) => (i === j ? { ...c, [key]: value } : c)));
  return (
    <form
      className="comparison-form"
      onSubmit={(e) => {
        e.preventDefault();
        if (valid) onSave(items);
      }}
    >
      <h3>Criteria and weights</h3>
      <p>
        Enabled weights total 100%. Unknown inputs remain unknown. Weight-only edits preserve
        ratings. Changed criterion definitions clear affected current ratings; frozen historical
        evaluations retain their inputs.
      </p>
      {items.map((c, i) => (
        <fieldset key={i}>
          <legend>
            {c.id} · {c.name}
          </legend>
          <label>
            Weight for {c.id} (%)
            <input
              type="number"
              min="0"
              max="100"
              step="any"
              value={c.weight}
              onChange={(e) => change(i, 'weight', Number(e.target.value))}
            />
          </label>
          <label>
            <input
              type="checkbox"
              checked={c.enabled}
              onChange={(e) => change(i, 'enabled', e.target.checked)}
            />
            Enabled
          </label>
          <details>
            <summary>Definition and normalization settings</summary>
            <label>
              Criterion ID
              <input required value={c.id} onChange={(e) => change(i, 'id', e.target.value)} />
            </label>
            <label>
              Criterion name
              <input required value={c.name} onChange={(e) => change(i, 'name', e.target.value)} />
            </label>
            <label>
              Criterion description
              <textarea
                value={c.description}
                onChange={(e) => change(i, 'description', e.target.value)}
              />
            </label>
            <label>
              Category
              <select value={c.category} onChange={(e) => change(i, 'category', e.target.value)}>
                {[
                  'REQUIREMENT_COVERAGE',
                  'POWER',
                  'MECHANICAL',
                  'COST',
                  'PROCESSING',
                  'INTERFACES',
                  'RF',
                  'SUPPLY_CHAIN',
                  'ENGINEERING_RISK',
                ].map((v) => (
                  <option value={v} key={v}>
                    {plain(v)}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Direction
              <select value={c.direction} onChange={(e) => change(i, 'direction', e.target.value)}>
                {['HIGHER_IS_BETTER', 'LOWER_IS_BETTER', 'TARGET_MATCH', 'QUALITATIVE'].map((v) => (
                  <option value={v} key={v}>
                    {plain(v)}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Evaluation method
              <select
                value={c.evaluation_method}
                onChange={(e) => change(i, 'evaluation_method', e.target.value)}
              >
                {['DETERMINISTIC', 'EVIDENCE_BASED', 'ENGINEER_RATED', 'AI_ASSISTED'].map((v) => (
                  <option value={v} key={v}>
                    {plain(v)}
                  </option>
                ))}
              </select>
            </label>
            <label>
              Normalization
              <select
                value={c.normalization}
                onChange={(e) => change(i, 'normalization', e.target.value)}
              >
                {['MIN_MAX', 'THRESHOLD_BASED', 'TARGET_BASED', 'ENGINEER_RATED'].map((v) => (
                  <option value={v} key={v}>
                    {plain(v)}
                  </option>
                ))}
              </select>
            </label>
            {(['minimum', 'maximum', 'target'] as const).map((k) => (
              <label key={k}>
                {k}
                <input
                  type="number"
                  step="any"
                  value={c[k] ?? ''}
                  onChange={(e) =>
                    change(i, k, e.target.value === '' ? null : Number(e.target.value))
                  }
                />
              </label>
            ))}
            <label>
              Unit
              <input
                value={c.unit || ''}
                onChange={(e) => change(i, 'unit', e.target.value || null)}
              />
            </label>
            <Button onClick={() => setItems(items.filter((_, j) => j !== i))}>Remove {c.id}</Button>
          </details>
        </fieldset>
      ))}
      <p role={valid ? 'status' : 'alert'}>
        Weight total: {total}% {!valid && '· Enabled weights must total 100%; IDs must be unique.'}
      </p>
      <Button
        disabled={busy || items.length >= 20}
        onClick={() =>
          setItems([
            ...items,
            {
              id: `CRITERION-${items.length + 1}`,
              name: 'New criterion',
              description: 'Engineer-defined preference',
              category: 'ENGINEERING_RISK',
              weight: 0,
              direction: 'HIGHER_IS_BETTER',
              evaluation_method: 'ENGINEER_RATED',
              enabled: true,
              normalization: 'ENGINEER_RATED',
              minimum: null,
              maximum: null,
              target: null,
              unit: null,
            },
          ])
        }
      >
        Add criterion
      </Button>
      <Button type="submit" disabled={!valid || busy}>
        Save criteria and weights
      </Button>
    </form>
  );
}
