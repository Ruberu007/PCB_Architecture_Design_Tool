import { readable } from '../../utils/format';
import { useState } from 'react';
import { Button } from '../common/Button';
import {
  categories,
  blockRoles,
  necessities,
  integrations,
  dependencyTypes,
  interfaceTypes,
  directions,
  type BlockInput,
  type DependencyInput,
  type InterfaceInput,
  type FunctionalWorkspace,
} from '../../types/functional';
const words = readable;
export function Choice<T extends string>({
  label,
  value,
  options,
  onChange,
}: {
  label: string;
  value: T;
  options: readonly T[];
  onChange: (value: T) => void;
}) {
  return (
    <label>
      {label}
      <select value={value} onChange={(e) => onChange(e.target.value as T)}>
        {options.map((v) => (
          <option key={v} value={v}>
            {words(v)}
          </option>
        ))}
      </select>
    </label>
  );
}
export function Lines({
  label,
  value,
  onChange,
}: {
  label: string;
  value: string[];
  onChange: (v: string[]) => void;
}) {
  return (
    <label>
      {label}
      <textarea value={value.join('\n')} onChange={(e) => onChange(e.target.value.split('\n'))} />
    </label>
  );
}
export function EvidenceChecks({
  w,
  value,
  onChange,
}: {
  w: FunctionalWorkspace;
  value: string[];
  onChange: (value: string[]) => void;
}) {
  return (
    <fieldset>
      <legend>Current approved evidence</legend>
      {w.evidence.length === 0 ? (
        <p>No approved evidence available. Keep claims unverified.</p>
      ) : (
        w.evidence.map((e) => (
          <label className="checkbox-row" key={e.id}>
            <input
              type="checkbox"
              checked={value.includes(e.id)}
              onChange={(event) =>
                onChange(
                  event.target.checked ? [...value, e.id] : value.filter((id) => id !== e.id),
                )
              }
            />
            {e.id} · {e.claim}
          </label>
        ))
      )}
    </fieldset>
  );
}
export function BlockChoice({
  label,
  value,
  w,
  onChange,
  exclude,
}: {
  label: string;
  value: string;
  w: FunctionalWorkspace;
  onChange: (id: string) => void;
  exclude?: string;
}) {
  return (
    <label>
      {label}
      <select value={value} onChange={(e) => onChange(e.target.value)}>
        <option value="">Select block / none</option>
        {w.blocks
          .filter((b) => b.id !== exclude && !['REJECTED', 'SUPERSEDED'].includes(b.status))
          .map((b) => (
            <option key={b.id} value={b.id}>
              {b.id} · {b.name}
            </option>
          ))}
      </select>
    </label>
  );
}
const clean = (values: string[]) => values.map((v) => v.trim()).filter(Boolean);
export function BlockForm({
  initial,
  w,
  id,
  busy,
  onSave,
}: {
  initial: BlockInput;
  w: FunctionalWorkspace;
  id?: string;
  busy: boolean;
  onSave: (input: BlockInput) => void;
}) {
  const [input, set] = useState(initial);
  return (
    <form
      className="comparison-form"
      onSubmit={(e) => {
        e.preventDefault();
        onSave({
          ...input,
          assumptions: clean(input.assumptions),
          limitations: clean(input.limitations),
        });
      }}
    >
      <fieldset disabled={busy}>
        <label>
          Block name
          <input
            value={input.name}
            maxLength={160}
            required
            onChange={(e) => set({ ...input, name: e.target.value })}
          />
        </label>
        <label>
          Description
          <textarea
            value={input.description}
            required
            maxLength={3000}
            onChange={(e) => set({ ...input, description: e.target.value })}
          />
        </label>
        <label>
          Reason for this function
          <textarea
            value={input.reason}
            required
            maxLength={2000}
            onChange={(e) => set({ ...input, reason: e.target.value })}
          />
        </label>
        <Choice
          label="Category"
          value={input.category}
          options={categories}
          onChange={(category) => set({ ...input, category })}
        />
        <fieldset>
          <legend>Functional roles (one or more)</legend>
          {blockRoles.map((role) => (
            <label className="checkbox-row" key={role}>
              <input
                type="checkbox"
                checked={input.roles.includes(role)}
                onChange={(e) =>
                  set({
                    ...input,
                    roles: e.target.checked
                      ? [...input.roles, role]
                      : input.roles.filter((r) => r !== role),
                  })
                }
              />
              {words(role)}
            </label>
          ))}
        </fieldset>
        <Choice
          label="Necessity"
          value={input.necessity}
          options={necessities}
          onChange={(necessity) => set({ ...input, necessity })}
        />
        <Choice
          label="Integration representation"
          value={input.integration}
          options={integrations}
          onChange={(integration) =>
            set({
              ...input,
              integration,
              integrated_into: integration === 'INTEGRATED' ? input.integrated_into : null,
            })
          }
        />
        {input.integration === 'INTEGRATED' && (
          <BlockChoice
            label="Integrated into"
            value={input.integrated_into || ''}
            exclude={id}
            w={w}
            onChange={(v) => set({ ...input, integrated_into: v || null })}
          />
        )}
        <BlockChoice
          label="Parent block"
          value={input.parent_block_id || ''}
          exclude={id}
          w={w}
          onChange={(v) => set({ ...input, parent_block_id: v || null })}
        />
        <fieldset>
          <legend>Approved requirement allocations</legend>
          {w.approved_requirements.map((r) => (
            <label className="checkbox-row" key={r.id}>
              <input
                type="checkbox"
                checked={input.requirement_ids.includes(r.id)}
                onChange={(e) =>
                  set({
                    ...input,
                    requirement_ids: e.target.checked
                      ? [...input.requirement_ids, r.id]
                      : input.requirement_ids.filter((id) => id !== r.id),
                  })
                }
              />
              {r.id} · {r.content.title}
            </label>
          ))}
        </fieldset>
        <fieldset>
          <legend>Selected architecture capabilities</legend>
          {w.selection?.baseline.capabilities.map((c) => (
            <label className="checkbox-row" key={c.id}>
              <input
                type="checkbox"
                checked={input.capability_ids.includes(c.id)}
                onChange={(e) =>
                  set({
                    ...input,
                    capability_ids: e.target.checked
                      ? [...input.capability_ids, c.id]
                      : input.capability_ids.filter((id) => id !== c.id),
                  })
                }
              />
              {c.id} · {c.name}
            </label>
          ))}
        </fieldset>
        <EvidenceChecks
          w={w}
          value={input.evidence_ids}
          onChange={(evidence_ids) => set({ ...input, evidence_ids })}
        />
        <Lines
          label="Assumptions (one per line)"
          value={input.assumptions}
          onChange={(assumptions) => set({ ...input, assumptions })}
        />
        <Lines
          label="Limitations (one per line)"
          value={input.limitations}
          onChange={(limitations) => set({ ...input, limitations })}
        />
        <p>
          A functional block is not a physical part. Saving resets review to draft and retains
          original provenance. Approving a block also reviews its listed requirement allocations.
        </p>
        <Button type="submit" disabled={!input.roles.length || busy} variant="primary">
          Save functional block
        </Button>
      </fieldset>
    </form>
  );
}
export function DependencyForm({
  initial,
  w,
  busy,
  onSave,
}: {
  initial: DependencyInput;
  w: FunctionalWorkspace;
  busy: boolean;
  onSave: (i: DependencyInput) => void;
}) {
  const [input, set] = useState(initial);
  return (
    <form
      className="comparison-form"
      onSubmit={(e) => {
        e.preventDefault();
        onSave(input);
      }}
    >
      <fieldset disabled={busy}>
        <BlockChoice
          label="Dependency source"
          value={input.source_block_id}
          w={w}
          onChange={(source_block_id) => set({ ...input, source_block_id })}
        />
        <BlockChoice
          label="Dependency target"
          value={input.target_block_id}
          w={w}
          onChange={(target_block_id) => set({ ...input, target_block_id })}
        />
        <Choice
          label="Dependency type"
          value={input.dependency_type}
          options={dependencyTypes}
          onChange={(dependency_type) => set({ ...input, dependency_type })}
        />
        <Choice
          label="Dependency necessity"
          value={input.necessity}
          options={necessities}
          onChange={(necessity) => set({ ...input, necessity })}
        />
        <label>
          Dependency reason
          <textarea
            value={input.reason}
            required
            onChange={(e) => set({ ...input, reason: e.target.value })}
          />
        </label>
        <EvidenceChecks
          w={w}
          value={input.evidence_ids}
          onChange={(evidence_ids) => set({ ...input, evidence_ids })}
        />
        <p>
          A logical dependency does not imply an electrical connection. Bidirectional communication
          is permitted.
        </p>
        <Button type="submit" variant="primary">
          Save dependency
        </Button>
      </fieldset>
    </form>
  );
}
export function InterfaceForm({
  initial,
  w,
  busy,
  onSave,
}: {
  initial: InterfaceInput;
  w: FunctionalWorkspace;
  busy: boolean;
  onSave: (i: InterfaceInput) => void;
}) {
  const [input, set] = useState(initial);
  return (
    <form
      className="comparison-form"
      onSubmit={(e) => {
        e.preventDefault();
        onSave({ ...input, assumptions: clean(input.assumptions) });
      }}
    >
      <fieldset disabled={busy}>
        <BlockChoice
          label="Interface source"
          value={input.source_block_id}
          w={w}
          onChange={(source_block_id) => set({ ...input, source_block_id })}
        />
        <BlockChoice
          label="Interface target"
          value={input.target_block_id}
          w={w}
          onChange={(target_block_id) => set({ ...input, target_block_id })}
        />
        <Choice
          label="Interface type"
          value={input.interface_type}
          options={interfaceTypes}
          onChange={(interface_type) => set({ ...input, interface_type })}
        />
        <Choice
          label="Data or power direction (relative to source)"
          value={input.direction}
          options={directions}
          onChange={(direction) => set({ ...input, direction })}
        />
        <label>
          Interface description
          <textarea
            value={input.description}
            required
            onChange={(e) => set({ ...input, description: e.target.value })}
          />
        </label>
        <fieldset>
          <legend>Unverified engineering parameters</legend>
          {input.parameters.map((p, index) => (
            <div className="research-card" key={index}>
              <label>
                Parameter name
                <input
                  value={p.name}
                  required
                  onChange={(e) =>
                    set({
                      ...input,
                      parameters: input.parameters.map((v, n) =>
                        n === index ? { ...v, name: e.target.value } : v,
                      ),
                    })
                  }
                />
              </label>
              <label>
                Value (empty means UNKNOWN)
                <input
                  value={p.value || ''}
                  onChange={(e) =>
                    set({
                      ...input,
                      parameters: input.parameters.map((v, n) =>
                        n === index ? { ...v, value: e.target.value || null } : v,
                      ),
                    })
                  }
                />
              </label>
              <label>
                Unit
                <input
                  value={p.unit || ''}
                  onChange={(e) =>
                    set({
                      ...input,
                      parameters: input.parameters.map((v, n) =>
                        n === index ? { ...v, unit: e.target.value || null } : v,
                      ),
                    })
                  }
                />
              </label>
              <EvidenceChecks
                w={w}
                value={p.evidence_ids}
                onChange={(evidence_ids) =>
                  set({
                    ...input,
                    parameters: input.parameters.map((v, n) =>
                      n === index ? { ...v, evidence_ids } : v,
                    ),
                  })
                }
              />
              <Button
                onClick={() =>
                  set({ ...input, parameters: input.parameters.filter((_, n) => n !== index) })
                }
              >
                Remove parameter {index + 1}
              </Button>
            </div>
          ))}
          <Button
            onClick={() =>
              set({
                ...input,
                parameters: [
                  ...input.parameters,
                  { name: '', value: null, unit: null, evidence_ids: [] },
                ],
              })
            }
          >
            Add unknown parameter
          </Button>
        </fieldset>
        <EvidenceChecks
          w={w}
          value={input.evidence_ids}
          onChange={(evidence_ids) => set({ ...input, evidence_ids })}
        />
        <Lines
          label="Interface assumptions"
          value={input.assumptions}
          onChange={(assumptions) => set({ ...input, assumptions })}
        />
        <p>
          Engineer-entered values are declarations, not verified measurements. Link actual evidence
          where available. No electrical compatibility calculations run here.
        </p>
        <Button type="submit" variant="primary">
          Save interface
        </Button>
      </fieldset>
    </form>
  );
}
