import { plain } from '../../utils/format';
import { useSelectionWorkspace } from '../../hooks/useSelectionWorkspace';
export function SelectionSummary({ projectId }: { projectId: string }) {
  const s = useSelectionWorkspace(projectId);
  if (s.loading) return <p>Loading selections…</p>;
  if (!s.data) return <p>{s.error || 'Selection data unavailable'}</p>;
  const w = s.data;
  return (
    <>
      <p>
        {plain(w.baselines.at(-1)?.approval_status || 'DRAFT')} ·{' '}
        {w.validation.summary.component_types} component types ·{' '}
        {w.validation.summary.physical_components} physical components
      </p>
      <p>
        {w.validation.summary.implemented}/{w.validation.summary.functional_blocks} blocks
        implemented · {w.validation.summary.power_review_required} power reviews ·{' '}
        {w.validation.summary.critical_issues} critical issues
      </p>
      {!w.prerequisite_met && <p>{w.prerequisite_message}</p>}
    </>
  );
}
