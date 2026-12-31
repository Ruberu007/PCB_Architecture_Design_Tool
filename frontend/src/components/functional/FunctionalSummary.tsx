import type { useFunctionalWorkspace } from '../../hooks/useFunctionalWorkspace';
export function FunctionalSummary({
  session: s,
}: {
  session: ReturnType<typeof useFunctionalWorkspace>;
}) {
  if (s.loading) return <p>Loading functional architecture…</p>;
  if (s.error) return <p>Functional architecture unavailable; open the workspace to retry.</p>;
  const w = s.data;
  const active = w.blocks.filter((b) => !['REJECTED', 'SUPERSEDED'].includes(b.status));
  const baseline = w.baselines.find((b) => b.status === 'CURRENT');
  return (
    <>
      <div className="summary-value">
        {active.length}
        <span>functional concepts · not components</span>
      </div>
      <dl className="compact-dl">
        {Object.entries({
          'Functional architecture status': !w.selection_current
            ? 'Selected architecture required / review'
            : baseline
              ? 'Approved by engineer'
              : w.baselines.some((b) => b.status === 'STALE_REVIEW_REQUIRED')
                ? 'STALE / REVIEW REQUIRED'
                : 'DRAFT / REVIEW REQUIRED',
          'Approved blocks': active.filter((b) => b.status === 'APPROVED').length,
          'Pending blocks': active.filter((b) => b.status !== 'APPROVED').length,
          'Missing capabilities': w.allocation_matrix.filter((r) => r.status !== 'ALLOCATED')
            .length,
          'Allocation coverage': `${w.allocation_matrix.filter((r) => r.status === 'ALLOCATED').length} / ${w.allocation_matrix.length}`,
          'Unresolved critical issues': w.issues.filter(
            (i) => i.severity === 'CRITICAL' && ['OPEN', 'UNDER_REVIEW'].includes(i.status),
          ).length,
        }).map(([key, value]) => (
          <div key={key}>
            <dt>{key}</dt>
            <dd>{value}</dd>
          </div>
        ))}
      </dl>
    </>
  );
}
