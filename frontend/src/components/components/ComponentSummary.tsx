import type { useComponentsWorkspace } from '../../hooks/useComponentsWorkspace';
export function ComponentSummary({
  session: s,
}: {
  session: ReturnType<typeof useComponentsWorkspace>;
}) {
  if (s.loading) return <p>Loading component research…</p>;
  if (s.error) return <p>Component research unavailable; open recommendations to retry.</p>;
  const w = s.data;
  return (
    <dl className="compact-dl">
      {Object.entries({
        'Functional blocks to investigate': w.blocks.filter((b) => b.integration !== 'INTEGRATED')
          .length,
        'Blocks researched': new Set(w.sessions.map((v) => v.functional_block_id)).size,
        'Confirmed component identities': w.components.filter(
          (c) => c.identity_status === 'IDENTITY_CONFIRMED',
        ).length,
        'Candidates found': w.candidates.length,
        'Candidates reviewed': w.candidates.filter((c) => c.status === 'REVIEWED').length,
        'Compatibility failures': w.evaluations
          .filter((e) => e.status === 'CURRENT')
          .flatMap((e) => e.results)
          .filter((r) => r.status === 'FAIL').length,
        'Missing datasheet evidence': w.components.filter(
          (c) =>
            !w.sources.some((s) => c.source_ids.includes(s.id) && s.source_type === 'DATASHEET'),
        ).length,
        'Research status': w.sessions.at(-1)?.status || 'NOT_STARTED',
      }).map(([k, v]) => (
        <div key={k}>
          <dt>{k}</dt>
          <dd>{v}</dd>
        </div>
      ))}
    </dl>
  );
}
