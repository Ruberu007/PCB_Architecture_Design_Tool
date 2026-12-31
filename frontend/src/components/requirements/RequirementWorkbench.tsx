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
import { formatRequirementTarget, newRequirement } from '../../types/requirements';
import { approveEach, canApprove } from '../../utils/requirement-review';
import { plain } from '../../utils/format';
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
  const [baselineOnly, setBaselineOnly] = useState(false);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [confirming, setConfirming] = useState(false);
  const [outcome, setOutcome] = useState('');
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
  const chosen = data.requirements.filter((r) => selected.has(r.id) && canApprove(r));
  const approvable = sorted.filter(canApprove);
  async function approveSelected() {
    setOutcome('');
    const ok = await session.run('Approving requirements', async (id) => {
      const result = await approveEach(chosen, (r) => requirementsApi.review(id, r, 'APPROVED'));
      setOutcome(
        `${result.approved} of ${chosen.length} requirements approved.${result.problem ? ` ${result.problem}` : ''}`,
      );
      return result.workspace;
    });
    setConfirming(false);
    if (ok) setSelected(new Set());
  }
  const activeDetail = detail && data.requirements.find((r) => r.id === detail.id);
  return (
    <>
      <div className="engineering-note">
        <UserCheck size={16} />
        <span>
          <strong>Approving is your decision, not a test.</strong> An approved requirement still
          needs to be verified later.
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
            <Metric label="All requirements" value={data.requirements.length} />
            <Metric label="Approved" value={approved} tone="metric-blue" />
            <Metric
              label="Waiting for your decision"
              value={
                data.requirements.filter((r) => !['APPROVED', 'REJECTED'].includes(r.review_status))
                  .length
              }
            />
            <Metric
              label="Verified"
              value={data.requirements.filter((r) => r.verification_status === 'VERIFIED').length}
            />
          </div>
          {!register && data.analyses.length > 0 && (
            <Panel
              title="Earlier AI analyses"
              description="Each analysis adds new drafts. Your earlier decisions do not change."
            >
              <div className="version-list">
                {data.analyses.map((a) => (
                  <details key={a.id} className="version-item">
                    <summary>
                      <strong>{a.summary}</strong>
                      <small>
                        {new Date(a.created_at).toLocaleString()} · {a.provider} / {a.model} ·{' '}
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
            title={register ? 'Requirements' : 'Draft requirements to review'}
            description="Read each one. Then approve it, edit it or reject it. Set a priority before you approve."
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
                Approved only
              </label>
              <Button
                size="small"
                disabled={session.busy || !approvable.length}
                onClick={() => setSelected(new Set(approvable.map((r) => r.id)))}
              >
                Select all that can be approved ({approvable.length})
              </Button>
              {chosen.length > 0 && (
                <>
                  <Button
                    size="small"
                    variant="primary"
                    disabled={session.busy}
                    onClick={() => setConfirming(true)}
                  >
                    <UserCheck size={14} />
                    Approve selected ({chosen.length})
                  </Button>
                  <Button size="small" variant="ghost" onClick={() => setSelected(new Set())}>
                    Clear selection
                  </Button>
                </>
              )}
              {outcome && <span role="status">{outcome}</span>}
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
            <label className="sort-field">
              Sort by
              <select
                aria-label="Sort requirements"
                value={sort}
                onChange={(e) => setSort(e.target.value)}
              >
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
              selected={selected}
              onSelect={(id, on) =>
                setSelected((current) => {
                  const next = new Set(current);
                  if (on) next.add(id);
                  else next.delete(id);
                  return next;
                })
              }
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
          title={editing === 'new' ? 'Add a requirement' : `Edit ${editing.id}`}
          description="After an edit, the requirement needs your approval again."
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
      <DetailPanel
        modal
        open={confirming}
        onOpenChange={(open) => {
          if (!open && !session.busy) setConfirming(false);
        }}
        title={`Approve ${chosen.length} ${chosen.length === 1 ? 'requirement' : 'requirements'}?`}
        description="Check the list. Later stages use only approved requirements."
        footer={
          <>
            <Button disabled={session.busy} onClick={() => setConfirming(false)}>
              Cancel
            </Button>
            <Button
              variant="primary"
              disabled={session.busy || !chosen.length}
              onClick={() => void approveSelected()}
            >
              {session.busy ? 'Approving…' : `Approve ${chosen.length}`}
            </Button>
          </>
        }
      >
        <ul className="approve-list">
          {chosen.map((r) => (
            <li key={r.id}>
              <strong>
                {r.id} · {r.content.title}
              </strong>
              <small>
                {formatRequirementTarget(r.content)} {r.content.unit} · {plain(r.content.priority)}
              </small>
            </li>
          ))}
        </ul>
      </DetailPanel>
      <RequirementDetails activeDetail={activeDetail} onClose={() => setDetail(null)} />
      <DetailPanel
        modal
        open={!!deleting}
        onOpenChange={(open) => {
          if (!open && !session.busy) setDeleting(null);
        }}
        title="Delete this requirement?"
        description="It is removed from the list. Other requirements keep their IDs."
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
