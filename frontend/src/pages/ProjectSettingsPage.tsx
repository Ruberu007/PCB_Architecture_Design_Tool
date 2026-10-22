import { useState, type FormEvent } from 'react';
import { Save, FolderCog } from 'lucide-react';
import { useWorkspace } from '../hooks/workspace-context';
import type { ProjectMetadata } from '../types/domain';
import { Panel } from '../components/common/Panel';
import { Button } from '../components/common/Button';
import { StatusBadge } from '../components/common/StatusBadge';
import { DemoBanner } from '../components/engineering/DemoBoundary';
import { formatTime } from '../utils/format';
export function ProjectSettingsPage() {
  const workspace = useWorkspace();
  const [values, setValues] = useState(workspace.metadata);
  const [saved, setSaved] = useState(false);
  function save(event: FormEvent) {
    event.preventDefault();
    workspace.saveMetadata(values);
    setSaved(true);
    workspace.notify(
      'Engineering metadata saved in this UI session. The current backend has no project update endpoint.',
    );
  }
  function update<K extends keyof ProjectMetadata>(key: K, value: ProjectMetadata[K]) {
    setValues({ ...values, [key]: value });
    setSaved(false);
  }
  return (
    <>
      {workspace.isDemo && (
        <DemoBanner>Project settings apply to the demo session only.</DemoBanner>
      )}
      <div className="settings-layout">
        <Panel
          title="Project identity"
          description="Project name and description are edited in the Requirements page."
        >
          <form onSubmit={save} className="form-grid">
            <label className="form-field">
              Project name
              <input readOnly value={workspace.project?.name || workspace.draft.name} />
              <small>Captured identity · backend update endpoint not available</small>
            </label>
            <label className="form-field">
              Project description
              <textarea
                readOnly
                rows={3}
                value={workspace.project?.description || workspace.draft.description}
              />
            </label>
            <div className="form-row">
              <label className="form-field">
                Project version
                <input value={values.version} onChange={(e) => update('version', e.target.value)} />
              </label>
              <label className="form-field">
                Project status
                <select
                  value={values.status}
                  onChange={(e) => update('status', e.target.value as ProjectMetadata['status'])}
                >
                  {['DRAFT', 'ACTIVE', 'REVIEW', 'COMPLETED'].map((status) => (
                    <option key={status}>{status}</option>
                  ))}
                </select>
              </label>
            </div>
            <label className="form-field">
              Target application
              <input
                value={values.targetApplication}
                onChange={(e) => update('targetApplication', e.target.value)}
                placeholder="e.g. Wearable emergency-assistance device"
              />
            </label>
            <div className="form-row">
              <label className="form-field">
                Target market
                <input
                  value={values.targetMarket}
                  onChange={(e) => update('targetMarket', e.target.value)}
                  placeholder="Not specified"
                />
              </label>
              <label className="form-field">
                Target region
                <input
                  value={values.targetRegion}
                  onChange={(e) => update('targetRegion', e.target.value)}
                  placeholder="Not specified"
                />
              </label>
            </div>
            <Button type="submit" variant="primary">
              <Save size={15} />
              {saved ? 'Session metadata saved' : 'Save session metadata'}
            </Button>
            <small className="muted">
              Metadata is not persisted by the backend. Setting “Completed” here does not complete
              workflow stages or verify engineering data.
            </small>
          </form>
        </Panel>
        <div>
          <Panel title="Engineering metadata" actions={<FolderCog size={17} />}>
            <dl className="detail-dl">
              <div>
                <dt>Project ID</dt>
                <dd className="mono">{workspace.project?.id || 'Not captured'}</dd>
              </div>
              <div>
                <dt>Created date</dt>
                <dd>{formatTime(workspace.metadata.createdDate)}</dd>
              </div>
              <div>
                <dt>Last modified</dt>
                <dd>
                  {workspace.metadata.lastModified
                    ? `${formatTime(workspace.metadata.lastModified)} · UI session only`
                    : 'Not provided by backend'}
                </dd>
              </div>
              <div>
                <dt>Project status</dt>
                <dd>
                  <StatusBadge
                    status={workspace.metadata.status}
                    label={`${workspace.metadata.status} · UI metadata`}
                  />
                </dd>
              </div>
              <div>
                <dt>Engineering verification</dt>
                <dd>
                  <StatusBadge status={workspace.project?.verification_state || 'UNVERIFIED'} />
                </dd>
              </div>
            </dl>
          </Panel>
          <Panel title="Persistence boundary" className="mt-4">
            <p className="muted">
              Milestone 1 stores project name, description, natural-language requirements and
              verification state. Version, region, market and status fields are frontend preparation
              for later integration.
            </p>
          </Panel>
        </div>
      </div>
    </>
  );
}
