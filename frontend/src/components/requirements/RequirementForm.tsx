import { useState, type FormEvent } from 'react';
import { DetailPanel } from '../common/DetailPanel';
import { Button } from '../common/Button';
import {
  priorities,
  requirementCategories,
  requirementTypes,
  type RequirementContent,
  type RequirementType,
  type RequirementValue,
} from '../../types/requirements';
function targetText(value: RequirementValue | null) {
  if (!value) return '';
  if (value.kind === 'RANGE') return `${value.value.minimum}, ${value.value.maximum}`;
  if (value.kind === 'LIST' || value.kind === 'DIMENSIONS') return value.value.join(', ');
  return String(value.value);
}
function parseTarget(type: RequirementType, input: string): RequirementValue | null {
  if (!input.trim()) return null;
  function number(value: string) {
    const normalized = value.trim().replaceAll('−', '-');
    if (!normalized || !Number.isFinite(Number(normalized)))
      throw new Error('Enter a finite numeric target.');
    return Number(normalized);
  }
  if (['NUMERIC', 'DURATION', 'QUANTITY'].includes(type))
    return { kind: 'NUMBER', value: number(input) };
  if (type === 'BOOLEAN') {
    if (!['true', 'false'].includes(input))
      throw new Error('Boolean target must be true or false.');
    return { kind: 'BOOLEAN', value: input === 'true' };
  }
  if (type === 'DIMENSION') return { kind: 'DIMENSIONS', value: input.split(',').map(number) };
  if (type === 'RANGE') {
    const parts = input.split(',').map(number);
    if (parts.length !== 2) throw new Error('Enter minimum, maximum.');
    return { kind: 'RANGE', value: { minimum: parts[0], maximum: parts[1] } };
  }
  if (type === 'ENUM' && input.includes(','))
    return { kind: 'LIST', value: input.split(',').map((v) => v.trim()) };
  return { kind: 'TEXT', value: input.trim() };
}
export function RequirementForm({
  initial,
  title,
  description,
  busy,
  serverError,
  onSave,
  onClose,
}: {
  initial: RequirementContent;
  title: string;
  description: string;
  busy: boolean;
  serverError: string;
  onSave: (content: RequirementContent) => Promise<boolean>;
  onClose: () => void;
}) {
  const [content, setContent] = useState(initial);
  const [target, setTarget] = useState(targetText(initial.target));
  const [error, setError] = useState('');
  async function save(event: FormEvent) {
    event.preventDefault();
    setError('');
    try {
      const value = { ...content, target: parseTarget(content.requirement_type, target) };
      if (await onSave(value)) onClose();
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Invalid requirement.');
    }
  }
  const numeric = ['NUMERIC', 'DURATION', 'QUANTITY'].includes(content.requirement_type);
  return (
    <DetailPanel
      modal
      open
      onOpenChange={(open) => {
        if (!open && !busy) onClose();
      }}
      title={title}
      description={description}
    >
      <form className="form-grid" onSubmit={save}>
        <fieldset disabled={busy} className="form-grid">
          <label className="form-field">
            Title
            <input
              required
              maxLength={160}
              value={content.title}
              onChange={(e) => setContent({ ...content, title: e.target.value })}
            />
          </label>
          <label className="form-field">
            Requirement description
            <textarea
              required
              rows={3}
              maxLength={4000}
              value={content.description}
              onChange={(e) => setContent({ ...content, description: e.target.value })}
            />
          </label>
          <div className="form-row">
            <label className="form-field">
              Category
              <select
                value={content.category}
                onChange={(e) =>
                  setContent({
                    ...content,
                    category: e.target.value as RequirementContent['category'],
                  })
                }
              >
                {requirementCategories.map((v) => (
                  <option key={v}>{v}</option>
                ))}
              </select>
            </label>
            <label className="form-field">
              Priority
              <select
                value={content.priority}
                onChange={(e) =>
                  setContent({
                    ...content,
                    priority: e.target.value as RequirementContent['priority'],
                  })
                }
              >
                {priorities.map((v) => (
                  <option key={v}>{v}</option>
                ))}
              </select>
            </label>
          </div>
          <label className="form-field">
            Requirement type
            <select
              value={content.requirement_type}
              onChange={(e) => {
                setContent({
                  ...content,
                  requirement_type: e.target.value as RequirementType,
                  target: null,
                  minimum: null,
                  maximum: null,
                  tolerance: null,
                });
                setTarget('');
              }}
            >
              {requirementTypes.map((v) => (
                <option key={v}>{v}</option>
              ))}
            </select>
          </label>
          <label className="form-field">
            Target
            {content.requirement_type === 'BOOLEAN' ? (
              <select value={target} onChange={(e) => setTarget(e.target.value)}>
                <option value="">Not specified</option>
                <option value="true">Required</option>
                <option value="false">Not required</option>
              </select>
            ) : (
              <input
                value={target}
                onChange={(e) => setTarget(e.target.value)}
                placeholder={
                  content.requirement_type === 'DIMENSION'
                    ? '45, 35'
                    : content.requirement_type === 'RANGE'
                      ? '-20, 60'
                      : 'Leave blank when unknown'
                }
              />
            )}
            <small>
              Dimensions and ranges use comma-separated numbers. Units remain separate; no physical
              calculations are performed.
            </small>
          </label>
          <label className="form-field">
            Unit
            <input
              maxLength={40}
              value={content.unit || ''}
              onChange={(e) => setContent({ ...content, unit: e.target.value || null })}
            />
          </label>
          {numeric && (
            <div className="form-row">
              {(['minimum', 'maximum', 'tolerance'] as const).map((key) => (
                <label key={key} className="form-field">
                  {key[0].toUpperCase() + key.slice(1)}
                  <input
                    type="number"
                    step="any"
                    value={content[key] ?? ''}
                    onChange={(e) =>
                      setContent({
                        ...content,
                        [key]: e.target.value === '' ? null : Number(e.target.value),
                      })
                    }
                  />
                </label>
              ))}
            </div>
          )}
          <small className="muted">
            Saving creates or modifies a draft. Approval is a separate action. Unresolved priority
            must be set before approval.
          </small>
          <Button variant="primary" type="submit">
            {busy ? 'Saving…' : 'Save requirement draft'}
          </Button>
        </fieldset>
        {(error || serverError) && (
          <p role="alert" className="form-error">
            {error || serverError}
          </p>
        )}
      </form>
    </DetailPanel>
  );
}
