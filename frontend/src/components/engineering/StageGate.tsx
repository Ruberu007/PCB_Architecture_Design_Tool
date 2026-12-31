import { useState, type ReactNode } from 'react';
import { Link } from 'react-router-dom';
import { AlertTriangle, ArrowRight, Lock } from 'lucide-react';
import { useStageProgress } from '../../progress/progress-context';
import { guideFor } from '../../progress/stages';
import { navigation } from '../../routes/navigation';
import { Button } from '../common/Button';

const labelOf = (path: string) => navigation.find((item) => item.path === path)?.label || path;

/**
 * Explains a stage that cannot be worked on yet. It only guides: the backend still enforces
 * every rule, and existing records are always shown.
 */
export function StageGate({ path, children }: { path: string; children: ReactNode }) {
  const { statuses, next } = useStageProgress();
  const [showAnyway, setShowAnyway] = useState(false);
  const status = statuses.find((s) => s.path === path);
  const blocker = status?.blockedBy && guideFor(status.blockedBy);
  if (!blocker) return children;
  const goTo = next && next.path !== path ? next : blocker;
  const link = (
    <Button asChild variant="primary">
      <Link to={goTo.path}>
        {goTo.path === blocker.path ? `Go to ${labelOf(goTo.path)}` : goTo.action}
        <ArrowRight size={16} aria-hidden="true" />
      </Link>
    </Button>
  );
  if (status.state === 'outdated')
    return (
      <>
        <section className="stage-warning" aria-label="Stage status">
          <AlertTriangle size={20} aria-hidden="true" />
          <div>
            <strong>An earlier stage changed, so this work needs a new review.</strong>
            <p>Your records are safe and shown below. First: {lower(blocker.finish)}.</p>
          </div>
          {link}
        </section>
        {children}
      </>
    );
  if (showAnyway) return children;
  return (
    <section className="stage-locked" aria-label="Stage status">
      <span className="stage-locked-icon">
        <Lock size={24} aria-hidden="true" />
      </span>
      <h2>This stage is not open yet</h2>
      <p>
        To open it, finish <strong>{labelOf(blocker.path)}</strong>: {lower(blocker.finish)}.
      </p>
      {goTo.path !== blocker.path && (
        <p>
          Your next step now is <strong>{labelOf(goTo.path)}</strong>.
        </p>
      )}
      <div className="form-actions">
        {link}
        <Button variant="ghost" onClick={() => setShowAnyway(true)}>
          Look at this page anyway
        </Button>
      </div>
    </section>
  );
}
const lower = (text: string) => text.charAt(0).toLowerCase() + text.slice(1);
