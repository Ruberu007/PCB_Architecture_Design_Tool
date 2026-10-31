import {
  Check,
  Circle,
  AlertTriangle,
  ShieldCheck,
  UserCheck,
  Sparkles,
  X,
  CircleDashed,
  FlaskConical,
} from 'lucide-react';
import { humanize } from '../../utils/format';

const positive = new Set(['PASS', 'VERIFIED', 'COMPLETED', 'COMPLETE']);
const negative = new Set([
  'FAIL',
  'FAILED',
  'CRITICAL',
  'CONFLICTING',
  'REJECTED_BY_HUMAN',
  'REJECTED',
]);
const warning = new Set([
  'WARNING',
  'HIGH',
  'AMBIGUOUS',
  'MISSING',
  'REVIEW_REQUIRED',
  'UNRESOLVED',
  'NEEDS_CLARIFICATION',
]);
export function StatusBadge({
  status,
  label,
  compact = false,
}: {
  status: string;
  label?: string;
  compact?: boolean;
}) {
  const ai = status.startsWith('AI_');
  const human =
    status === 'SELECTED_BY_HUMAN' ||
    status === 'ENGINEER_APPROVED' ||
    status === 'APPROVED' ||
    status === 'MODIFIED_BY_ENGINEER' ||
    status === 'ENGINEER_ADDED';
  const rule = status === 'RULE_DETECTED' || status === 'RULE_VERIFIED';
  const verified = status === 'MANUFACTURER_VERIFIED';
  const tone =
    status === 'STALE'
      ? 'orange'
      : status === 'APPROVED' || status === 'ENGINEER_APPROVED'
        ? 'green'
        : status === 'PENDING_REVIEW'
          ? 'blue'
          : human
            ? 'blue'
            : ai
              ? 'purple'
              : rule || verified
                ? 'teal'
                : positive.has(status)
                  ? 'green'
                  : negative.has(status)
                    ? 'red'
                    : warning.has(status)
                      ? 'amber'
                      : 'neutral';
  const Icon =
    status === 'DEMO_DATA'
      ? FlaskConical
      : human
        ? UserCheck
        : ai
          ? Sparkles
          : verified || rule
            ? ShieldCheck
            : positive.has(status)
              ? Check
              : negative.has(status)
                ? X
                : warning.has(status)
                  ? AlertTriangle
                  : status === 'IN_PROGRESS' || status === 'TESTING'
                    ? CircleDashed
                    : Circle;
  const text =
    label ||
    (human
      ? status === 'SELECTED_BY_HUMAN'
        ? 'Selected by engineer'
        : humanize(status)
      : ai
        ? `AI ${humanize(status.slice(3)).toLowerCase()}`
        : humanize(status));
  return (
    <span className={`status-badge status-${tone}${compact ? ' status-compact' : ''}`} title={text}>
      <Icon size={compact ? 11 : 12} aria-hidden="true" />
      {!compact && text}
      {compact && <span className="sr-only">{text}</span>}
    </span>
  );
}
