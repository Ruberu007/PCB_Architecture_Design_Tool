import { Pencil, Trash2 } from 'lucide-react';
import { requirementsApi } from '../../api/requirements';
import type { RequirementSession } from '../../hooks/useRequirementWorkspace';
import { formatRequirementTarget, type ProjectRequirement } from '../../types/requirements';
import { canApprove } from '../../utils/requirement-review';
import { plain } from '../../utils/format';
import { DataTable } from '../common/DataTable';
import { StatusBadge } from '../common/StatusBadge';
import { Button } from '../common/Button';
export function RequirementTable({
  rows,
  session,
  baselineOnly,
  onDetail,
  onEdit,
  onDelete,
  selected,
  onSelect,
}: {
  rows: ProjectRequirement[];
  session: RequirementSession;
  baselineOnly: boolean;
  onDetail: (r: ProjectRequirement) => void;
  onEdit: (r: ProjectRequirement) => void;
  onDelete: (r: ProjectRequirement) => void;
  selected: Set<string>;
  onSelect: (id: string, on: boolean) => void;
}) {
  return (
    <DataTable
      rows={rows}
      caption="Persisted project engineering requirements"
      emptyMessage={
        baselineOnly
          ? 'No approved requirements yet. Turn off “Approved only” to review the drafts.'
          : 'No requirements yet. Let AI analyze your product description, or select “Add requirement”.'
      }
      columns={[
        {
          key: 'select',
          title: 'Select',
          render: (r) => (
            <input
              type="checkbox"
              aria-label={`Select ${r.id}`}
              checked={selected.has(r.id) && canApprove(r)}
              disabled={session.busy || !canApprove(r)}
              title={canApprove(r) ? undefined : 'Already approved, or the priority is not set'}
              onChange={(e) => onSelect(r.id, e.target.checked)}
            />
          ),
        },
        { key: 'id', title: 'ID', render: (r) => <span className="mono">{r.id}</span> },
        {
          key: 'requirement',
          title: 'Requirement',
          className: 'cell-wide',
          render: (r) => (
            <>
              <button className="text-button" onClick={() => onDetail(r)}>
                {r.content.title}
              </button>
              <small>{r.content.description}</small>
              <small>{plain(r.content.category)}</small>
              {r.content_revision > 1 && (
                <small>Engineer-edited · content revision {r.content_revision}</small>
              )}
            </>
          ),
        },
        {
          key: 'target',
          title: 'Target',
          render: (r) => (
            <>
              {formatRequirementTarget(r.content)} {r.content.unit}
              <small>
                {plain(r.content.requirement_type)}
                {r.content.tolerance !== null ? ` · ± ${r.content.tolerance}` : ''}
              </small>
            </>
          ),
        },
        {
          key: 'priority',
          title: 'Priority',
          render: (r) => <StatusBadge status={r.content.priority} />,
        },
        {
          key: 'origin',
          title: 'Added by',
          render: (r) => (
            <>
              <StatusBadge status={r.origin} />
              <small>
                {r.confidence
                  ? `AI confidence: ${plain(r.confidence).toLowerCase()}`
                  : 'Added by hand'}
              </small>
            </>
          ),
        },
        {
          key: 'review',
          title: 'Your decision',
          render: (r) => <StatusBadge status={r.review_status} />,
        },
        {
          key: 'verification',
          title: 'Verification',
          render: (r) => <StatusBadge status={r.verification_status} />,
        },
        {
          key: 'actions',
          title: 'Actions',
          render: (r) => (
            <div className="badge-stack">
              <Button
                size="small"
                aria-label={`Approve ${r.id}`}
                disabled={session.busy || !canApprove(r)}
                title={
                  r.content.priority === 'UNRESOLVED'
                    ? 'Set priority before approval'
                    : 'Approve this requirement'
                }
                onClick={() =>
                  void session.run('Approving requirement', (id) =>
                    requirementsApi.review(id, r, 'APPROVED'),
                  )
                }
              >
                Approve
              </Button>
              <Button
                size="small"
                aria-label={`Reject ${r.id}`}
                disabled={session.busy || r.review_status === 'REJECTED'}
                onClick={() =>
                  void session.run('Rejecting requirement', (id) =>
                    requirementsApi.review(id, r, 'REJECTED'),
                  )
                }
              >
                Reject
              </Button>
              <Button
                size="small"
                disabled={session.busy || r.review_status === 'NEEDS_CLARIFICATION'}
                onClick={() =>
                  void session.run('Requesting clarification', (id) =>
                    requirementsApi.review(id, r, 'NEEDS_CLARIFICATION'),
                  )
                }
              >
                Needs clarification
              </Button>
              <div className="row-actions">
                <Button
                  size="icon"
                  aria-label={`Edit ${r.id}`}
                  disabled={session.busy}
                  onClick={() => onEdit(r)}
                >
                  <Pencil size={14} />
                </Button>
                <Button
                  size="icon"
                  aria-label={`Delete ${r.id}`}
                  disabled={session.busy}
                  onClick={() => onDelete(r)}
                >
                  <Trash2 size={14} />
                </Button>
              </div>
            </div>
          ),
        },
      ]}
    />
  );
}
