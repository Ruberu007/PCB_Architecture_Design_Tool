import { plain } from '../../utils/format';
import { useState } from 'react';
import { Button } from '../common/Button';
import {
  capabilityKinds,
  type ArchitectureInput,
  type CapabilityInput,
} from '../../types/comparison';
import type { ProjectRequirement } from '../../types/requirements';
import type { ResearchEvidence, ResearchArchitecture } from '../../types/research';
const lines = (s: string) => s.split('\n');
const clean = (v: string[]) => v.map((s) => s.trim()).filter(Boolean);
export function ArchitectureEditor({
  initial,
  requirements,
  evidence,
  references,
  busy,
  onSave,
}: {
  initial?: ArchitectureInput;
  requirements: ProjectRequirement[];
  evidence: ResearchEvidence[];
  references: ResearchArchitecture[];
  busy: boolean;
  onSave: (input: ArchitectureInput) => void;
}) {
  const [input, setInput] = useState<ArchitectureInput>(
    initial || {
      name: '',
      description: '',
      architecture_type: 'ENGINEER_DEFINED',
      reference_ids: [],
      capabilities: [],
      assumptions: [],
      limitations: [],
    },
  );
  const change = (field: keyof ArchitectureInput, value: unknown) =>
    setInput({ ...input, [field]: value });
  const cap = (index: number, value: Partial<CapabilityInput>) =>
    change(
      'capabilities',
      input.capabilities.map((c, i) => (i === index ? { ...c, ...value } : c)),
    );
  return (
    <form
      className="comparison-form"
      onSubmit={(e) => {
        e.preventDefault();
        onSave({
          ...input,
          assumptions: clean(input.assumptions),
          limitations: clean(input.limitations),
          capabilities: input.capabilities.map((c) => ({
            ...c,
            assumptions: clean(c.assumptions),
            limitations: clean(c.limitations),
          })),
        });
      }}
    >
      <label>
        Name
        <input
          required
          maxLength={160}
          value={input.name}
          onChange={(e) => change('name', e.target.value)}
        />
      </label>
      <label>
        Description
        <textarea
          required
          maxLength={4000}
          value={input.description}
          onChange={(e) => change('description', e.target.value)}
        />
      </label>
      <label>
        Architecture type
        <select
          value={input.architecture_type}
          onChange={(e) => change('architecture_type', e.target.value)}
        >
          {[
            'ENGINEER_DEFINED',
            'CUSTOM_PROPOSED',
            'MANUFACTURER_REFERENCE',
            'COMPOSITE_REFERENCE',
          ].map((v) => (
            <option value={v} key={v}>
              {plain(v)}
            </option>
          ))}
        </select>
      </label>
      <fieldset>
        <legend>Contributing approved references</legend>
        {references
          .filter((a) => a.status === 'ENGINEER_APPROVED')
          .map((a) => (
            <label key={a.id}>
              <input
                type="checkbox"
                checked={input.reference_ids.includes(a.id)}
                onChange={(e) =>
                  change(
                    'reference_ids',
                    e.target.checked
                      ? [...input.reference_ids, a.id]
                      : input.reference_ids.filter((id) => id !== a.id),
                  )
                }
              />
              {a.id} · {a.name}
            </label>
          ))}
      </fieldset>
      {input.reference_ids.some(
        (id) => !references.some((a) => a.id === id && a.status === 'ENGINEER_APPROVED'),
      ) && (
        <Button
          onClick={() =>
            change(
              'reference_ids',
              input.reference_ids.filter((id) =>
                references.some((a) => a.id === id && a.status === 'ENGINEER_APPROVED'),
              ),
            )
          }
        >
          Remove stale reference links before saving
        </Button>
      )}
      <h3>Functional capabilities</h3>
      {input.capabilities.map((c, i) => (
        <fieldset key={i}>
          <legend>Capability {i + 1}</legend>
          <label>
            Kind
            <select
              value={c.kind}
              onChange={(e) => cap(i, { kind: e.target.value as CapabilityInput['kind'] })}
            >
              {capabilityKinds.map((k) => (
                <option value={k} key={k}>
                  {plain(k)}
                </option>
              ))}
            </select>
          </label>
          <label>
            Capability name
            <input required value={c.name} onChange={(e) => cap(i, { name: e.target.value })} />
          </label>
          <label>
            Capability description
            <textarea
              required
              value={c.description}
              onChange={(e) => cap(i, { description: e.target.value })}
            />
          </label>
          <div className="research-selection">
            {requirements.map((r) => (
              <label key={r.id}>
                <input
                  type="checkbox"
                  checked={c.requirement_ids.includes(r.id)}
                  onChange={(e) =>
                    cap(i, {
                      requirement_ids: e.target.checked
                        ? [...c.requirement_ids, r.id]
                        : c.requirement_ids.filter((id) => id !== r.id),
                    })
                  }
                />
                {r.id} · {r.content.title}
              </label>
            ))}
          </div>
          <div className="research-selection">
            {evidence
              .filter(
                (e) =>
                  e.review_status === 'APPROVED' &&
                  e.requirement_links.some((l) => c.requirement_ids.includes(l.requirement_id)),
              )
              .map((v) => (
                <label key={v.id}>
                  <input
                    type="checkbox"
                    checked={c.evidence_ids.includes(v.id)}
                    onChange={(e) =>
                      cap(i, {
                        evidence_ids: e.target.checked
                          ? [...c.evidence_ids, v.id]
                          : c.evidence_ids.filter((id) => id !== v.id),
                      })
                    }
                  />
                  {v.id} · {v.claim}
                </label>
              ))}
          </div>
          <label>
            Capability assumptions
            <textarea
              value={c.assumptions.join('\n')}
              onChange={(e) => cap(i, { assumptions: lines(e.target.value) })}
            />
          </label>
          <label>
            Capability limitations
            <textarea
              value={c.limitations.join('\n')}
              onChange={(e) => cap(i, { limitations: lines(e.target.value) })}
            />
          </label>
          <Button
            onClick={() =>
              change(
                'capabilities',
                input.capabilities.filter((_, j) => j !== i),
              )
            }
          >
            Remove capability {i + 1}
          </Button>
        </fieldset>
      ))}
      <Button
        disabled={input.capabilities.length >= 32}
        onClick={() =>
          change('capabilities', [
            ...input.capabilities,
            {
              kind: 'OTHER',
              name: '',
              description: '',
              requirement_ids: [],
              evidence_ids: [],
              assumptions: [],
              limitations: [],
            },
          ])
        }
      >
        Add capability
      </Button>
      <label>
        Planning assumptions, one per line
        <textarea
          value={input.assumptions.join('\n')}
          onChange={(e) => change('assumptions', lines(e.target.value))}
        />
      </label>
      <label>
        Known limitations, one per line
        <textarea
          value={input.limitations.join('\n')}
          onChange={(e) => change('limitations', lines(e.target.value))}
        />
      </label>
      <p>
        Capabilities and accepted assumptions remain technically unverified. No component choices or
        detailed block design are created.
      </p>
      <Button type="submit" variant="primary" disabled={busy}>
        Save architecture
      </Button>
    </form>
  );
}
