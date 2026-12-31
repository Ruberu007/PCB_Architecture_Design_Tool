import { Link, useNavigate } from 'react-router-dom';
import { useAssistant } from '../assistant/assistant-context';
import { useAi } from '../hooks/ai-context';
import { useState, type FormEvent } from 'react';
import { Copy, Save, Sparkles, Eraser, History } from 'lucide-react';
import { useWorkspace } from '../hooks/workspace-context';
import { Panel } from '../components/common/Panel';
import { Button } from '../components/common/Button';
import { StatusBadge } from '../components/common/StatusBadge';
import { DemoBanner } from '../components/engineering/DemoBoundary';
import { DetailPanel } from '../components/common/DetailPanel';
import { useRequirementWorkspace } from '../hooks/useRequirementWorkspace';
import { requirementsApi } from '../api/requirements';
import { RequirementWorkbench } from '../components/requirements/RequirementWorkbench';
import { formatTime } from '../utils/format';
export function RequirementsPage() {
  const ai = useAi();
  const workspace = useWorkspace();
  const session = useRequirementWorkspace();
  const assistant = useAssistant();
  const navigate = useNavigate();
  const { draft, updateDraft, isDemo } = workspace;
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState('');
  const [clearOpen, setClearOpen] = useState(false);
  const [analysisState, setAnalysisState] = useState<'IDLE' | 'ANALYZING' | 'SUCCESS' | 'ERROR'>(
    'IDLE',
  );
  const saved = !isDemo && !!workspace.project;
  const aiReady = !!ai.config?.config;
  const missing = () =>
    !draft.name.trim() || !draft.natural_language_requirements.trim()
      ? 'Enter a project name and describe the product first.'
      : '';
  async function store(action: () => Promise<unknown>, message: string) {
    const problem = missing();
    setError(problem);
    if (problem) return false;
    setBusy(true);
    try {
      await action();
      if (message) workspace.notify(message);
      return true;
    } catch (cause) {
      setError(cause instanceof Error ? cause.message : 'The project could not be saved.');
      return false;
    } finally {
      setBusy(false);
    }
  }
  const saveChanges = (message: string) =>
    store(
      () =>
        workspace.updateProject(draft.name, draft.description, draft.natural_language_requirements),
      message,
    );
  function save(event: FormEvent) {
    event.preventDefault();
    if (isDemo) {
      setError(missing());
      if (!missing()) workspace.saveDemoDraft();
    } else if (saved) void saveChanges('Changes saved.');
    else
      void store(
        async () => {
          const project = await workspace.createProject(draft);
          if (!aiReady) return;
          assistant.start(project.id);
          navigate('/');
        },
        aiReady ? '' : 'Project created. Next, connect your AI model.',
      );
  }
  const copy = () =>
    store(
      () =>
        workspace.createProject({ ...draft, name: `${draft.name.trim()} (copy)`.slice(0, 120) }),
      'Copy created and opened. It has the same description and no requirements yet.',
    );
  async function analyze() {
    // The analyzed text and the saved project text must stay the same.
    if (workspace.draftChanged && !(await saveChanges(''))) return;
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
      {isDemo && (
        <DemoBanner>This is a demo. Changes are kept only until you reload the page.</DemoBanner>
      )}
      <div className="requirements-layout">
        <Panel
          title="What are you building?"
          description="Use your own words. Short sentences are fine."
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
                Short description (optional)
                <textarea
                  rows={2}
                  maxLength={4000}
                  value={draft.description}
                  onChange={(e) => updateDraft({ ...draft, description: e.target.value })}
                  placeholder="One or two sentences about the product"
                />
              </label>
              <label className="form-field requirements-editor">
                What must the product do?
                <textarea
                  required
                  rows={12}
                  maxLength={30000}
                  value={draft.natural_language_requirements}
                  onChange={(e) =>
                    updateDraft({ ...draft, natural_language_requirements: e.target.value })
                  }
                  placeholder="Design a low-power wearable panic button supporting LTE Cat-1 bis, GNSS, BLE, USB-C charging and a rechargeable Li-Po battery…"
                />
                <span className="editor-footer">
                  <span>
                    {saved && workspace.draftChanged ? 'You have unsaved changes' : 'Plain text'}
                  </span>
                  <span>
                    {draft.natural_language_requirements.length.toLocaleString()} / 30,000
                  </span>
                </span>
              </label>
              <div className="form-actions">
                {saved && !workspace.draftChanged ? (
                  <Button
                    variant="primary"
                    disabled={!aiReady || session.loading || session.busy}
                    onClick={() => void analyze()}
                  >
                    <Sparkles size={16} />
                    {session.pending === 'Analyzing requirements'
                      ? 'Analyzing…'
                      : 'Analyze requirements'}
                  </Button>
                ) : (
                  <Button variant="primary" type="submit" disabled={busy}>
                    <Save size={16} />
                    {busy
                      ? 'Saving…'
                      : saved
                        ? 'Save changes'
                        : isDemo
                          ? 'Save draft'
                          : aiReady
                            ? 'Create project and start the AI'
                            : 'Create project'}
                  </Button>
                )}
                {saved && workspace.draftChanged && (
                  <Button
                    disabled={!aiReady || session.loading || session.busy}
                    onClick={() => void analyze()}
                  >
                    <Sparkles size={16} />
                    Save and analyze
                  </Button>
                )}
                {saved && (
                  <Button variant="ghost" onClick={() => void copy()}>
                    <Copy size={16} />
                    Make a copy
                  </Button>
                )}
                <Button variant="ghost" onClick={() => setClearOpen(true)}>
                  <Eraser size={16} />
                  Clear text
                </Button>
              </div>
            </fieldset>
          </form>
          {error && (
            <p role="alert" className="form-error">
              {error}
            </p>
          )}
          {!isDemo && !aiReady && !ai.loading && (
            <div className="engineering-note">
              <strong>AI is not connected.</strong> <Link to="/ai-settings">Connect AI</Link>, so
              that it can write the requirements from this text. By hand, use the{' '}
              <Link to="/engineering-requirements">requirement list</Link>.
            </div>
          )}
          {analysisState !== 'IDLE' && (
            <p role="status">
              {analysisState === 'SUCCESS'
                ? 'Done. Review the draft requirements below.'
                : analysisState === 'ERROR'
                  ? 'The analysis did not finish. Read the message below, then try again.'
                  : 'The AI is reading your text. This can take up to two minutes.'}
            </p>
          )}
          {analysisState === 'SUCCESS' && (
            <Button
              size="small"
              onClick={() =>
                document.getElementById('extraction-review')?.scrollIntoView({ block: 'start' })
              }
            >
              Review draft requirements
            </Button>
          )}
        </Panel>
        <div>
          <Panel title="Tips for a good description">
            <ul className="guidance-list">
              <li>List the main functions, for example GPS, Bluetooth or a sensor.</li>
              <li>Add limits you know: battery life, size, temperature, voltage.</li>
              <li>Say what is a must and what is only nice to have.</li>
              <li>Write “not decided yet” for unknown values. Do not guess.</li>
            </ul>
            {!isDemo && (
              <p className="mt-4">
                <strong>AI model:</strong> {ai.config?.config?.model || 'not connected'}
                {' · '}
                <Link to="/ai-settings">{aiReady ? 'Change' : 'Connect AI'}</Link>
              </p>
            )}
          </Panel>
          {history.length > 0 && (
            <Panel
              title="Earlier versions"
              description="Kept until you reload the page"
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
                          workspace.notify('Earlier text copied into the editor. Save to keep it.');
                        }}
                      >
                        Load into editor
                      </Button>
                    </div>
                  </details>
                ))}
              </div>
            </Panel>
          )}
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
        title="Clear the text?"
        description="Your saved project does not change until you save."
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
              Clear text
            </Button>
          </>
        }
      >
        <p>Unsaved text in the editor will be removed.</p>
      </DetailPanel>
    </>
  );
}
