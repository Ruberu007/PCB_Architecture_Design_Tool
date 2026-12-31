import { plain, readable } from '../../utils/format';
import { useEffect, useState } from 'react';
import { componentsApi } from '../../api/components';
import type {
  ComponentsWorkspace,
  ComponentParameter,
  ParameterInput,
  Conditions,
} from '../../types/components';
import { emptyConditions, units } from '../../types/components';
import type { Locator } from '../../types/research';
import { Button } from '../common/Button';
import { ParameterValueEditor } from './ParameterValueEditor';
export function ConditionsEditor({
  value,
  onChange,
}: {
  value: Conditions;
  onChange: (v: Conditions) => void;
}) {
  return (
    <fieldset className="power-fieldset">
      <legend>Operating conditions</legend>
      <label>
        Specification basis
        <select value={value.basis} onChange={(e) => onChange({ ...value, basis: e.target.value })}>
          {[
            'OTHER',
            'RECOMMENDED_OPERATING',
            'ABSOLUTE_MAXIMUM',
            'TYPICAL_CHARACTERISTIC',
            'GUARANTEED_LIMIT',
          ].map((v) => (
            <option value={v} key={v}>
              {plain(v)}
            </option>
          ))}
        </select>
      </label>
      <label>
        Operating mode
        <input
          value={value.operating_mode || ''}
          onChange={(e) => onChange({ ...value, operating_mode: e.target.value || null })}
        />
      </label>
      <label>
        Supply domain / exact pin group
        <input
          value={value.supply_domain || ''}
          onChange={(e) => onChange({ ...value, supply_domain: e.target.value || null })}
        />
      </label>
      <label>
        Sampling basis
        <select
          value={value.sampling}
          onChange={(e) => onChange({ ...value, sampling: e.target.value })}
        >
          {['UNSPECIFIED', 'PER_CHANNEL', 'AGGREGATE', 'SIMULTANEOUS', 'MULTIPLEXED'].map((v) => (
            <option value={v} key={v}>
              {plain(v)}
            </option>
          ))}
        </select>
      </label>
      {(['temperature', 'supply_voltage'] as const).map((k) => (
        <label key={k}>
          {readable(k)} condition (minimum,maximum; blank = unknown)
          <input
            defaultValue={value[k]?.join(',') || ''}
            onChange={(e) => {
              const values = e.target.value.split(',').map(Number);
              const valid =
                !e.target.value ||
                (values.length === 2 &&
                  values.every(Number.isFinite) &&
                  e.target.value.split(',').every((v) => v.trim()) &&
                  values[0] <= values[1]);
              e.target.setCustomValidity(
                valid ? '' : 'Enter two finite ordered values separated by a comma',
              );
              if (valid)
                onChange({ ...value, [k]: e.target.value ? (values as [number, number]) : null });
            }}
          />
        </label>
      ))}
      <label>
        Condition notes
        <textarea
          value={value.notes}
          onChange={(e) => onChange({ ...value, notes: e.target.value })}
        />
      </label>
    </fieldset>
  );
}
const emptyLocator: Locator = {
  page: null,
  section: null,
  heading: null,
  table: null,
  figure: null,
  anchor: null,
  paragraph: null,
};
export function ParameterForm({
  projectId,
  componentId,
  workspace: w,
  existing,
  busy,
  onSave,
}: {
  projectId: string;
  componentId: string;
  workspace: ComponentsWorkspace;
  existing?: ComponentParameter;
  busy: boolean;
  onSave: (input: ParameterInput) => void;
}) {
  const component = w.components.find((c) => c.id === componentId)!;
  const sources = w.sources.filter((s) => component.source_ids.includes(s.id));
  const [input, setInput] = useState<ParameterInput>(
    existing
      ? {
          parameter: existing.parameter,
          value: existing.value,
          unit: existing.unit,
          conditions: existing.conditions,
          source_id: existing.source_id,
          chunk_index: existing.chunk_index,
          excerpt: existing.excerpt,
          locator: existing.locator,
          rationale: existing.rationale,
        }
      : {
          parameter: 'SUPPLY_VOLTAGE',
          value: { kind: 'UNKNOWN' },
          unit: 'V',
          conditions: { ...emptyConditions },
          source_id: sources[0]?.id || '',
          chunk_index: 0,
          excerpt: '',
          locator: emptyLocator,
          rationale: '',
        },
  );
  const [chunks, setChunks] = useState<{ index: number; text: string; locator: Locator }[]>([]);
  const [error, setError] = useState('');
  useEffect(() => {
    if (!input.source_id) return;
    let active = true;
    void componentsApi
      .chunks(projectId, input.source_id)
      .then((rows) => {
        if (active) {
          setChunks(rows);
          setError('');
        }
      })
      .catch((e) => {
        if (active) setError(e instanceof Error ? e.message : 'Could not load document');
      });
    return () => {
      active = false;
    };
  }, [projectId, input.source_id]);
  return (
    <form
      className="comparison-form"
      onSubmit={(e) => {
        e.preventDefault();
        const chunk = chunks.find((c) => c.index === input.chunk_index);
        if (chunk) onSave({ ...input, locator: chunk.locator });
      }}
    >
      {error && <p role="alert">{error}</p>}
      <label>
        Parameter key
        <input
          required
          value={input.parameter}
          onChange={(e) => setInput({ ...input, parameter: e.target.value })}
          list="component-parameter-keys"
        />
      </label>
      <datalist id="component-parameter-keys">
        {[
          'SUPPLY_VOLTAGE',
          'CURRENT_TYPICAL',
          'CURRENT_MAXIMUM',
          'CURRENT_PEAK',
          'QUIESCENT_CURRENT',
          'INTERFACES',
          'OPERATING_TEMPERATURE',
          'PACKAGE_DIMENSIONS',
          'PACKAGE_TYPE',
          'ADC_RESOLUTION',
          'ADC_SAMPLE_RATE',
          'ADC_CHANNELS',
          'ADC_SAMPLING_ARCHITECTURE',
          'VIF_MIN',
          'VIH_MIN',
          'VIL_MAX',
          'VOH_MIN',
          'VOL_MAX',
          'IO_VOLTAGE',
          'RF_FREQUENCY',
          'CELLULAR_BANDS',
          'LTE_CATEGORY',
          'GNSS_CONSTELLATIONS',
          'CLOCK_FREQUENCY',
          'RAM',
          'FLASH',
          'BATTERY_CHEMISTRY',
          'CHARGE_CURRENT',
          'LIFECYCLE',
        ].map((v) => (
          <option key={v} value={v} />
        ))}
      </datalist>
      <ParameterValueEditor
        value={input.value}
        onChange={(value) => setInput({ ...input, value })}
      />
      <label>
        Unit
        <select value={input.unit} onChange={(e) => setInput({ ...input, unit: e.target.value })}>
          {units.map((u) => (
            <option value={u} key={u}>
              {plain(u)}
            </option>
          ))}
        </select>
      </label>
      <ConditionsEditor
        value={input.conditions}
        onChange={(conditions) => setInput({ ...input, conditions })}
      />
      <label>
        Fetched source
        <select
          value={input.source_id}
          onChange={(e) =>
            setInput({ ...input, source_id: e.target.value, chunk_index: 0, excerpt: '' })
          }
        >
          {sources.map((s) => (
            <option key={s.id} value={s.id}>
              {s.id} · {s.title}
            </option>
          ))}
        </select>
      </label>
      <label>
        Document section
        <select
          value={input.chunk_index}
          onChange={(e) => {
            const chunk = chunks.find((c) => c.index === Number(e.target.value));
            if (chunk)
              setInput({ ...input, chunk_index: chunk.index, locator: chunk.locator, excerpt: '' });
          }}
        >
          {chunks.map((c) => (
            <option key={c.index} value={c.index}>
              Chunk {c.index} · page {c.locator.page ?? 'unknown'} ·{' '}
              {c.locator.heading || c.locator.section || 'Text'}
            </option>
          ))}
        </select>
      </label>
      <details>
        <summary>Original parsed section</summary>
        <pre>
          {chunks.find((c) => c.index === input.chunk_index)?.text ||
            'No fetched document text available'}
        </pre>
      </details>
      <label>
        Exact evidence excerpt
        <textarea
          required
          maxLength={4000}
          value={input.excerpt}
          onChange={(e) => setInput({ ...input, excerpt: e.target.value })}
        />
      </label>
      <label>
        Extraction / correction rationale
        <textarea
          required
          maxLength={2000}
          value={input.rationale}
          onChange={(e) => setInput({ ...input, rationale: e.target.value })}
        />
      </label>
      <p>
        Grounding validates the chosen document and quotation. Saving keeps this parameter
        PENDING_REVIEW. Absolute maximum ratings never establish normal operating compatibility.
      </p>
      <Button type="submit" disabled={busy || !chunks.length}>
        Save grounded parameter
      </Button>
    </form>
  );
}
