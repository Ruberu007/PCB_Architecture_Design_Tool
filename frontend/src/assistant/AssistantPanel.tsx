import { useEffect, useState } from 'react';
import { Link, useLocation } from 'react-router-dom';
import { AlertTriangle, ArrowRight, CheckCircle2, LoaderCircle, Sparkles } from 'lucide-react';
import { Button } from '../components/common/Button';
import { useAi } from '../hooks/ai-context';
import { useStageProgress } from '../progress/progress-context';
import { guideFor } from '../progress/stages';
import { navigation } from '../routes/navigation';
import { useAssistant } from './assistant-context';
import { DraftReview } from './DraftReview';

const labelOf = (path: string) => navigation.find((item) => item.path === path)?.label || '';

/** Home: what the AI does now, and what the person must approve. */
export function AssistantPanel() {
  const ai = useAi();
  const assistant = useAssistant();
  const { next, statuses, loading } = useStageProgress();
  const { phase, path, text, draft } = assistant;
  const required = statuses.filter((s) => s.state !== 'optional');
  const finished = !!required.length && required.every((s) => s.state === 'done');

  if (phase === 'waiting' && draft)
    return (
      <section className="next-step" aria-label="Next step">
        <DraftReview
          key={`${path}-${draft.title}`}
          draft={draft}
          path={path}
          onApprove={assistant.approve}
        />
      </section>
    );
  if (phase === 'working' || phase === 'saving')
    return (
      <section className="next-step" aria-label="Next step">
        <div role="status">
          <span className="next-step-label">
            <LoaderCircle size={16} className="spin" aria-hidden="true" />
            {phase === 'saving' ? 'Saving' : 'The AI is working'}: {labelOf(path)}
          </span>
          <h2>{text}</h2>
          <p>
            One AI answer can take up to two minutes. You can open other pages.{' '}
            <Seconds key={`${path}${text}`} />
          </p>
        </div>
        {phase === 'working' && <Button onClick={assistant.cancel}>Stop</Button>}
      </section>
    );
  if (phase === 'stopped' || phase === 'failed')
    return (
      <section className="next-step next-step-problem" aria-label="Next step">
        <div role="alert">
          <span className="next-step-label">
            <AlertTriangle size={16} aria-hidden="true" />
            {phase === 'failed' ? 'This step did not work' : 'The AI needs your help'}:{' '}
            {labelOf(path)}
          </span>
          <h2>{phase === 'failed' ? 'Please try again' : 'Something is missing'}</h2>
          <p>{text}</p>
        </div>
        <Button variant="primary" size="large" onClick={() => assistant.start()}>
          Try again
        </Button>
        <Button asChild>
          <Link to={path}>Open this stage</Link>
        </Button>
        {phase === 'failed' && (
          <Button asChild variant="ghost">
            <Link to="/ai-settings">Check the AI connection</Link>
          </Button>
        )}
      </section>
    );
  if (phase === 'finished' || finished)
    return (
      <section className="next-step" aria-label="Next step">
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
      </section>
    );
  if (!next)
    return (
      <section className="next-step" aria-label="Next step">
        {loading ? (
          <p role="status">Checking your progress…</p>
        ) : (
          <div>
            <h2>Your progress could not be read</h2>
            <p>Some project data did not load. Open a stage below to see the details.</p>
          </div>
        )}
      </section>
    );
  const connected = !!ai.config?.config;
  return (
    <section className="next-step" aria-label="Next step">
      <div>
        <span className="next-step-label">Your next step</span>
        <h2>{connected || ai.loading ? next.action : 'Connect your AI model'}</h2>
        <p>
          {connected || ai.loading
            ? 'The AI does the work in this stage. You check the result and approve it.'
            : 'The AI does the work in every stage. You only check and approve.'}
        </p>
        {(connected || ai.loading) && <p className="next-step-detail">{next.detail}</p>}
      </div>
      {connected ? (
        <Button variant="primary" size="large" onClick={() => assistant.start()}>
          <Sparkles size={18} aria-hidden="true" />
          Let the AI do it
        </Button>
      ) : (
        !ai.loading && (
          <Button asChild variant="primary" size="large">
            <Link to="/ai-settings">
              <Sparkles size={18} aria-hidden="true" />
              Connect AI
            </Link>
          </Button>
        )
      )}
      <Button asChild variant="ghost">
        <Link to={next.path}>Do it by hand</Link>
      </Button>
    </section>
  );
}

function Seconds() {
  const [seconds, setSeconds] = useState(0);
  useEffect(() => {
    const timer = window.setInterval(() => setSeconds((v) => v + 1), 1000);
    return () => window.clearInterval(timer);
  }, []);
  return seconds > 4 ? <span aria-hidden="true">{seconds} s</span> : null;
}

/** On every other page: a short line that the AI is working or waits for a decision. */
export function AssistantBar() {
  const { pathname } = useLocation();
  const ai = useAi();
  const assistant = useAssistant();
  const { statuses } = useStageProgress();
  // Home shows the full panel. The description page has its own start button.
  if (pathname === '/' || (pathname === '/requirements' && assistant.phase === 'idle')) return null;
  const { phase, path, text, draft } = assistant;
  const here = statuses.find((s) => s.path === pathname)?.state === 'current';
  if (phase === 'finished' || (phase === 'idle' && !(here && ai.config?.config))) return null;
  const guide = guideFor(pathname);
  return (
    <aside className="assistant-bar" aria-label="AI assistant">
      <Sparkles size={18} aria-hidden="true" />
      <span role="status">
        {phase === 'idle'
          ? `The AI can do this stage for you: ${guide?.action.toLowerCase()}.`
          : phase === 'waiting'
            ? `Waiting for your approval: ${draft?.title}`
            : phase === 'stopped' || phase === 'failed'
              ? `${labelOf(path)}: ${text}`
              : `The AI is working. ${labelOf(path)}: ${text}`}
      </span>
      <Button asChild size="small" variant="primary">
        <Link to="/" onClick={() => phase === 'idle' && assistant.start()}>
          {phase === 'idle' ? 'Let the AI do it' : phase === 'waiting' ? 'Review' : 'Open'}
        </Link>
      </Button>
    </aside>
  );
}
