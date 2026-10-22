import { useState, type FormEvent } from 'react';
import { Plus, Pencil, Trash2, UserCheck } from 'lucide-react';
import { useWorkspace } from '../hooks/workspace-context';
import type { EngineeringRequirement, Priority, RequirementStatus } from '../types/domain';
import { DemoBoundary } from '../components/engineering/DemoBoundary';
import { Panel } from '../components/common/Panel';
import { Button } from '../components/common/Button';
import { DataTable } from '../components/common/DataTable';
import { FilterBar, FilterSelect } from '../components/common/FilterBar';
import { StatusBadge } from '../components/common/StatusBadge';
import { DetailPanel } from '../components/common/DetailPanel';
import { RequirementEditor } from '../components/engineering/RequirementEditor';

const categories = [
  'Power',
  'Cellular',
  'GNSS',
  'BLE',
  'RF',
  'Mechanical',
  'Environmental',
  'Interface',
  'Regulatory',
  'Cost',
];
const priorities: Priority[] = ['MANDATORY', 'HIGH', 'MEDIUM', 'LOW'];
const statuses: RequirementStatus[] = [
  'DEFINED',
  'MISSING',
  'AMBIGUOUS',
  'VERIFIED',
  'FAILED',
  'NOT_VERIFIED',
];
export function DemoEngineeringRequirementsPage() {
  return (
    <DemoBoundary feature="Engineering requirements">
      <RequirementRegister />
    </DemoBoundary>
  );
}

function RequirementRegister() {
  const { requirements, setRequirements, notify } = useWorkspace();
  const [search, setSearch] = useState('');
  const [category, setCategory] = useState('');
  const [priority, setPriority] = useState('');
  const [status, setStatus] = useState('');
  const [editing, setEditing] = useState<EngineeringRequirement | null>(null);
  const [deleteTarget, setDeleteTarget] = useState<EngineeringRequirement | null>(null);
  const rows = requirements.filter(
    (row) =>
      (!category || row.category === category) &&
      (!priority || row.priority === priority) &&
      (!status || row.status === status) &&
      `${row.id} ${row.description} ${row.target || ''}`
        .toLowerCase()
        .includes(search.toLowerCase()),
  );
  function add() {
    const next = Math.max(0, ...requirements.map((row) => Number(row.id.split('-')[1]) || 0)) + 1;
    setEditing({
      id: `REQ-${String(next).padStart(3, '0')}`,
      category: 'Power',
      description: '',
      target: null,
      unit: null,
      tolerance: null,
      priority: 'MANDATORY',
      source: 'Engineer input · demo',
      status: 'NOT_VERIFIED',
      approvedByEngineer: false,
    });
  }
  function save(event: FormEvent) {
    event.preventDefault();
    if (!editing) return;
    const original = requirements.find((row) => row.id === editing.id);
    const reviewedValue =
      original && JSON.stringify(original) === JSON.stringify(editing)
        ? editing
        : { ...editing, approvedByEngineer: false };
    const exists = !!original;
    setRequirements(
      exists
        ? requirements.map((row) => (row.id === editing.id ? reviewedValue : row))
        : [...requirements, reviewedValue],
    );
    setEditing(null);
    notify(
      'Demo requirement register updated for this session. No backend extraction or verification ran.',
    );
  }
  return (
    <>
      <Panel
        title="Requirement register"
        description="Approval records human review; it does not verify an engineering claim."
        actions={
          <Button variant="primary" onClick={add}>
            <Plus size={15} />
            Add requirement
          </Button>
        }
      >
        <FilterBar
          search={search}
          onSearch={setSearch}
          placeholder="Search requirements…"
          count={rows.length}
        >
          <FilterSelect
            label="Category"
            value={category}
            onChange={setCategory}
            options={categories}
          />
          <FilterSelect
            label="Priority"
            value={priority}
            onChange={setPriority}
            options={priorities}
          />
          <FilterSelect label="Status" value={status} onChange={setStatus} options={statuses} />
        </FilterBar>
        <DataTable
          caption="Demo engineering requirements"
          rows={rows}
          columns={[
            {
              key: 'id',
              title: 'ID',
              render: (r) => <span className="mono text-link">{r.id}</span>,
            },
            { key: 'category', title: 'Category', render: (r) => r.category },
            {
              key: 'description',
              title: 'Requirement',
              className: 'cell-wide',
              render: (r) => (
                <>
                  <strong>{r.description}</strong>
                  {r.approvedByEngineer && (
                    <div className="mt-1">
                      <StatusBadge status="ENGINEER_APPROVED" label="Engineer reviewed · demo" />
                    </div>
                  )}
                </>
              ),
            },
            {
              key: 'target',
              title: 'Target',
              render: (r) => r.target || <span className="not-available">Not available</span>,
            },
            { key: 'unit', title: 'Unit', render: (r) => r.unit || '—' },
            { key: 'tolerance', title: 'Tolerance', render: (r) => r.tolerance || '—' },
            {
              key: 'priority',
              title: 'Priority',
              render: (r) => <span className="priority-label">{r.priority}</span>,
            },
            {
              key: 'source',
              title: 'Source',
              render: (r) => <span className="muted">{r.source}</span>,
            },
            { key: 'status', title: 'Status', render: (r) => <StatusBadge status={r.status} /> },
            {
              key: 'actions',
              title: 'Actions',
              render: (r) => (
                <div className="row-actions">
                  <Button
                    size="icon"
                    variant="ghost"
                    aria-label={`Edit ${r.id}`}
                    onClick={() => setEditing({ ...r })}
                  >
                    <Pencil size={14} />
                  </Button>
                  <Button
                    size="icon"
                    variant="ghost"
                    aria-label={`Approve ${r.id}`}
                    disabled={r.approvedByEngineer}
                    title="Record engineer review only"
                    onClick={() => {
                      setRequirements(
                        requirements.map((row) =>
                          row.id === r.id ? { ...row, approvedByEngineer: true } : row,
                        ),
                      );
                      notify(`${r.id} reviewed in demo session. Verification state is unchanged.`);
                    }}
                  >
                    <UserCheck size={14} />
                  </Button>
                  <Button
                    size="icon"
                    variant="ghost"
                    aria-label={`Delete ${r.id}`}
                    onClick={() => setDeleteTarget(r)}
                  >
                    <Trash2 size={14} />
                  </Button>
                </div>
              ),
            },
          ]}
        />
      </Panel>
      <RequirementEditor
        editing={editing}
        setEditing={setEditing}
        save={save}
        categories={categories}
        priorities={priorities}
        statuses={statuses}
      />
      <DetailPanel
        modal
        open={!!deleteTarget}
        onOpenChange={(open) => {
          if (!open) setDeleteTarget(null);
        }}
        title="Delete demo requirement?"
        description="This removes a requirement from the session fixture only."
        footer={
          <>
            <Button onClick={() => setDeleteTarget(null)}>Cancel</Button>
            <Button
              variant="danger"
              onClick={() => {
                setRequirements(requirements.filter((r) => r.id !== deleteTarget?.id));
                setDeleteTarget(null);
              }}
            >
              Delete requirement
            </Button>
          </>
        }
      >
        <p>
          {deleteTarget?.id} · {deleteTarget?.description}
        </p>
      </DetailPanel>
    </>
  );
}
