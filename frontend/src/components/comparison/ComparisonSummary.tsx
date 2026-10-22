import type { useComparisonWorkspace } from '../../hooks/useComparisonWorkspace';
export function ComparisonSummary({
  session: s,
}: {
  session: ReturnType<typeof useComparisonWorkspace>;
}) {
  if (s.loading) return <p>Loading architecture comparisons…</p>;
  if (s.error)
    return (
      <p className="muted">Architecture comparison status unavailable. Open comparison to retry.</p>
    );
  const w = s.data.workspace;
  const selected = w.selections.find((s) => s.status === 'CURRENT');
  const latest =
    (selected && w.comparisons.find((c) => c.id === selected.comparison_id)) ||
    w.comparisons.at(-1);
  const run = selected
    ? latest?.evaluations.find((e) => e.id === selected.evaluation_id)
    : latest?.evaluations.at(-1);
  const assessed = selected
    ? run?.results.find((r) => r.architecture_id === selected.architecture_id)
    : undefined;
  return (
    <>
      <div className="summary-value">
        {w.architectures.length}
        <span>system architecture candidates</span>
      </div>
      <dl className="compact-dl">
        {Object.entries({
          'Comparison status': latest?.status || 'Not started',
          'Architectures evaluated': run?.results.length || 0,
          'Selected by engineer': selected
            ? `${selected.architecture_id} · ${selected.baseline.name}`
            : 'None current',
          'Mandatory support': assessed
            ? `${assessed.coverage.filter((c) => c.mandatory && c.status === 'SUPPORTED').length} / ${assessed.coverage.filter((c) => c.mandatory).length}`
            : 'Not assessed',
          'Open risks': w.risks.filter((r) => !['DISMISSED', 'MITIGATED'].includes(r.status))
            .length,
          'Score completeness': assessed ? `${assessed.score_completeness}%` : 'Not assessed',
          'Selection status': selected
            ? 'SELECTED BY ENGINEER'
            : w.selections.some((s) => s.status === 'STALE_REVIEW_REQUIRED')
              ? 'STALE / REVIEW REQUIRED'
              : 'Not selected',
        }).map(([k, v]) => (
          <div key={k}>
            <dt>{k}</dt>
            <dd>{v}</dd>
          </div>
        ))}
      </dl>
    </>
  );
}
