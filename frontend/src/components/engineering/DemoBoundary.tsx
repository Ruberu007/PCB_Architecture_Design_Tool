import { FlaskConical, LockKeyhole } from 'lucide-react';
import { useWorkspace } from '../../hooks/workspace-context';
import { DEMO_PROJECT_ID } from '../../data/demo/workspace';
import { Button } from '../common/Button';
import type { ReactNode } from 'react';

export function DemoBanner({ children }: { children?: ReactNode }) {
  return (
    <div className="demo-banner">
      <FlaskConical size={16} aria-hidden="true" />
      <strong>DEMO DATA</strong>
      <span>
        {children ||
          'Synthetic UI examples. No research or engineering verification has run. Changes last for this session.'}
      </span>
    </div>
  );
}
export function DemoBoundary({ feature, children }: { feature: string; children: ReactNode }) {
  const { isDemo, selectProject } = useWorkspace();
  if (isDemo)
    return (
      <>
        <DemoBanner />
        {children}
      </>
    );
  return (
    <section className="future-feature">
      <div className="empty-icon">
        <LockKeyhole size={24} />
      </div>
      <h2>{feature} awaits backend integration</h2>
      <p>
        This project's engineering data is not available yet. Explore the interface with a separate,
        clearly labeled demo workspace.
      </p>
      <Button variant="primary" onClick={() => selectProject(DEMO_PROJECT_ID)}>
        <FlaskConical size={15} />
        Open demo workspace
      </Button>
      <small>Your saved project stays available in the project selector.</small>
    </section>
  );
}
