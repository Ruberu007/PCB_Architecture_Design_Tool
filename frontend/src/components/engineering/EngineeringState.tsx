import type { ReactNode } from 'react';
import { Link } from 'react-router-dom';
import { Button } from '../common/Button';

/** Shared asynchronous/prerequisite state. Never converts absence into an engineering result. */
export function EngineeringState({
  kind,
  title,
  children,
  action,
  to,
  onRetry,
}: {
  kind: 'loading' | 'error' | 'empty' | 'blocked';
  title: string;
  children?: ReactNode;
  action?: string;
  to?: string;
  onRetry?: () => void;
}) {
  return (
    <section
      className={`engineering-state engineering-state-${kind}`}
      role={kind === 'error' ? 'alert' : kind === 'loading' ? 'status' : undefined}
      aria-busy={kind === 'loading'}
    >
      <h2>{title}</h2>
      <p>{children}</p>
      {to && (
        <Button asChild>
          <Link to={to}>{action || 'Open prerequisite'}</Link>
        </Button>
      )}
      {onRetry && <Button onClick={onRetry}>Retry</Button>}
    </section>
  );
}
