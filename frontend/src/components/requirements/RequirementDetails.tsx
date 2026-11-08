import { formatTimestamp } from '../../utils/timestamps';
import type { ProjectRequirement } from '../../types/requirements';
import { formatRequirementTarget } from '../../types/requirements';
import { DetailPanel } from '../common/DetailPanel';
import { StatusBadge } from '../common/StatusBadge';
export function RequirementDetails({
  activeDetail,
  onClose,
}: {
  activeDetail: ProjectRequirement | null | undefined;
  onClose: () => void;
}) {
  return (
    <DetailPanel
      open={!!activeDetail}
      onOpenChange={(open) => {
        if (!open) onClose();
      }}
      title={activeDetail ? `${activeDetail.id} · ${activeDetail.content.title}` : 'Requirement'}
      description="Original extraction provenance is preserved after engineer edits."
    >
      {activeDetail && (
        <>
          <div className="inline-badges">
            <StatusBadge status={activeDetail.origin} />
            <StatusBadge status={activeDetail.review_status} />
            <StatusBadge status={activeDetail.verification_status} />
          </div>
          <p>{activeDetail.content.description}</p>
          <dl className="detail-dl">
            <div>
              <dt>Target</dt>
              <dd>
                {formatRequirementTarget(activeDetail.content)} {activeDetail.content.unit}
              </dd>
            </div>
            <div>
              <dt>Original source text</dt>
              <dd className="requirement-source">
                {activeDetail.source_text || 'Manually added by engineer'}
              </dd>
            </div>
            <div>
              <dt>Original extraction rationale</dt>
              <dd>{activeDetail.rationale}</dd>
            </div>
            <div>
              <dt>Original extraction confidence</dt>
              <dd>
                {activeDetail.confidence || 'Not applicable to manual entry'} · not engineering
                correctness
              </dd>
            </div>
            <div>
              <dt>Analysis ID / content revision / record revision</dt>
              <dd>
                {activeDetail.analysis_id || 'Manual entry'} / {activeDetail.content_revision} /{' '}
                {activeDetail.revision}
              </dd>
            </div>
            <div>
              <dt>Assumptions</dt>
              <dd>{activeDetail.assumptions.join('; ') || 'None recorded'}</dd>
            </div>
            <div>
              <dt>Dependencies</dt>
              <dd>{activeDetail.dependencies.join(', ') || 'None recorded'}</dd>
            </div>
            <div>
              <dt>Created / updated</dt>
              <dd>
                {formatTimestamp(activeDetail.created_at)} /{' '}
                {formatTimestamp(activeDetail.updated_at)}
              </dd>
            </div>
          </dl>
        </>
      )}
    </DetailPanel>
  );
}
