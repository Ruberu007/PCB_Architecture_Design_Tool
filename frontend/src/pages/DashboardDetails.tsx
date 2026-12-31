import { plain } from '../utils/format';
import { useTraceabilityWorkspace } from '../hooks/useTraceabilityWorkspace';
import { useCompletenessWorkspace } from '../hooks/useCompletenessWorkspace';
import { useVerificationWorkspace } from '../hooks/useVerificationWorkspace';
import { useSelectionWorkspace } from '../hooks/useSelectionWorkspace';
import { useComponentsWorkspace } from '../hooks/useComponentsWorkspace';
import { ComponentSummary } from '../components/components/ComponentSummary';
import { usePowerWorkspace } from '../hooks/usePowerWorkspace';
import { PowerSummary } from '../components/power/PowerSummary';
import { useFunctionalWorkspace } from '../hooks/useFunctionalWorkspace';
import { useComparisonWorkspace } from '../hooks/useComparisonWorkspace';
import { FunctionalSummary } from '../components/functional/FunctionalSummary';
import { ComparisonSummary } from '../components/comparison/ComparisonSummary';
import { ArrowRight, AlertTriangle, FileCheck2 } from 'lucide-react';
import { Link } from 'react-router-dom';
import { useRequirementWorkspace } from '../hooks/useRequirementWorkspace';
import { useWorkspace } from '../hooks/workspace-context';
import {
  demoArchitectures,
  demoBlocks,
  demoComponents,
  demoMissing,
  demoVerification,
} from '../data/demo/workspace';
import { Metric, Panel } from '../components/common/Panel';
import { StatusBadge } from '../components/common/StatusBadge';
/** Every stored count and summary. Opened from the home page on request. */
export function DashboardDetails() {
  const live = useRequirementWorkspace();
  const liveCount =
    live.projectId && !live.loading && !live.error ? live.data.requirements.length : '—';
  const { project, isDemo, requirements, selectedArchitectureId, decisions } = useWorkspace();
  const comparison = useComparisonWorkspace(isDemo ? null : project?.id || null);
  const functional = useFunctionalWorkspace(isDemo ? null : project?.id || null);
  const selection = useSelectionWorkspace(isDemo ? null : project?.id || null);
  const components = useComponentsWorkspace(isDemo ? null : project?.id || null);
  const power = usePowerWorkspace(isDemo ? null : project?.id || null);
  const traceability = useTraceabilityWorkspace(isDemo ? null : project?.id || null);
  const completeness = useCompletenessWorkspace(isDemo ? null : project?.id || null);
  const verification = useVerificationWorkspace(isDemo ? null : project?.id || null);
  const selected = Object.values(decisions).filter((v) => v === 'SELECTED_BY_HUMAN').length;
  const architecture = demoArchitectures.find((v) => v.id === selectedArchitectureId);
  const selectedBlocks = new Set(
    demoComponents.filter((c) => decisions[c.id] === 'SELECTED_BY_HUMAN').map((c) => c.blockId),
  );
  return (
    <>
      {!isDemo && (
        <Panel
          title="Project numbers"
          description="Counts of saved records. They do not prove that real hardware works."
        >
          <div className="metrics-row">
            <Metric label="Total requirements" value={liveCount} />
            <Metric
              label="Approved requirements"
              value={
                !live.projectId || live.error || live.loading
                  ? '—'
                  : live.data.requirements.filter((r) => r.review_status === 'APPROVED').length
              }
            />
            <Metric
              label="Selected part types"
              value={selection.data?.validation.summary.component_types ?? '—'}
            />
            <Metric
              label="Checks failed"
              value={verification.data ? verification.data.coverage.fail : '—'}
            />
            <Metric
              label="Approved functional blocks"
              value={
                !project || functional.loading || functional.error
                  ? '—'
                  : functional.data.blocks.filter((block) => block.status === 'APPROVED').length
              }
            />
            <Metric label="Checks passed" value={verification.data?.coverage.pass ?? '—'} />
            <Metric
              label="Not verified yet"
              value={verification.data?.coverage.not_verified ?? '—'}
            />
            <Metric
              label="Traceable requirements"
              value={
                traceability.data
                  ? `${traceability.data.assessment.coverage.traceable}/${traceability.data.assessment.coverage.approved_requirements}`
                  : '—'
              }
            />
            <Metric
              label="Critical missing hardware"
              value={completeness.data?.metrics.open_critical ?? '—'}
            />
          </div>
        </Panel>
      )}
      {!isDemo && project && (
        <Panel title="Missing hardware check">
          {completeness.error ? (
            <p role="alert">{completeness.error}</p>
          ) : completeness.data ? (
            <>
              <StatusBadge status={completeness.data.metrics.status} />
              <p>
                Confirmed missing: {completeness.data.metrics.confirmed_missing} · Unverified
                dependencies: {completeness.data.metrics.unverified_dependencies} · Critical open:{' '}
                {completeness.data.metrics.open_critical} · Resolved findings:{' '}
                {completeness.data.metrics.resolved}
              </p>
              <p>
                Baseline:{' '}
                {plain(completeness.data.baselines.at(-1)?.approval_status || 'Not approved')}
              </p>
            </>
          ) : (
            <p>Loading assessment…</p>
          )}
          <Link to="/verification?view=completeness">Review hardware completeness</Link>
        </Panel>
      )}
      {!isDemo && project && (
        <Panel title="Traceability">
          {traceability.error ? (
            <p role="alert">{traceability.error}</p>
          ) : traceability.data ? (
            <>
              <p>
                Current coverage: {traceability.data.assessment.coverage.traceable}/
                {traceability.data.assessment.coverage.approved_requirements} · Untraceable:{' '}
                {traceability.data.assessment.coverage.untraceable} · Orphan components:{' '}
                {traceability.data.assessment.coverage.orphan_components} · Broken links:{' '}
                {traceability.data.assessment.coverage.broken_links} · Stale links:{' '}
                {traceability.data.assessment.coverage.stale_links} · Open issues:{' '}
                {traceability.data.assessment.coverage.open_issues}
              </p>
              <p>
                Baseline:{' '}
                {plain(traceability.data.baselines.at(-1)?.approval_status || 'Not approved')}
              </p>
            </>
          ) : (
            <p>Loading traceability…</p>
          )}
          <Link to="/traceability">Review engineering traceability</Link>
        </Panel>
      )}
      <div className="summary-grid">
        <Panel title="Requirements" actions={<FileCheck2 size={16} className="muted" />}>
          <div className="summary-value">
            {isDemo ? requirements.length : liveCount}
            <span>structured requirements</span>
          </div>
          <div className="summary-stats">
            <span>
              {isDemo
                ? requirements.filter((r) => r.status === 'VERIFIED').length
                : liveCount === '—'
                  ? '—'
                  : live.data.requirements.filter((r) => r.verification_status === 'VERIFIED')
                      .length}{' '}
              Verified
            </span>
            <span>
              {isDemo ? requirements.filter((r) => r.status === 'FAILED').length : '—'} Failed
            </span>
            <span>
              {isDemo
                ? requirements.filter((r) => r.status !== 'VERIFIED' && r.status !== 'FAILED')
                    .length
                : liveCount === '—'
                  ? '—'
                  : live.data.requirements.filter((r) => r.verification_status === 'UNVERIFIED')
                      .length}{' '}
              Not verified
            </span>
          </div>
          {!isDemo && liveCount !== '—' && (
            <p className="muted">
              {live.data.requirements.filter((r) => r.review_status === 'APPROVED').length} engineer
              approved · approval is not verification
            </p>
          )}
          <Link className="panel-link" to="/engineering-requirements">
            Requirement register
            <ArrowRight size={13} />
          </Link>
        </Panel>
        <Panel title="Architecture">
          {!isDemo && project ? (
            <ComparisonSummary session={comparison} />
          ) : (
            <>
              <div className="summary-value">
                {isDemo ? demoArchitectures.length : '—'}
                <span>reference concepts {isDemo && '· demo'}</span>
              </div>
              <dl className="compact-dl">
                <div>
                  <dt>Engineer selection</dt>
                  <dd>{isDemo ? architecture?.name || 'Not selected' : 'Not available'}</dd>
                </div>
                <div>
                  <dt>Architecture risks</dt>
                  <dd>{isDemo ? '2 open review areas' : 'Not evaluated'}</dd>
                </div>
              </dl>
            </>
          )}
          <Link className="panel-link" to="/architecture-comparison">
            Compare tradeoffs
            <ArrowRight size={13} />
          </Link>
        </Panel>
        <Panel title="Functional blocks">
          {!isDemo && project ? (
            <FunctionalSummary session={functional} />
          ) : (
            <>
              <div className="summary-value">
                {isDemo ? demoBlocks.filter((b) => b.required).length : '—'}
                <span>required functions</span>
              </div>
              <div className="summary-stats">
                <span>
                  {isDemo ? demoBlocks.filter((b) => b.status === 'COMPLETE').length : '—'} Complete
                </span>
                <span>
                  {isDemo ? demoBlocks.filter((b) => b.status === 'MISSING').length : '—'} Missing
                </span>
              </div>
            </>
          )}
          <Link className="panel-link" to="/functional-blocks">
            Inspect block coverage
            <ArrowRight size={13} />
          </Link>
        </Panel>
        {!isDemo && project && (
          <Panel title="Power architecture">
            <PowerSummary session={power} />
            <Link className="panel-link" to="/power-architecture">
              Review power architecture
            </Link>
          </Panel>
        )}
        {!isDemo && project && (
          <Panel title="Candidate parts">
            <ComponentSummary session={components} />
            <Link className="panel-link" to="/components">
              Open component recommendations
            </Link>
          </Panel>
        )}
        {!isDemo && project && (
          <Panel title="Part selection">
            <p>
              {selection.error ||
                (selection.data
                  ? `${selection.data.validation.summary.component_types} selected component types · ${selection.data.validation.summary.physical_components} physical components · ${plain(selection.data.baselines.at(-1)?.approval_status || 'No approved baseline')}`
                  : '—')}
            </p>
            <Link className="panel-link" to="/component-selection">
              Review component architecture
            </Link>
          </Panel>
        )}
        {isDemo && (
          <Panel title="Components">
            <div className="summary-value">
              {isDemo ? demoComponents.filter((c) => c.aiRecommended).length : '—'}
              <span>AI recommended {isDemo && '· demo'}</span>
            </div>
            <div className="summary-stats">
              <span>{isDemo ? selected : '—'} Engineer selected</span>
              <span>
                {isDemo
                  ? demoBlocks.filter((b) => b.required && !selectedBlocks.has(b.id)).length
                  : '—'}{' '}
                Unassigned blocks
              </span>
            </div>
            <Link className="panel-link" to="/component-selection">
              Review candidate decisions
              <ArrowRight size={13} />
            </Link>
          </Panel>
        )}
      </div>
      <div className="dashboard-grid">
        <div className="dashboard-side">
          <Panel
            title="Verification summary"
            description={
              isDemo
                ? 'Sample outcomes · verifier has not run'
                : verification.error ||
                  (verification.data
                    ? `${verification.data.coverage.evaluated}/${verification.data.coverage.total_requirements} evaluated · ${verification.data.coverage.evaluation_percent.toFixed(1)}% coverage · latest ${verification.data.runs.at(-1)?.status ?? 'NOT RUN'} · ${plain(verification.data.baselines.at(-1)?.approval_status ?? 'No approved report')}`
                    : 'Loading verification…')
            }
          >
            <div className="verification-metrics">
              {(['PASS', 'FAIL', 'WARNING', 'NOT_VERIFIED'] as const).map((result) => (
                <Metric
                  key={result}
                  label={result.replace('_', ' ')}
                  value={
                    isDemo
                      ? demoVerification.filter((v) => v.result === result).length
                      : (verification.data?.coverage[
                          (
                            {
                              PASS: 'pass',
                              FAIL: 'fail',
                              WARNING: 'warning',
                              NOT_VERIFIED: 'not_verified',
                            } as const
                          )[result]
                        ] ?? '—')
                  }
                  tone={
                    result === 'PASS'
                      ? 'metric-green'
                      : result === 'FAIL'
                        ? 'metric-red'
                        : result === 'WARNING'
                          ? 'metric-amber'
                          : ''
                  }
                />
              ))}
            </div>
            <Link className="panel-link" to="/verification">
              Inspect explained results
              <ArrowRight size={13} />
            </Link>
          </Panel>
          {isDemo && (
            <Panel title="Traceability coverage">
              <div className="coverage-value">
                {isDemo ? '0%' : '—'}
                <span>complete evidence chains</span>
              </div>
              <div className="progress-track">
                <span style={{ width: '0%' }} />
              </div>
              <p className="muted">
                {isDemo
                  ? 'Demo mappings have no verified evidence chain. Human selection alone cannot close coverage.'
                  : 'Cross-stage verification traceability has not run.'}
              </p>
              <Link className="panel-link" to="/traceability">
                Open traceability matrix
                <ArrowRight size={13} />
              </Link>
            </Panel>
          )}
        </div>
      </div>
      {isDemo && (
        <Panel
          title="Engineering attention"
          actions={<AlertTriangle size={16} className="text-amber-700" />}
        >
          <div className="attention-grid">
            {demoMissing.slice(0, 3).map((item) => (
              <Link key={item.id} className="attention-item" to="/verification">
                <StatusBadge status={item.severity} />
                <strong>{item.title}</strong>
                <span>
                  {item.origin === 'AI_SUGGESTED'
                    ? 'AI suggestion · demo'
                    : 'Rule finding example · no rule engine run'}
                </span>
              </Link>
            ))}
          </div>
        </Panel>
      )}
    </>
  );
}
