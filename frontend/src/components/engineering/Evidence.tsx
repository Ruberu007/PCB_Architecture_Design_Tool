import { ExternalLink, ShieldCheck } from 'lucide-react';
import type { Source, SourceTier } from '../../types/domain';
import { tierNames } from '../../utils/source-trust';
import { StatusBadge } from '../common/StatusBadge';
import { Button } from '../common/Button';
export function TrustBadge({ tier }: { tier: SourceTier }) {
  return (
    <span className={`trust-badge ${tier === 'TIER_1_MANUFACTURER' ? 'trust-manufacturer' : ''}`}>
      <ShieldCheck size={13} aria-hidden="true" />
      {tierNames[tier]}
    </span>
  );
}
export function SourceLink({ source }: { source?: Source }) {
  const url = source?.url;
  const allowed = url && /^https?:\/\//i.test(url);
  if (!allowed)
    return (
      <Button size="small" disabled title="No source URL has been retrieved">
        <ExternalLink size={13} />
        View source
      </Button>
    );
  return (
    <Button size="small" asChild>
      <a href={url} target="_blank" rel="noopener noreferrer">
        <ExternalLink size={13} />
        View source
      </a>
    </Button>
  );
}
export function EvidenceList({ ids }: { ids: string[] }) {
  return (
    <div className="evidence-list">
      {!ids.length && <p className="muted">No engineering evidence linked.</p>}
      {ids.map((id) => (
        <div key={id} className="evidence-item">
          <span className="mono">{id}</span>
          <StatusBadge status="UNVERIFIED" />
          <p>
            Demo evidence placeholder. A source document and exact claim citation are still
            required.
          </p>
        </div>
      ))}
    </div>
  );
}
