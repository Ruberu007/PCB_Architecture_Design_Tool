import { Link } from 'react-router-dom';
import { useAi } from '../hooks/ai-context';
import { providerNames } from '../types/ai';
import { useState, type FormEvent } from 'react';
import { Save, Sparkles, Eraser, History, FileText } from 'lucide-react';
import { useWorkspace } from '../hooks/workspace-context';
import { Panel } from '../components/common/Panel';
import { Button } from '../components/common/Button';
import { StatusBadge } from '../components/common/StatusBadge';
import { DemoBanner } from '../components/engineering/DemoBoundary';
import { DetailPanel } from '../components/common/DetailPanel';
import { runtime } from '../config';
import { useRequirementWorkspace } from '../hooks/useRequirementWorkspace';
import { requirementsApi } from '../api/requirements';
import { RequirementWorkbench } from '../components/requirements/RequirementWorkbench';
import { formatTime } from '../utils/format';
export function RequirementsPage() {
  const ai = useAi();
  const workspace = useWorkspace();
  const session = useRequirementWorkspace();
  const { draft, updateDraft, isDemo } = workspace;
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [clearOpen, setClearOpen] = useState(false);
  const [analysisState, setAnalysisState] = useState<'IDLE' | 'ANALYZING' | 'SUCCESS' | 'ERROR'>(
    'IDLE',
  );
  async function save(event: FormEvent) {
    event.preventDefault();
    setError('');
    if (!draft.name.trim() || !draft.natural_language_requirements.trim()) {
      setError('Project name and product requirements are required.');
      return;
    }
    if (isDemo) {
      workspace.saveDemoDraft();
      return;
    }
    setBusy(true);
    try {
      await workspace.createProject(draft);
      workspace.notify('Requirements captured as a new saved project. They remain unverified.');
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'Could not capture this draft.');
    } finally {
      setBusy(false);
    }
  }
  async function analyze() {
    if (!draft.natural_language_requirements.trim()) {
      setError('Enter natural-language requirements before analysis.');
      return;
    }
    setError('');
    setAnalysisState('ANALYZING');
    const success = await session.run('Analyzing requirements', (id) =>
      requirementsApi.analyze(id, draft.natural_language_requirements),
    );
    setAnalysisState(success ? 'SUCCESS' : 'ERROR');
  }
  const history = workspace.versions.filter((v) => v.isDemo === isDemo);
  return (
    <>
      {isDemo && <DemoBanner>Saving demo requirements records a session version only.</DemoBanner>}
      <div className="requirements-layout">
        <Panel
          title="Product intent"
          description="Functions, constraints, operating conditions, and unknowns."
          actions={<StatusBadge status="UNVERIFIED" />}
        >
          <form onSubmit={save}>
            <fieldset disabled={busy || session.busy} className="form-grid">
              <label className="form-field">
                Project name
                <input
                  required
                  maxLength={120}
                  value={draft.name}
                  onChange={(e) => updateDraft({ ...draft, name: e.target.value })}
                  placeholder="e.g. Wearable GPS Tracker"
                />
              </label>
              <label className="form-field">
                Project description
                <textarea
                  rows={2}
                  maxLength={4000}
                  value={draft.description}
                  onChange={(e) => updateDraft({ ...draft, description: e.target.value })}
                  placeholder="Product purpose and context"
                />
              </label>
              <label className="form-field requirements-editor">
                Natural-language requirements
                <textarea
                  required
                  rows={15}
                  maxLength={30000}
                  value={draft.natural_language_requirements}
                  onChange={(e) =>
                    updateDraft({ ...draft, natural_language_requirements: e.target.value })
                  }
                  placeholder="Design a low-power wearable panic button supporting LTE Cat-1 bis, GNSS, BLE, USB-C charging and a rechargeable Li-Po battery…"
                />
                <span className="editor-footer">
                  <span>Plain text · engineer-authored intent</span>
                  <span>
                    {draft.natural_language_requirements.length.toLocaleString()} / 30,000
                  </span>
                </span>
              </label>
              <div className="form-actions">
                <Button variant="primary" type="submit" disabled={busy}>
                  <Save size={15} />
                  {busy
                    ? 'Saving…'
                    : workspace.project && !isDemo
                      ? 'Save as new project'
                      : 'Save draft'}
                </Button>
                <span
                  title={
                    isDemo || runtime.demoMode
                      ? 'Analysis needs a live saved project and configured provider'
                      : 'Analyze with the configured provider; results remain unapproved drafts'
                  }
                >
                  <Button
                    disabled={
                      isDemo ||
                      runtime.demoMode ||
                      !workspace.project ||
                      session.loading ||
                      session.busy
                    }
                    onClick={() => void analyze()}
                  >
                    <Sparkles size={15} />
                    {session.pending === 'Analyzing requirements'
                      ? 'Analyzing…'
                      : 'Analyze requirements'}
                  </Button>
                </span>
                <Button variant="ghost" onClick={() => setClearOpen(true)}>
                  <Eraser size={15} />
                  Clear
                </Button>
              </div>
            </fieldset>
          </form>
          {error && (
            <p role="alert" className="form-error">
              {error}
            </p>
          )}
          <div className="engineering-note">
            <FileText size={15} />
            <span>
              {isDemo
                ? 'Changes stay in this demo session.'
                : 'Analyze edited input within this project to preserve its requirements baseline. Save as new project creates an independent workspace; edit project identity in Project Settings.'}
            </span>
          </div>
          {!isDemo && (
            <p role="status" className="muted">
              {analysisState === 'SUCCESS'
                ? 'Analysis complete. Unapproved, unverified drafts are saved for review below.'
                : analysisState === 'ERROR'
                  ? 'Analysis could not be completed in this view. Review the error and reload requirements before retrying.'
                  : analysisState === 'ANALYZING'
                    ? 'Analyzing product requirements with the configured provider…'
                    : 'Analysis idle. Select a saved project and configure an AI provider to begin.'}
            </p>
          )}
          {analysisState === 'SUCCESS' && (
            <Button
              size="small"
              onClick={() =>
                document.getElementById('extraction-review')?.scrollIntoView({ block: 'start' })
              }
            >
              Review extraction
            </Button>
          )}
          <small className="muted">
            Analysis creates unapproved, unverified drafts for this saved project. Review results
            below before continuing.
          </small>
        </Panel>
        <div>
          <Panel
            title="Analysis readiness"
            description="Review product intent before requesting extraction."
          >
            <dl className="detail-dl">
              <div>
                <dt>Provider</dt>
                <dd>
                  {ai.config?.config ? providerNames[ai.config.config.provider] : 'NOT_CONFIGURED'}
                </dd>
              </div>
              <div>
                <dt>Model</dt>
                <dd className="mono">{ai.config?.config?.model || 'NOT_AVAILABLE'}</dd>
              </div>
              <div>
                <dt>Connection</dt>
                <dd>
                  <StatusBadge status={ai.connection} />
                </dd>
              </div>
              <div>
                <dt>Input length</dt>
                <dd>
                  {draft.natural_language_requirements.length.toLocaleString()} / 30,000 characters
                </dd>
              </div>
            </dl>
            <p>
              Include functions, constraints, operating conditions, and known uncertainties.
              Extraction remains unverified until reviewed.
            </p>
            <Link to="/ai-settings">Configure provider</Link> ·{' '}
            <Link to="/engineering-requirements">Open structured requirements</Link> ·{' '}
            <Link to="/project-settings">Edit project identity</Link>
          </Panel>
          <Panel
            title="Requirement history"
            description="Versions captured during this session"
            actions={<History size={16} />}
          >
            <div className="version-list">
              {history.map((version, index) => (
                <details key={version.id} className="version-item">
                  <summary>
                    <History size={14} />
                    <div>
                      <strong>{version.name || 'Untitled draft'}</strong>
                      <small>{formatTime(version.savedAt)}</small>
                    </div>
                    <span className="mono">v{history.length - index}</span>
                  </summary>
                  <div className="version-content">
                    <StatusBadge status={version.isDemo ? 'DEMO_DATA' : 'UNVERIFIED'} />
                    <p>{version.requirements}</p>
                    <Button
                      size="small"
                      onClick={() => {
                        updateDraft({
                          ...draft,
                          name: version.name,
                          description: version.description,
                          natural_language_requirements: version.requirements,
                        });
                        workspace.notify(
                          'Version copied into the editor. Save to capture a new record.',
                        );
                      }}
                    >
                      Load into editor
                    </Button>
                  </div>
                </details>
              ))}
              {!history.length && (
                <div className="empty-small">
                  <History size={22} />
                  <p>No versions captured this session.</p>
                  {workspace.project && (
                    <small>
                      The current saved text is loaded. Persistent version metadata is not provided
                      by the API.
                    </small>
                  )}
                </div>
              )}
            </div>
          </Panel>
          <Panel title="Writing useful requirements" className="mt-4">
            <ul className="guidance-list">
              <li>State required functions and interfaces.</li>
              <li>Include known electrical and environmental limits.</li>
              <li>Separate mandatory constraints from preferences.</li>
              <li>Call out unknown values and uncertainties.</li>
              <li>Keep source documents for evidence review.</li>
            </ul>
          </Panel>
        </div>
      </div>
      {!isDemo && workspace.project && (
        <section id="extraction-review" aria-label="Extraction review" className="page-content">
          <RequirementWorkbench
            session={session}
            onLoadSource={(text) => updateDraft({ ...draft, natural_language_requirements: text })}
          />
        </section>
      )}
      <DetailPanel
        modal
        open={clearOpen}
        onOpenChange={setClearOpen}
        title="Clear the requirements editor?"
        description="Only the current session draft is cleared; previously captured records remain saved."
        footer={
          <>
            <Button onClick={() => setClearOpen(false)}>Cancel</Button>
            <Button
              variant="danger"
              onClick={() => {
                updateDraft({ name: '', description: '', natural_language_requirements: '' });
                setClearOpen(false);
              }}
            >
              Clear editor
            </Button>
          </>
        }
      >
        <p>Unsaved text will be removed from the editor.</p>
      </DetailPanel>
    </>
  );
}
