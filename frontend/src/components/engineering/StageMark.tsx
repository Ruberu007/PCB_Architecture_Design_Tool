import { AlertTriangle, ArrowRight, Check, Lock } from 'lucide-react';
import { stageStateLabels, type StageState } from '../../progress/stages';
const icons = { done: Check, current: ArrowRight, outdated: AlertTriangle, locked: Lock } as const;
/** Small status icon. States without an icon still have a text label for screen readers. */
export function StageMark({ state }: { state?: StageState }) {
  if (!state) return null;
  const Icon = state in icons ? icons[state as keyof typeof icons] : null;
  return (
    <span className={`stage-mark stage-mark-${state}`} title={stageStateLabels[state]}>
      {Icon && <Icon size={14} aria-hidden="true" />}
      <span className="sr-only">{stageStateLabels[state]}</span>
    </span>
  );
}
