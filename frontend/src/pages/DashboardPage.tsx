import { useState } from 'react';
import { Link } from 'react-router-dom';
import {
  ArrowRight,
  CheckCircle2,
  ChevronDown,
  FileText,
  FlaskConical,
  Sparkles,
} from 'lucide-react';
import { useAi } from '../hooks/ai-context';
import { useWorkspace } from '../hooks/workspace-context';
import { DEMO_PROJECT_ID } from '../data/demo/workspace';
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
  const { next, statuses, loading: progressLoading } = useStageProgress();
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
      <section className="next-step" aria-label="Next step">
        {next ? (
          <>
            <div>
              <span className="next-step-label">Your next step</span>
              <h2>{next.action}</h2>
              <p>{next.why}</p>
              <p className="next-step-detail">{next.detail}</p>
            </div>
            <Button asChild variant="primary" size="large">
              <Link to={next.path}>
                Continue
                <ArrowRight size={18} aria-hidden="true" />
              </Link>
            </Button>
          </>
        ) : progressLoading ? (
          <p role="status">Checking your progress…</p>
        ) : statuses.length && done === required.length ? (
          <>
            <div>
              <span className="next-step-label">
                <CheckCircle2 size={16} aria-hidden="true" /> All stages are finished
              </span>
              <h2>Download your final package</h2>
              <p>Review it with your team before you start the schematic and layout.</p>
            </div>
            <Button asChild variant="primary" size="large">
              <Link to="/final-engineering-package">
                Open the package
                <ArrowRight size={18} aria-hidden="true" />
              </Link>
            </Button>
          </>
        ) : (
          <div>
            <h2>Your progress could not be read</h2>
            <p>Some project data did not load. Open a stage below to see the details.</p>
          </div>
        )}
      </section>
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
  return (
    <>
      <section className="welcome">
        <h2>Welcome. Let’s plan your PCB.</h2>
        <p>
          Describe your product. The app then guides you through 8 stages, from requirements to a
          final engineering package. You make every decision.
        </p>
        <Button asChild variant="primary" size="large">
          <Link to="/requirements">
            <FileText size={18} aria-hidden="true" />
            Describe your product
          </Link>
        </Button>
      </section>
      <div className="welcome-options">
        <Panel title="Connect AI (optional)">
          <p>
            {ai.config?.config
              ? 'An AI model is set up. It can draft requirements from your text.'
              : 'With your own API key, AI can draft requirements from your text. You can also add them yourself.'}
          </p>
          <Button asChild>
            <Link to="/ai-settings">
              <Sparkles size={16} aria-hidden="true" />
              {ai.config?.config ? 'Check the AI connection' : 'Connect AI'}
            </Link>
          </Button>
        </Panel>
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
