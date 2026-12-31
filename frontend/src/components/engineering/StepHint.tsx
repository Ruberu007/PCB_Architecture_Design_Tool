import type { ReactNode } from 'react';
import { useStageProgress } from '../../progress/progress-context';
/** One line with the next click. Shown only while this stage is the one to work on. */
export function StepHint({ path, children }: { path: string; children: ReactNode }) {
  const { statuses } = useStageProgress();
  if (statuses.find((s) => s.path === path)?.state !== 'current') return null;
  return (
    <p className="step-hint" role="status">
      {children}
    </p>
  );
}
