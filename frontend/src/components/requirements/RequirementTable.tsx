import { Pencil, Trash2 } from 'lucide-react';
import { requirementsApi } from '../../api/requirements';
import type { RequirementSession } from '../../hooks/useRequirementWorkspace';
import { formatRequirementTarget, type ProjectRequirement } from '../../types/requirements';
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
}: {
  rows: ProjectRequirement[];
  session: RequirementSession;
  baselineOnly: boolean;
  onDetail: (r: ProjectRequirement) => void;
  onEdit: (r: ProjectRequirement) => void;
  onDelete: (r: ProjectRequirement) => void;
}) {
  return (
    <DataTable
      rows={rows}
      caption="Persisted project engineering requirements"
      emptyMessage={
        baselineOnly
          ? 'No engineer-approved requirements yet. Turn off the baseline filter to review drafts.'
          : 'No requirements yet. Analyze product intent or add a requirement manually.'
      }
      columns={[
        { key: 'id', title: 'ID', render: (r) => <span className="mono">{r.id}</span> },
        { key: 'category', title: 'Category', render: (r) => r.content.category },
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
              {r.content_revision > 1 && (
                <small>Engineer-edited · content revision {r.content_revision}</small>
              )}
            </>
          ),
        },
        {
          key: 'target',
          title: 'Target / Type',
          render: (r) => (
            <>
              {formatRequirementTarget(r.content)}
              <small>
                {r.content.requirement_type}
                {r.content.tolerance !== null ? ` · ± ${r.content.tolerance}` : ''}
              </small>
            </>
          ),
        },
        { key: 'unit', title: 'Unit', render: (r) => r.content.unit || '—' },
        {
          key: 'priority',
          title: 'Priority',
          render: (r) => <StatusBadge status={r.content.priority} />,
        },
        {
          key: 'origin',
          title: 'Origin / Confidence',
          render: (r) => (
            <>
              <StatusBadge status={r.origin} />
              <small>
                {r.confidence ? `${r.confidence} original extraction confidence` : 'Manual entry'}
              </small>
            </>
          ),
        },
        {
          key: 'review',
          title: 'Human review',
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
                disabled={
                  session.busy ||
                  r.review_status === 'APPROVED' ||
                  r.content.priority === 'UNRESOLVED'
                }
                title={
                  r.content.priority === 'UNRESOLVED'
                    ? 'Set priority before approval'
                    : 'Record engineer approval only'
                }
                onClick={() =>
                  void session.run('Approving requirement', (id) =>
                    requirementsApi.review(id, r, 'APPROVED'),
                  )
                }
              >
                Approve {r.id}
              </Button>
              <Button
                size="small"
                disabled={session.busy || r.review_status === 'REJECTED'}
                onClick={() =>
                  void session.run('Rejecting requirement', (id) =>
                    requirementsApi.review(id, r, 'REJECTED'),
                  )
                }
              >
                Reject {r.id}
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
