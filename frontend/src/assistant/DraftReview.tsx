import { useEffect, useRef, useState } from 'react';
import { Link } from 'react-router-dom';
import { AlertTriangle, Check } from 'lucide-react';
import { Button } from '../components/common/Button';
import { useEngineerName } from '../hooks/useEngineerName';
import type { Draft, ReviewItem } from './types';

/** The only thing the person has to do: look at the prepared work and approve it. */
export function DraftReview({
  draft,
  path,
  onApprove,
}: {
  draft: Draft;
  path: string;
  onApprove: (accepted: Set<string>, actor: string) => void;
}) {
  const [name, setName] = useEngineerName();
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    // The next decision starts at the top, also for a screen reader.
    heading.current?.focus({ preventScroll: true });
    heading.current?.scrollIntoView?.({ block: 'center' });
  }, []);
  const [accepted, setAccepted] = useState(() => new Set(draft.preset));
  const possible = draft.items.filter((item) => !item.blocked);
  const groups = [...new Set(draft.items.map((item) => item.group || ''))];
  const choice = draft.mode === 'choice';
  const missing = draft.allNeeded ? possible.filter((item) => !accepted.has(item.id)).length : 0;
  const empty = draft.items.length > 0 && !accepted.size;
  const toggle = (item: ReviewItem) =>
    setAccepted((current) => {
      const next = new Set(current);
      if (choice) {
        draft.items.filter((v) => v.group === item.group).forEach((v) => next.delete(v.id));
        next.add(item.id);
      } else if (!next.delete(item.id)) next.add(item.id);
      return next;
    });
  return (
    <form
      className="draft-review"
      onSubmit={(event) => {
        event.preventDefault();
        onApprove(accepted, name.trim());
      }}
    >
      <span className="next-step-label">Waiting for your approval</span>
      <h2 ref={heading} tabIndex={-1}>
        {draft.title}
      </h2>
      <p>{draft.intro}</p>
      {!!draft.facts?.length && (
        <ul className="draft-facts">
          {draft.facts.map((fact) => (
            <li key={fact}>{fact}</li>
          ))}
        </ul>
      )}
      {groups.map((group) => (
        <fieldset key={group} className="draft-items">
          <legend className={group ? '' : 'sr-only'}>{group || 'Prepared items'}</legend>
          {draft.items
            .filter((item) => (item.group || '') === group)
            .map((item) => (
              <div key={item.id} className={`draft-item ${item.careful ? 'draft-careful' : ''}`}>
                <label>
                  <input
                    type={choice ? 'radio' : 'checkbox'}
                    name={choice ? `choice-${group}` : undefined}
                    checked={accepted.has(item.id)}
                    disabled={!!item.blocked}
                    onChange={() => toggle(item)}
                  />
                  <span>
                    <strong>{item.title}</strong> {item.tag && <em>{item.tag}</em>}
                    {item.detail && <small>{item.detail}</small>}
                    {item.blocked && <small className="draft-blocked">{item.blocked}</small>}
                  </span>
                </label>
                {item.note && (
                  <details open={item.careful}>
                    <summary>Reason, risk and next action from the AI</summary>
                    <dl>
                      <dt>Reason</dt>
                      <dd>{item.note.justification}</dd>
                      <dt>Risk</dt>
                      <dd>{item.note.known_risk}</dd>
                      <dt>Next action</dt>
                      <dd>{item.note.corrective_action}</dd>
                    </dl>
                  </details>
                )}
              </div>
            ))}
        </fieldset>
      ))}
      {!choice && possible.length > 1 && (
        <div className="form-actions">
          <Button
            size="small"
            onClick={() =>
              setAccepted(new Set(possible.filter((i) => !i.careful).map((i) => i.id)))
            }
          >
            Tick all{possible.some((i) => i.careful) ? ' without a warning' : ''}
          </Button>
          <Button size="small" onClick={() => setAccepted(new Set())}>
            Untick all
          </Button>
          <span>
            {accepted.size} of {draft.items.length} ticked
          </span>
        </div>
      )}
      {draft.items.length > 0 && draft.unticked && <p>{draft.unticked}</p>}
      <div className="draft-confirm">
        <label className="form-field">
          Your name
          <input
            required
            maxLength={120}
            value={name}
            onChange={(event) => setName(event.target.value)}
            autoComplete="name"
          />
        </label>
        <Button variant="primary" size="large" type="submit" disabled={empty || missing > 0}>
          <Check size={18} aria-hidden="true" />
          {draft.confirm}
        </Button>
        <Button asChild variant="ghost">
          <Link to={path}>Open this stage to see or change details</Link>
        </Button>
      </div>
      {missing > 0 && (
        <p className="draft-missing" role="status">
          <AlertTriangle size={16} aria-hidden="true" />
          {missing} {missing === 1 ? 'point is' : 'points are'} not accepted yet. Tick it, or open
          this stage and correct the design.
        </p>
      )}
    </form>
  );
}
