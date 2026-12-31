import { useMemo, useRef, useState, type ReactNode } from 'react';
import { useWorkspace } from '../hooks/workspace-context';
import { AssistantContext, idle, type AssistantState } from './assistant-context';
import { checkRunners } from './checks';
import { designRunners } from './design';
import { partRunners } from './parts';

/** Order of work. Every runner uses the normal project routes, so the backend rules still apply. */
const runners = [...designRunners, ...partRunners, ...checkRunners];
const reason = (cause: unknown) =>
  cause instanceof Error ? cause.message : 'The step failed. Nothing was approved.';

/** Prepares one stage after the other and waits for the person before every approval. */
export function AssistantProvider({ children }: { children: ReactNode }) {
  const { project } = useWorkspace();
  const projectId = project?.id || '';
  const [state, setState] = useState<AssistantState>(idle);
  /** Raised to make a running job stop before its next step. */
  const job = useRef(0);
  const tried = useRef(new Set<string>());

  const value = useMemo(() => {
    const visible = state.projectId === projectId ? state : idle;
    async function run(id: string) {
      const mine = ++job.current;
      const active = () => job.current === mine;
      const show = (next: Partial<AssistantState>) => {
        if (active()) setState({ ...idle, projectId: id, ...next });
      };
      let path = '';
      try {
        for (const runner of runners) {
          path = runner.path;
          show({ phase: 'working', path, text: 'Checking this stage' });
          const outcome = await runner.prepare({
            projectId: id,
            tried: tried.current,
            say: (text) => {
              if (!active()) throw new Error('Stopped');
              show({ phase: 'working', path, text });
            },
          });
          if (!active()) return;
          if (outcome.kind === 'stop')
            return show({ phase: 'stopped', path, text: outcome.message });
          if (outcome.kind === 'draft')
            return show({ phase: 'waiting', path, draft: outcome.draft });
        }
        show({ phase: 'finished' });
      } catch (cause) {
        show({ phase: 'failed', path, text: reason(cause) });
      }
    }
    return {
      ...visible,
      start: (id = projectId) => {
        if (!id) return;
        tried.current = new Set();
        void run(id);
      },
      approve: (accepted: Set<string>, actor: string) => {
        const { draft, path } = visible;
        if (!draft || visible.phase !== 'waiting') return;
        const mine = ++job.current;
        const say = (text: string) => {
          if (job.current === mine) setState({ ...idle, projectId, phase: 'saving', path, text });
        };
        say('Saving your decision');
        draft
          .save(accepted, actor, say)
          .then(() => {
            if (job.current === mine) return run(projectId);
          })
          .catch((cause) => {
            if (job.current === mine)
              setState({ ...idle, projectId, phase: 'failed', path, text: reason(cause) });
          });
      },
      cancel: () => {
        job.current += 1;
        setState(idle);
      },
    };
  }, [state, projectId]);
  return <AssistantContext.Provider value={value}>{children}</AssistantContext.Provider>;
}
