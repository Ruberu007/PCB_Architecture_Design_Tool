import { plain } from '../../utils/format';
import { useState } from 'react';
import { Button } from '../common/Button';
import type { RiskInput } from '../../types/comparison';
export function RiskEditor({
  initial,
  busy,
  onSave,
}: {
  initial?: RiskInput;
  busy: boolean;
  onSave: (input: RiskInput) => void;
}) {
  const [input, setInput] = useState<RiskInput>(
    initial || {
      category: 'INTEGRATION',
      description: '',
      likelihood: null,
      impact: null,
      mitigation: '',
      evidence_ids: [],
    },
  );
  return (
    <form
      className="comparison-form"
      onSubmit={(e) => {
        e.preventDefault();
        onSave({ ...input, evidence_ids: input.evidence_ids.map((s) => s.trim()).filter(Boolean) });
      }}
    >
      <label>
        Risk category
        <select
          value={input.category}
          onChange={(e) =>
            setInput({ ...input, category: e.target.value as RiskInput['category'] })
          }
        >
          {[
            'ELECTRICAL',
            'POWER',
            'RF',
            'FIRMWARE',
            'MECHANICAL',
            'THERMAL',
            'REGULATORY',
            'SUPPLY_CHAIN',
            'MANUFACTURING',
            'INTEGRATION',
            'RELIABILITY',
            'OTHER',
          ].map((v) => (
            <option value={v} key={v}>
              {plain(v)}
            </option>
          ))}
        </select>
      </label>
      <label>
        Risk description
        <textarea
          required
          maxLength={2000}
          value={input.description}
          onChange={(e) => setInput({ ...input, description: e.target.value })}
        />
      </label>
      {(['likelihood', 'impact'] as const).map((k) => (
        <label key={k}>
          {k} (1–5 or unknown)
          <input
            type="number"
            min="1"
            max="5"
            value={input[k] ?? ''}
            onChange={(e) =>
              setInput({ ...input, [k]: e.target.value === '' ? null : Number(e.target.value) })
            }
          />
        </label>
      ))}
      <label>
        Mitigation
        <textarea
          value={input.mitigation}
          onChange={(e) => setInput({ ...input, mitigation: e.target.value })}
        />
      </label>
      <label>
        Supporting evidence IDs, comma separated
        <input
          value={input.evidence_ids.join(', ')}
          onChange={(e) =>
            setInput({
              ...input,
              evidence_ids: e.target.value.split(',').map((v) => v.trim()),
            })
          }
        />
      </label>
      <p>
        Rust calculates risk score and severity. Ratings are estimates, not failure probabilities.
        Editing requires a new review.
      </p>
      <Button type="submit" disabled={busy}>
        Save risk for review
      </Button>
    </form>
  );
}
