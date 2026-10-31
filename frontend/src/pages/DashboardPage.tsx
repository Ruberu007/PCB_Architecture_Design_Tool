import { useDiagramWorkspace } from '../hooks/useDiagramWorkspace';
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
import { WorkflowProgress } from '../components/engineering/WorkflowProgress';
import { navigation } from '../routes/navigation';
export function DashboardPage() {
  const live = useRequirementWorkspace();
  const liveCount =
    live.projectId && !live.loading && !live.error ? live.data.requirements.length : '—';
  const { project, isDemo, requirements, selectedArchitectureId, decisions, loading } =
    useWorkspace();
  const comparison = useComparisonWorkspace(isDemo ? null : project?.id || null);
  const functional = useFunctionalWorkspace(isDemo ? null : project?.id || null);
  const selection = useSelectionWorkspace(isDemo ? null : project?.id || null);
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
  const baselineState = (status: unknown, started: boolean, unavailable: boolean) =>
    unavailable
      ? 'NOT_AVAILABLE'
      : typeof status === 'string' && status
        ? status
        : started
          ? 'PENDING_REVIEW'
          : 'NOT_STARTED';
  const states: Record<string, string> = {
    '/requirements': project ? 'PENDING_REVIEW' : 'NOT_STARTED',
    '/engineering-requirements': baselineState(
      undefined,
      live.data.requirements.length > 0,
      !!live.error || live.loading,
    ),
    '/reference-architectures': baselineState(
      undefined,
      hasArchitectures,
      !!comparison.error || comparison.loading,
    ),
    '/architecture-comparison': baselineState(
      comparison.data.workspace.selections.at(-1)?.status,
      hasArchitectures,
      !!comparison.error || comparison.loading,
    ),
    '/functional-blocks': baselineState(
      functional.data.baselines.at(-1)?.status,
      hasFunctionalBlocks,
      !!functional.error || functional.loading,
    ),
    '/power-architecture': baselineState(
      power.data.baselines[0]?.status,
      !!power.data.architecture,
      !!power.error || power.loading,
    ),
    '/components': baselineState(
      undefined,
      components.data.candidates.length > 0,
      !!components.error || components.loading,
    ),
    '/component-selection': baselineState(
      selection.data?.baselines.at(-1)?.approval_status,
      !!selection.data?.selections.length,
      !!selection.error || selection.loading,
    ),
    '/verification': baselineState(
      verification.data?.baselines.at(-1)?.approval_status,
      !!verification.data?.runs.length,
      !!verification.error || verification.loading,
    ),
    '/verification?view=completeness': baselineState(
      completeness.data?.baselines.at(-1)?.approval_status,
      !!completeness.data?.findings.length,
      !!completeness.error || completeness.loading,
    ),
    '/traceability': baselineState(
      undefined,
      !!traceability.data?.assessment.coverage.traceable,
      !!traceability.error || traceability.loading,
    ),
    '/system-diagram': baselineState(
      diagrams.data?.final_baselines.at(-1)?.approval_status,
      !!diagrams.data?.diagrams.length,
      !!diagrams.error || !diagrams.data,
    ),
  };
  const pendingRequirements = live.data.requirements.filter(
    (r) => !['APPROVED', 'REJECTED'].includes(r.review_status),
  );
  const nextAction = !project
    ? {
        path: '/requirements',
        label: 'Capture project intent',
        reason: 'A saved project is required for engineering records.',
      }
    : live.loading || live.error
      ? {
          path: '/engineering-requirements',
          label: 'Inspect requirements status',
          reason: 'Current requirement data is unavailable.',
        }
      : !live.data.requirements.length || pendingRequirements.length
        ? {
            path: '/engineering-requirements',
            label: 'Review structured requirements',
            reason: `${pendingRequirements.length} stored requirements await a review decision; unresolved targets remain unverified.`,
          }
        : !functional.data.selection_current
          ? {
              path: '/architecture-comparison',
              label: 'Review architecture selection',
              reason: 'A current selected architecture is required by system design.',
            }
          : !functional.data.baselines.some((b) => b.status === 'APPROVED')
            ? {
                path: '/functional-blocks',
                label: 'Review functional baseline',
                reason: 'An approved functional baseline is required by downstream engineering.',
              }
            : !power.data.architecture
              ? {
                  path: '/power-architecture',
                  label: 'Complete power assumptions',
                  reason: 'Power architecture has not been recorded.',
                }
              : !selection.data?.selections.length
                ? {
                    path: '/component-selection',
                    label: 'Review component allocation',
                    reason: 'No component selections are available in the current workspace.',
                  }
                : (verification.data?.coverage.fail || 0) > 0
                  ? {
                      path: '/verification',
                      label: 'Resolve verification failures',
                      reason: 'Recorded verification failures require engineering investigation.',
                    }
                  : !completeness.data?.baselines.length
                    ? {
                        path: '/verification?view=completeness',
                        label: 'Review hardware completeness',
                        reason: 'No completeness assessment baseline is available.',
                      }
                    : {
                        path: '/final-engineering-package',
                        label: 'Inspect package readiness',
                        reason:
                          'Final approval requires current compatible baselines and explicit human review.',
                      };
  const recentActivity = [
    ...(project?.updated_at
      ? [
          {
            id: project.id,
            title: 'Project identity updated',
            at: project.updated_at,
            path: '/project-settings',
          },
        ]
      : []),
    ...functional.data.blocks.map((block) => ({
      id: block.id,
      title: `Functional block ${block.id} updated`,
      at: block.updated_at,
      path: '/functional-blocks',
    })),
  ]
    .filter((event) => Number.isFinite(Date.parse(event.at)))
    .sort((a, b) => Date.parse(b.at) - Date.parse(a.at))
    .slice(0, 5);
  return (
    <>
      {isDemo && <DemoBanner />}
      {!isDemo && (
        <Panel
          title="Engineering health"
          description="Current backend records. Counts describe stored results, not physical hardware validation."
        >
          <div className="metrics-row">
            <Metric label="Total requirements" value={liveCount} />
            <Metric
              label="Approved requirements"
              value={
                !live.projectId || live.error || live.loading
                  ? 'NOT_AVAILABLE'
                  : live.data.requirements.filter((r) => r.review_status === 'APPROVED').length
              }
            />
            <Metric
              label="Selected component types"
              value={selection.data?.validation.summary.component_types ?? 'NOT_AVAILABLE'}
            />
            <Metric
              label="Verification failures"
              value={verification.data ? verification.data.coverage.fail : 'NOT_AVAILABLE'}
            />
            <Metric
              label="Approved functional blocks"
              value={
                !project || functional.loading || functional.error
                  ? 'NOT_AVAILABLE'
                  : functional.data.blocks.filter((block) => block.status === 'APPROVED').length
              }
            />
            <Metric
              label="Verification PASS"
              value={verification.data?.coverage.pass ?? 'NOT_AVAILABLE'}
            />
            <Metric
              label="Verification NOT_VERIFIED"
              value={verification.data?.coverage.not_verified ?? 'NOT_AVAILABLE'}
            />
            <Metric
              label="Traceable / approved requirements"
              value={
                traceability.data
                  ? `${traceability.data.assessment.coverage.traceable}/${traceability.data.assessment.coverage.approved_requirements}`
                  : 'NOT_AVAILABLE'
              }
            />
            <Metric
              label="Critical hardware gaps"
              value={completeness.data?.metrics.open_critical ?? 'NOT_AVAILABLE'}
            />
          </div>
        </Panel>
      )}
      {!isDemo && (
        <div className="dashboard-grid">
          <Panel
            title="Next recommended action"
            description="Guidance from available prerequisites; this does not approve engineering decisions."
          >
            <h3>{nextAction.label}</h3>
            <p>{nextAction.reason}</p>
            <Link className="panel-link" to={nextAction.path}>
              Open engineering workspace <ArrowRight size={14} />
            </Link>
            <p>
              Pending requirement decisions:{' '}
              {live.loading || live.error || !project
                ? 'NOT_AVAILABLE'
                : pendingRequirements.length}
            </p>
          </Panel>
          <Panel
            title="Recent activity"
            description="Persisted identity and functional-block updates only."
          >
            {recentActivity.length ? (
              recentActivity.map((event) => (
                <p key={event.id}>
                  <Link to={event.path}>{event.title}</Link> ·{' '}
                  <time dateTime={event.at}>{new Date(event.at).toLocaleString()}</time>
                </p>
              ))
            ) : (
              <p>
                No timestamped activity available from these records. Review stage history for other
                engineering actions.
              </p>
            )}
          </Panel>
        </div>
      )}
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
          <Link to="/final-engineering-package">Open final engineering package</Link>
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
            {isDemo
              ? 'Demonstration workflow · synthetic data'
              : 'Review each stage in its workspace'}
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
          <Link to="/verification?view=completeness">Review hardware completeness</Link>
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
            <p>
              {selection.error ||
                (selection.data
                  ? `${selection.data.validation.summary.component_types} selected component types · ${selection.data.validation.summary.physical_components} physical components · ${selection.data.baselines.at(-1)?.approval_status || 'No approved baseline'}`
                  : 'NOT_AVAILABLE')}
            </p>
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
          description="Twelve milestones. Status comes from recorded backend state; unavailable data is explicit."
        >
          <WorkflowProgress
            steps={navigation
              .filter(
                (stage) =>
                  stage.group === 'workflow' && stage.path !== '/final-engineering-package',
              )
              .sort((a, b) => Number(a.number) - Number(b.number))
              .map((stage) => ({
                number: stage.number || '',
                label: stage.label,
                path: stage.path,
                status: isDemo ? 'DEMO_DATA' : states[stage.path] || 'NOT_AVAILABLE',
                action:
                  states[stage.path] === 'NOT_AVAILABLE'
                    ? 'Open workspace to inspect prerequisites'
                    : 'Review evidence and recorded decisions',
              }))}
          />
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
