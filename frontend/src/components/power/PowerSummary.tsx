import type { usePowerWorkspace } from '../../hooks/usePowerWorkspace';
import { display } from '../../types/power';
export function PowerSummary({ session: s }: { session: ReturnType<typeof usePowerWorkspace> }) {
  if (s.loading) return <p>Loading power architecture…</p>;
  if (s.error) return <p>Power architecture unavailable; open the workspace to retry.</p>;
  const w = s.data;
  const c = w.calculations[0];
  const r = c?.runtimes[0];
  return (
    <dl className="compact-dl">
      {Object.entries({
        'Power architecture status': w.architecture?.status || 'NOT_STARTED',
        'Power budget completeness': c?.scenarios.length
          ? `${Math.min(...c.scenarios.map((s) => s.completeness_percent))}%`
          : 'NOT_VERIFIED',
        'Calculation status': c?.status || 'NOT_VERIFIED',
        'Average power': display(c?.average_power_w, 'W'),
        'Peak power': display(c?.peak_power_w, 'W'),
        'Estimated battery runtime': display(r?.runtime_h, 'h'),
        'Required battery runtime': display(r?.target_h, 'h'),
        'Power warnings': c?.issues.length ?? 0,
        'Approval status': w.baselines[0]?.status || 'NOT_APPROVED',
      }).map(([k, v]) => (
        <div key={k}>
          <dt>{k}</dt>
          <dd>{v}</dd>
        </div>
      ))}
    </dl>
  );
}
