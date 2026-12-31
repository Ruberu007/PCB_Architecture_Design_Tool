import { useState } from 'react';
import { Link } from 'react-router-dom';
import { Check, ChevronDown, FileText, FlaskConical, Sparkles } from 'lucide-react';
import { useAi } from '../hooks/ai-context';
import { useWorkspace } from '../hooks/workspace-context';
import { DEMO_PROJECT_ID } from '../data/demo/workspace';
import { AssistantPanel } from '../assistant/AssistantPanel';
import { Button } from '../components/common/Button';
import { Panel } from '../components/common/Panel';
import { DemoBanner } from '../components/engineering/DemoBoundary';
import { StageMark } from '../components/engineering/StageMark';
import { useStageProgress } from '../progress/progress-context';
import { stageGuides, stageStateLabels } from '../progress/stages';
import { navigation, workflowGroups } from '../routes/navigation';
import { DashboardDetails } from './DashboardDetails';

/** Home: what to do next, where the project is, and the detailed numbers only on request. */
export function DashboardPage() {
  const { project, isDemo, loading, error } = useWorkspace();
  const { statuses } = useStageProgress();
  const [details, setDetails] = useState(false);
  if (isDemo)
    return (
      <>
        <DemoBanner />
        <StageList />
        <DashboardDetails />
      </>
    );
  if (!project) {
    if (loading) return <p role="status">Loading your projects…</p>;
    return error ? null : <Welcome />;
  }
  const required = statuses.filter((s) => s.state !== 'optional');
  const done = required.filter((s) => s.state === 'done').length;
  return (
    <>
      <AssistantPanel />
      <StageList done={done} total={required.length} />
      <section>
        <Button
          aria-expanded={details}
          aria-controls="project-details"
          onClick={() => setDetails(!details)}
        >
          <ChevronDown size={16} aria-hidden="true" className={details ? 'rotate-180' : ''} />
          {details ? 'Hide detailed numbers' : 'Show detailed numbers'}
        </Button>
        <div id="project-details" className="page-content mt-4">
          {details && <DashboardDetails />}
        </div>
      </section>
    </>
  );
}

function StageList({ done, total }: { done?: number; total?: number }) {
  const { statuses } = useStageProgress();
  return (
    <Panel
      title="All stages"
      description={
        total ? `${done} of ${total} steps are finished.` : 'The eight stages from idea to package.'
      }
    >
      {!!total && (
        <progress className="stage-progress" value={done} max={total}>
          {done} of {total}
        </progress>
      )}
      <ol className="stage-list">
        {workflowGroups
          .filter((group) => stageGuides.some((guide) => group.paths.includes(guide.path)))
          .map((group) => (
            <li key={group.label}>
              <h3>{group.label}</h3>
              {group.paths.map((path) => {
                const state = statuses.find((s) => s.path === path)?.state;
                return (
                  <Link
                    key={path}
                    to={path}
                    className={`stage-row ${state ? `stage-row-${state}` : ''}`}
                  >
                    <StageMark state={state} />
                    <span>{navigation.find((item) => item.path === path)?.label}</span>
                    {state && state !== 'locked' && (
                      <small aria-hidden="true">{stageStateLabels[state]}</small>
                    )}
                  </Link>
                );
              })}
            </li>
          ))}
      </ol>
    </Panel>
  );
}

function Welcome() {
  const ai = useAi();
  const { projects, selectProject } = useWorkspace();
  const connected = !!ai.config?.config;
  return (
    <>
      <section className="welcome">
        <h2>Welcome. Let’s plan your PCB.</h2>
        <p>
          You describe the product. The AI does the work in 8 stages, from the requirements to the
          final engineering package. You check each result and approve it.
        </p>
        <ol className="welcome-steps">
          <li className={connected ? 'welcome-done' : ''}>
            <span>{connected ? <Check size={18} aria-label="Done" /> : 1}</span>
            <div>
              <strong>Connect your AI model</strong>
              <p>
                {connected
                  ? `Connected: ${ai.config!.config!.model}`
                  : 'You need an API key from OpenAI, Claude, Gemini or another service. Ollama on your computer needs no key.'}
              </p>
            </div>
            <Button asChild variant={connected ? 'secondary' : 'primary'}>
              <Link to="/ai-settings">
                <Sparkles size={16} aria-hidden="true" />
                {connected ? 'Change' : 'Connect AI'}
              </Link>
            </Button>
          </li>
          <li>
            <span>2</span>
            <div>
              <strong>Describe your product</strong>
              <p>Write in your own words. The AI starts from this text.</p>
            </div>
            <Button asChild variant={connected ? 'primary' : 'secondary'}>
              <Link to="/requirements">
                <FileText size={16} aria-hidden="true" />
                Describe your product
              </Link>
            </Button>
          </li>
          <li>
            <span>3</span>
            <div>
              <strong>Check and approve</strong>
              <p>The AI stops after each stage and shows you what it prepared.</p>
            </div>
          </li>
        </ol>
      </section>
      <div className="welcome-options">
        <Panel title="Look at an example">
          <p>Open a demo project with sample data. You cannot break anything in it.</p>
          <Button onClick={() => selectProject(DEMO_PROJECT_ID)}>
            <FlaskConical size={16} aria-hidden="true" />
            Open the demo
          </Button>
        </Panel>
        {projects.length > 0 && (
          <Panel title="Open a saved project">
            <ul className="project-list">
              {projects.slice(0, 5).map((p) => (
                <li key={p.id}>
                  <button className="text-button" onClick={() => selectProject(p.id)}>
                    {p.name}
                  </button>
                </li>
              ))}
            </ul>
          </Panel>
        )}
      </div>
    </>
  );
}
