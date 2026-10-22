import type { FormEvent } from 'react';
import type { EngineeringRequirement, Priority, RequirementStatus } from '../../types/domain';
import { DetailPanel } from '../common/DetailPanel';
import { Button } from '../common/Button';

export function RequirementEditor({
  editing,
  setEditing,
  save,
  categories,
  priorities,
  statuses,
}: {
  editing: EngineeringRequirement | null;
  setEditing: (value: EngineeringRequirement | null) => void;
  save: (event: FormEvent) => void;
  categories: string[];
  priorities: Priority[];
  statuses: RequirementStatus[];
}) {
  return (
    <DetailPanel
      modal
      open={!!editing}
      onOpenChange={(open) => {
        if (!open) setEditing(null);
      }}
      title={editing ? `Edit ${editing.id}` : 'Requirement'}
      description="Demo edit only. Targets are requirements, not verified component specifications."
    >
      {editing && (
        <form onSubmit={save} className="form-grid">
          <div className="form-row">
            <label className="form-field">
              Category
              <select
                value={editing.category}
                onChange={(e) => setEditing({ ...editing, category: e.target.value })}
              >
                {categories.map((c) => (
                  <option key={c}>{c}</option>
                ))}
              </select>
            </label>
            <label className="form-field">
              Priority
              <select
                value={editing.priority}
                onChange={(e) => setEditing({ ...editing, priority: e.target.value as Priority })}
              >
                {priorities.map((p) => (
                  <option key={p}>{p}</option>
                ))}
              </select>
            </label>
          </div>
          <label className="form-field">
            Requirement
            <textarea
              required
              rows={3}
              value={editing.description}
              onChange={(e) =>
                setEditing({ ...editing, description: e.target.value, approvedByEngineer: false })
              }
            />
          </label>
          <div className="form-row">
            <label className="form-field">
              Target
              <input
                value={editing.target || ''}
                onChange={(e) =>
                  setEditing({
                    ...editing,
                    target: e.target.value || null,
                    approvedByEngineer: false,
                  })
                }
              />
            </label>
            <label className="form-field">
              Unit
              <input
                value={editing.unit || ''}
                onChange={(e) =>
                  setEditing({
                    ...editing,
                    unit: e.target.value || null,
                    approvedByEngineer: false,
                  })
                }
              />
            </label>
          </div>
          <label className="form-field">
            Tolerance
            <input
              value={editing.tolerance || ''}
              onChange={(e) =>
                setEditing({
                  ...editing,
                  tolerance: e.target.value || null,
                  approvedByEngineer: false,
                })
              }
            />
          </label>
          <label className="form-field">
            Source
            <input
              value={editing.source}
              onChange={(e) => setEditing({ ...editing, source: e.target.value })}
            />
          </label>
          <label className="form-field">
            Definition status
            <select
              value={editing.status}
              onChange={(e) =>
                setEditing({ ...editing, status: e.target.value as RequirementStatus })
              }
            >
              {statuses
                .filter((s) => !['VERIFIED', 'FAILED'].includes(s))
                .map((s) => (
                  <option key={s}>{s}</option>
                ))}
            </select>
          </label>
          <small className="muted">
            Verified / Failed require a future evidence-based verifier.
          </small>
          <Button type="submit" variant="primary">
            Save demo requirement
          </Button>
        </form>
      )}
    </DetailPanel>
  );
}
