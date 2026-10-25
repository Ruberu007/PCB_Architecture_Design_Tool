import { useDiagramWorkspace } from '../hooks/useDiagramWorkspace';
import { useTraceabilityWorkspace } from '../hooks/useTraceabilityWorkspace';
import { useCompletenessWorkspace } from '../hooks/useCompletenessWorkspace';
import { useVerificationWorkspace } from '../hooks/useVerificationWorkspace';
import { SelectionSummary } from '../components/selection/SelectionSummary';
import { useComponentsWorkspace } from '../hooks/useComponentsWorkspace';
import { ComponentSummary } from '../components/components/ComponentSummary';
import { usePowerWorkspace } from '../hooks/usePowerWorkspace';
import { PowerSummary } from '../components/power/PowerSummary';
import { useFunctionalWorkspace } from '../hooks/useFunctionalWorkspace';
import { useComparisonWorkspace } from '../hooks/useComparisonWorkspace';
import { FunctionalSummary } from '../components/functional/FunctionalSummary';
import { ComparisonSummary } from '../components/comparison/ComparisonSummary';
import { ArrowRight, AlertTriangle, FileCheck2, Circle } from 'lucide-react';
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
import { DemoBanner } from '../components/engineering/DemoBoundary';
import { Metric, Panel } from '../components/common/Panel';
import { StatusBadge } from '../components/common/StatusBadge';
import { navigation } from '../routes/navigation';
export function DashboardPage() {
  const live = useRequirementWorkspace();
  const liveCount =
    live.projectId && !live.loading && !live.error ? live.data.requirements.length : '—';
  const { project, isDemo, requirements, selectedArchitectureId, decisions, loading } =
    useWorkspace();
  const comparison = useComparisonWorkspace(isDemo ? null : project?.id || null);
  const functional = useFunctionalWorkspace(isDemo ? null : project?.id || null);
  const components = useComponentsWorkspace(isDemo ? null : project?.id || null);
  const power = usePowerWorkspace(isDemo ? null : project?.id || null);
  const diagrams = useDiagramWorkspace(isDemo ? null : project?.id || null);
  const traceability = useTraceabilityWorkspace(isDemo ? null : project?.id || null);
  const completeness = useCompletenessWorkspace(isDemo ? null : project?.id || null);
  const verification = useVerificationWorkspace(isDemo ? null : project?.id || null);
  const hasFunctionalBlocks = !isDemo && functional.data.blocks.length > 0;
  const hasArchitectures = !isDemo && comparison.data.workspace.architectures.length > 0;
  const selected = Object.values(decisions).filter((v) => v === 'SELECTED_BY_HUMAN').length;
  const architecture = demoArchitectures.find((v) => v.id === selectedArchitectureId);
  const selectedBlocks = new Set(
    demoComponents.filter((c) => decisions[c.id] === 'SELECTED_BY_HUMAN').map((c) => c.blockId),
  );
  return (
    <>
      {isDemo && <DemoBanner />}
      {!isDemo && (
        <Panel title="Final architecture and handoff">
          <p>
            {diagrams.error ||
              (diagrams.data
                ? `Diagrams: ${diagrams.data.diagrams.length} · Final architecture: ${String(diagrams.data.final_baselines.at(-1)?.approval_status || 'Not approved')} · Latest package: ${diagrams.data.packages.at(-1)?.package_version || 'None'}`
                : 'Loading architecture status…')}
          </p>
          <p>
            Handoff readiness:{' '}
            {String(diagrams.data?.final_baselines.at(-1)?.handoff_readiness || 'REVIEW_REQUIRED')}
          </p>
          <Link to="/system-diagram">Open system diagrams and engineering package</Link>
        </Panel>
      )}
      <Panel className="project-overview">
        <div className="project-overview-main">
          <div className="project-id mono">
            {project
              ? isDemo
                ? 'DEMO-WORKSPACE / 01'
                : `PROJECT / ${project.id.slice(0, 8).toUpperCase()}`
              : 'NEW WORKSPACE'}
          </div>
          <h2>
            {project?.name || (loading ? 'Loading projects…' : 'Start an engineering project')}
          </h2>
          <p>
            {project?.description ||
              'Capture product intent and constraints to begin a traceable engineering workflow.'}
          </p>
          <div className="inline-badges">
            <StatusBadge
              status="REVIEW_REQUIRED"
              label={project ? 'Requirements review required' : 'Requirements not captured'}
            />
            <StatusBadge status="UNVERIFIED" />
          </div>
        </div>
        <div className="stage-overview">
          <span className="label">CURRENT ENGINEERING STAGE</span>
          <strong>
            {hasFunctionalBlocks
              ? '05 · Functional architecture'
              : hasArchitectures
                ? '04 · Architecture comparison'
                : !isDemo && live.data.requirements.length
                  ? '02 · Engineering requirements'
                  : '01 · Requirements'}
          </strong>
          <small>
            {isDemo ? '0 of 11 stages completed' : 'Review each stage in its workspace'}
          </small>
          <div className="progress-track">
            <span style={{ width: '0%' }} />
          </div>
          <span className="muted">
            {hasFunctionalBlocks
              ? 'Functional allocations, review decisions and unresolved issues are recorded below.'
              : hasArchitectures
                ? 'Architecture decisions and unresolved evidence are recorded below.'
                : project
                  ? 'Product intent captured. Engineering review is pending.'
                  : 'No product requirements captured yet.'}
          </span>
        </div>
      </Panel>
      {!isDemo && project && (
        <Panel title="Hardware Completeness">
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
                Baseline: {completeness.data.baselines.at(-1)?.approval_status || 'Not approved'}
              </p>
            </>
          ) : (
            <p>Loading assessment…</p>
          )}
          <Link to="/verification">Review hardware completeness</Link>
        </Panel>
      )}
      {!isDemo && project && (
        <Panel title="Engineering Traceability">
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
                Baseline: {traceability.data.baselines.at(-1)?.approval_status || 'Not approved'}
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
          <Panel title="Component research">
            <ComponentSummary session={components} />
            <Link className="panel-link" to="/components">
              Open component recommendations
            </Link>
          </Panel>
        )}
        {!isDemo && project && (
          <Panel title="Component selection">
            <SelectionSummary projectId={project.id} />
            <Link className="panel-link" to="/component-selection">
              Review component architecture
            </Link>
          </Panel>
        )}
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
      </div>
      <div className="dashboard-grid">
        <Panel
          title="Engineering workflow"
          description="Capture → review → evidence → human architecture decisions. Later design stages remain pending."
          actions={<StatusBadge status="NOT_STARTED" label="Verification pending" />}
        >
          <ol className="workflow-grid">
            {navigation
              .filter((s) => s.group === 'workflow')
              .map((stage, index) => (
                <li key={stage.path}>
                  <Link to={stage.path}>
                    <span className={`workflow-number ${index === 0 ? 'workflow-current' : ''}`}>
                      {stage.number}
                    </span>
                    <div>
                      <strong>{stage.label}</strong>
                      <small>
                        {!isDemo && stage.path === '/architecture-comparison'
                          ? comparison.data.workspace.comparisons
                              .at(-1)
                              ?.status.replaceAll('_', ' ') || 'Not started'
                          : !isDemo && stage.path === '/functional-blocks'
                            ? 'Open functional review'
                            : !isDemo && stage.path === '/power-architecture'
                              ? power.data.baselines[0]?.status ||
                                power.data.architecture?.status ||
                                'Not started'
                              : !isDemo && stage.path === '/reference-architectures'
                                ? 'Open research workspace'
                                : !isDemo &&
                                    stage.path === '/engineering-requirements' &&
                                    live.data.requirements.length
                                  ? 'Review requirements'
                                  : index === 0 && project
                                    ? 'Review required'
                                    : 'Not started'}
                      </small>
                    </div>
                    <ArrowRight size={14} />
                  </Link>
                </li>
              ))}
          </ol>
        </Panel>
        <div className="dashboard-side">
          <Panel
            title="Verification summary"
            description={
              isDemo
                ? 'Sample outcomes · verifier has not run'
                : verification.error ||
                  (verification.data
                    ? `${verification.data.coverage.evaluated}/${verification.data.coverage.total_requirements} evaluated · ${verification.data.coverage.evaluation_percent.toFixed(1)}% coverage · latest ${verification.data.runs.at(-1)?.status ?? 'NOT RUN'} · ${verification.data.baselines.at(-1)?.approval_status ?? 'No approved report'}`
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
        </div>
      </div>
      <Panel
        title="Engineering attention"
        actions={<AlertTriangle size={16} className="text-amber-700" />}
      >
        <div className="attention-grid">
          {isDemo ? (
            demoMissing.slice(0, 3).map((item) => (
              <Link key={item.id} className="attention-item" to="/verification">
                <StatusBadge status={item.severity} />
                <strong>{item.title}</strong>
                <span>
                  {item.origin === 'AI_SUGGESTED'
                    ? 'AI suggestion · demo'
                    : 'Rule finding example · no rule engine run'}
                </span>
              </Link>
            ))
          ) : (
            <div className="empty-inline">
              <Circle size={15} />
              Open the requirements, research and architecture workspaces for findings. Full system
              verification has not run.
            </div>
          )}
        </div>
      </Panel>
    </>
  );
}
