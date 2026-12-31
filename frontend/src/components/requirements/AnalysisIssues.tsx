import { useState } from 'react';
import type { RequirementSession } from '../../hooks/useRequirementWorkspace';
import type { RequirementIssue } from '../../types/requirements';
import { requirementsApi } from '../../api/requirements';
import { Panel } from '../common/Panel';
import { StatusBadge } from '../common/StatusBadge';
import { Button } from '../common/Button';
import { DetailPanel } from '../common/DetailPanel';
import { newRequirement } from '../../types/requirements';
import { RequirementForm } from './RequirementForm';
export function AnalysisIssues({ session }: { session: RequirementSession }) {
  const [answering, setAnswering] = useState<RequirementIssue | null>(null);
  const [answer, setAnswer] = useState('');
  const [assumption, setAssumption] = useState<RequirementIssue | null>(null);
  const groups = [
    ['Missing information', session.data.missing_information],
    ['Unclear points', session.data.ambiguities],
    ['AI assumptions', session.data.assumptions],
  ] as const;
  async function saveAnswer(analyze: boolean) {
    if (!answering || !answer.trim()) return;
    const issue = answering;
    const text = answer.trim();
    const saved = await session.run('Saving clarification', (id) =>
      requirementsApi.issue(id, issue.id, 'ANSWERED', text),
    );
    if (saved) {
      setAnswering(null);
      if (analyze) {
        const original =
          session.data.analyses.find((a) => a.id === issue.analysis_id)?.source_text || '';
        await session.run('Analyzing requirements', (id) =>
          requirementsApi.analyze(
            id,
            `${original}\nEngineer clarification for "${issue.question}": ${text}`,
          ),
        );
      }
    }
  }
  const nothing = !session.data.conflicts.length && groups.every(([, items]) => !items.length);
  if (nothing)
    return (
      <p className="muted">
        No open questions or conflicts were found. The AI lists missing information here after an
        analysis.
      </p>
    );
  return (
    <>
      {groups
        .filter(([, items]) => items.length)
        .map(([title, items]) => (
          <Panel
            key={title}
            title={title}
            description={
              title === 'AI assumptions'
                ? 'The AI assumed these points. Accept one to create a draft requirement, or reject it.'
                : 'Answer these questions to make the requirements complete. Answers are saved.'
            }
          >
            {
              <div className="missing-list">
                {items.map((issue) => (
                  <article key={issue.id} className="missing-item">
                    <div className="inline-badges">
                      <StatusBadge status={issue.importance} />
                      <StatusBadge status={issue.status} />
                      <span className="mono">{issue.category}</span>
                    </div>
                    <h3>{issue.question}</h3>
                    <p>{issue.reason}</p>
                    {issue.source_text && (
                      <blockquote className="requirement-source">{issue.source_text}</blockquote>
                    )}
                    {issue.answer && (
                      <p>
                        <strong>Engineer answer:</strong> {issue.answer}
                      </p>
                    )}
                    <div className="card-actions">
                      {issue.kind === 'ASSUMPTION' ? (
                        <>
                          <Button
                            size="small"
                            disabled={session.busy || issue.status !== 'OPEN'}
                            onClick={() => setAssumption(issue)}
                          >
                            Accept as requirement / Edit
                          </Button>
                          <Button
                            size="small"
                            disabled={session.busy || issue.status !== 'OPEN'}
                            onClick={() =>
                              void session.run('Rejecting assumption', (id) =>
                                requirementsApi.issue(id, issue.id, 'REJECTED'),
                              )
                            }
                          >
                            Reject assumption
                          </Button>
                        </>
                      ) : (
                        <>
                          <Button
                            size="small"
                            disabled={session.busy || issue.status === 'ACCEPTED'}
                            onClick={() => {
                              setAnswering(issue);
                              setAnswer(issue.answer || '');
                            }}
                          >
                            Answer
                          </Button>
                          <Button
                            size="small"
                            disabled={session.busy || issue.status === 'DISMISSED'}
                            onClick={() =>
                              void session.run('Dismissing item', (id) =>
                                requirementsApi.issue(id, issue.id, 'DISMISSED'),
                              )
                            }
                          >
                            Dismiss
                          </Button>
                          <Button
                            size="small"
                            disabled={session.busy || issue.status === 'NOT_APPLICABLE'}
                            onClick={() =>
                              void session.run('Updating item', (id) =>
                                requirementsApi.issue(id, issue.id, 'NOT_APPLICABLE'),
                              )
                            }
                          >
                            Mark not applicable
                          </Button>
                        </>
                      )}
                    </div>
                  </article>
                ))}
              </div>
            }
          </Panel>
        ))}
      {session.data.conflicts.length > 0 && (
        <Panel
          title="Requirement conflicts"
          description="These requirements do not agree. Edit or reject one of them."
        >
          {session.data.conflicts.map((conflict) => (
            <article key={conflict.id} className="missing-item">
              <div className="inline-badges">
                <StatusBadge status="CONFLICTING" />
                <StatusBadge status={conflict.method} />
              </div>
              <h3>{conflict.requirement_ids.join(' ↔ ')}</h3>
              <p>{conflict.reason}</p>
            </article>
          ))}
        </Panel>
      )}
      {answering && (
        <DetailPanel
          modal
          open
          onOpenChange={(open) => {
            if (!open && !session.busy) setAnswering(null);
          }}
          title="Answer engineering clarification"
          description={answering.question}
        >
          {session.error && (
            <p role="alert" className="form-error">
              {session.error}
            </p>
          )}
          <form
            className="form-grid"
            onSubmit={(e) => {
              e.preventDefault();
              void saveAnswer(false);
            }}
          >
            <label className="form-field">
              Engineer answer
              <textarea
                required
                rows={4}
                maxLength={4000}
                value={answer}
                onChange={(e) => setAnswer(e.target.value)}
                disabled={session.busy}
              />
            </label>
            <p className="muted">
              Re-analysis appends a new draft extraction. Existing requirements and approvals stay
              intact; review possible duplicates before approving.
            </p>
            <div className="form-actions">
              <Button type="submit" disabled={session.busy || !answer.trim()}>
                Save answer
              </Button>
              <Button
                disabled={session.busy || !answer.trim()}
                onClick={() => void saveAnswer(true)}
              >
                Save and analyze clarification
              </Button>
            </div>
          </form>
        </DetailPanel>
      )}
      {assumption && (
        <RequirementForm
          initial={{
            ...newRequirement,
            category: assumption.category,
            title: assumption.question.slice(0, 160),
            description: assumption.reason,
          }}
          title="Create a requirement from this AI assumption"
          description="Original analysis, source text, and AI-inferred origin are preserved. The new requirement remains unapproved and unverified."
          busy={session.busy}
          serverError={session.error}
          onClose={() => setAssumption(null)}
          onSave={(content) =>
            session.run('Accepting assumption', (id) =>
              requirementsApi.accept(id, assumption.id, content),
            )
          }
        />
      )}
    </>
  );
}
