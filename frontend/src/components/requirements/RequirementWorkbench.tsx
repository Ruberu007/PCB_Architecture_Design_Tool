import { formatTimestamp } from '../../utils/timestamps';
import { useState } from 'react';
import { Plus, RefreshCw, UserCheck } from 'lucide-react';
import type { RequirementSession } from '../../hooks/useRequirementWorkspace';
import { requirementsApi } from '../../api/requirements';
import {
  priorities,
  requirementCategories,
  type ProjectRequirement,
} from '../../types/requirements';
import { Panel, Metric } from '../common/Panel';
import { Button } from '../common/Button';
import { FilterBar, FilterSelect } from '../common/FilterBar';
import { RequirementTable } from './RequirementTable';
import { RequirementDetails } from './RequirementDetails';
import { DetailPanel } from '../common/DetailPanel';
import { newRequirement } from '../../types/requirements';
import { RequirementForm } from './RequirementForm';
import { AnalysisIssues } from './AnalysisIssues';
export function RequirementWorkbench({
  session,
  register = false,
  onLoadSource,
}: {
  session: RequirementSession;
  register?: boolean;
  onLoadSource?: (text: string) => void;
}) {
  const [search, setSearch] = useState('');
  const [sort, setSort] = useState('id');
  const [pagination, setPagination] = useState({ key: '', page: 0 });
  const [category, setCategory] = useState('');
  const [priority, setPriority] = useState('');
  const [origin, setOrigin] = useState('');
  const [review, setReview] = useState('');
  const [baselineOnly, setBaselineOnly] = useState(register);
  const [editing, setEditing] = useState<ProjectRequirement | 'new' | null>(null);
  const [detail, setDetail] = useState<ProjectRequirement | null>(null);
  const [deleting, setDeleting] = useState<ProjectRequirement | null>(null);
  const data = session.data;
  const approved = data.requirements.filter((r) => r.review_status === 'APPROVED').length;
  const rows = data.requirements.filter(
    (r) =>
      (!baselineOnly || r.review_status === 'APPROVED') &&
      (!category || r.content.category === category) &&
      (!priority || r.content.priority === priority) &&
      (!origin || r.origin === origin) &&
      (!review || r.review_status === review) &&
      `${r.id} ${r.content.title} ${r.content.description}`
        .toLowerCase()
        .includes(search.toLowerCase()),
  );
  const sorted = [...rows].sort((a, b) =>
    sort === 'title'
      ? a.content.title.localeCompare(b.content.title)
      : sort === 'review'
        ? a.review_status.localeCompare(b.review_status)
        : a.id.localeCompare(b.id, undefined, { numeric: true }),
  );
  const filterKey = [search, category, priority, origin, review, baselineOnly, sort].join('|');
  const page =
    pagination.key === filterKey
      ? Math.min(pagination.page, Math.max(0, Math.ceil(rows.length / 50) - 1))
      : 0;
  const visibleRows = sorted.slice(page * 50, (page + 1) * 50);
  const activeDetail = detail && data.requirements.find((r) => r.id === detail.id);
  return (
    <>
      <div className="engineering-note">
        <UserCheck size={16} />
        <span>
          <strong>ENGINEER APPROVED ≠ ENGINEERING VERIFIED.</strong> Origin and extraction
          confidence describe provenance, not technical correctness.
        </span>
      </div>
      {session.error && (
        <div className="error-banner" role="alert">
          <span>{session.error}</span>
          <Button size="small" disabled={session.busy} onClick={session.refresh}>
            <RefreshCw size={14} />
            Reload requirements
          </Button>
        </div>
      )}
      {session.loading && <p role="status">Loading project requirements…</p>}
      {session.busy && <p role="status">{session.pending}…</p>}
      {!session.loading && session.loaded && (
        <>
          <div className="metrics-row">
            <Metric label="Project requirements" value={data.requirements.length} />
            <Metric label="Engineer approved" value={approved} tone="metric-blue" />
            <Metric
              label="Awaiting decision"
              value={
                data.requirements.filter((r) => !['APPROVED', 'REJECTED'].includes(r.review_status))
                  .length
              }
            />
            <Metric
              label="Engineering verified"
              value={data.requirements.filter((r) => r.verification_status === 'VERIFIED').length}
            />
          </div>
          {!register && data.analyses.length > 0 && (
            <Panel
              title="Extraction history"
              description="Each analysis appends unapproved drafts. Existing baseline decisions are retained."
            >
              <div className="version-list">
                {data.analyses.map((a) => (
                  <details key={a.id} className="version-item">
                    <summary>
                      <strong>{a.summary}</strong>
                      <small>
                        {formatTimestamp(a.created_at)} · {a.provider} / {a.model} ·{' '}
                        {a.prompt_version}
                      </small>
                    </summary>
                    <p className="requirement-source">{a.source_text}</p>
                    {onLoadSource && (
                      <Button
                        size="small"
                        disabled={session.busy}
                        onClick={() => onLoadSource(a.source_text)}
                      >
                        Load source into editor
                      </Button>
                    )}
                  </details>
                ))}
              </div>
            </Panel>
          )}
          <Panel
            title={
              register
                ? 'Project requirements register'
                : 'Extracted requirements · engineer review'
            }
            description="Edit, approve, reject, or request clarification. Approval requires a resolved priority and no detected scalar contradiction."
            actions={
              <Button
                variant="primary"
                disabled={session.busy || !session.projectId}
                onClick={() => setEditing('new')}
              >
                <Plus size={14} />
                Add requirement
              </Button>
            }
          >
            <div className="comparison-picker">
              <label>
                <input
                  type="checkbox"
                  checked={baselineOnly}
                  onChange={(e) => setBaselineOnly(e.target.checked)}
                />
                Approved baseline only
              </label>
              <Button size="small" disabled={session.busy} onClick={session.refresh}>
                Reload
              </Button>
              <span className="muted">{approved} approved · persisted in this project</span>
            </div>
            <FilterBar
              search={search}
              onSearch={setSearch}
              placeholder="Search project requirements…"
              count={rows.length}
            >
              <FilterSelect
                label="Category"
                value={category}
                onChange={setCategory}
                options={[...requirementCategories]}
              />
              <FilterSelect
                label="Priority"
                value={priority}
                onChange={setPriority}
                options={[...priorities]}
              />
              <FilterSelect
                label="Origin"
                value={origin}
                onChange={setOrigin}
                options={['USER_STATED', 'AI_INFERRED', 'ENGINEER_ADDED']}
              />
              <FilterSelect
                label="Review"
                value={review}
                onChange={setReview}
                options={[
                  'PENDING_REVIEW',
                  'APPROVED',
                  'REJECTED',
                  'NEEDS_CLARIFICATION',
                  'MODIFIED_BY_ENGINEER',
                ]}
              />
            </FilterBar>
            <label className="form-field">
              Sort requirements
              <select value={sort} onChange={(e) => setSort(e.target.value)}>
                <option value="id">Requirement ID</option>
                <option value="title">Title</option>
                <option value="review">Review status</option>
              </select>
            </label>
            <RequirementTable
              rows={visibleRows}
              session={session}
              baselineOnly={baselineOnly}
              onDetail={setDetail}
              onEdit={setEditing}
              onDelete={setDeleting}
            />
            {rows.length > 50 && (
              <div className="toolbar" aria-label="Requirement pagination">
                <Button
                  disabled={page === 0}
                  onClick={() => setPagination({ key: filterKey, page: page - 1 })}
                >
                  Previous page
                </Button>
                <span>
                  Page {page + 1} of {Math.ceil(rows.length / 50)} · {rows.length} requirements
                </span>
                <Button
                  disabled={(page + 1) * 50 >= rows.length}
                  onClick={() => setPagination({ key: filterKey, page: page + 1 })}
                >
                  Next page
                </Button>
              </div>
            )}
          </Panel>
          <AnalysisIssues session={session} />
        </>
      )}
      {editing && (
        <RequirementForm
          initial={editing === 'new' ? newRequirement : editing.content}
          title={editing === 'new' ? 'Add engineer requirement' : `Edit ${editing.id}`}
          description="Editing retains original provenance and resets review to Modified by engineer. Verification stays unverified."
          busy={session.busy}
          serverError={session.error}
          onClose={() => setEditing(null)}
          onSave={(content) =>
            session.run('Saving requirement', (id) =>
              editing === 'new'
                ? requirementsApi.create(id, content)
                : requirementsApi.edit(id, editing, content),
            )
          }
        />
      )}
      <RequirementDetails activeDetail={activeDetail} onClose={() => setDetail(null)} />
      <DetailPanel
        modal
        open={!!deleting}
        onOpenChange={(open) => {
          if (!open && !session.busy) setDeleting(null);
        }}
        title="Delete project requirement?"
        description="The requirement is soft-deleted. Other IDs and original analysis provenance are retained."
        footer={
          <>
            <Button disabled={session.busy} onClick={() => setDeleting(null)}>
              Cancel
            </Button>
            <Button
              variant="danger"
              disabled={session.busy}
              onClick={() => {
                if (deleting)
                  void session
                    .run('Deleting requirement', (id) => requirementsApi.delete(id, deleting))
                    .then((ok) => {
                      if (ok) setDeleting(null);
                    });
              }}
            >
              Delete requirement
            </Button>
          </>
        }
      >
        {session.error && (
          <p role="alert" className="form-error">
            {session.error}
          </p>
        )}
        <p>
          {deleting?.id} · {deleting?.content.title}
        </p>
      </DetailPanel>
    </>
  );
}
