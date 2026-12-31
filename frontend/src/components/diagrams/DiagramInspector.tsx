import { plain } from '../../utils/format';
import type { DiagramDetail } from '../../types/diagrams';
import type { TraceNode } from '../../types/traceability';
function fields(n?: TraceNode) {
  const data = n?.data || {};
  return data.input && typeof data.input === 'object'
    ? (data.input as Record<string, unknown>)
    : data;
}
function display(v: unknown) {
  return v === undefined || v === null || v === ''
    ? 'NOT VERIFIED / not recorded'
    : typeof v === 'string'
      ? v
      : JSON.stringify(v);
}
function safeUrl(v: unknown) {
  if (typeof v !== 'string') return null;
  try {
    const u = new URL(v);
    return ['https:', 'http:'].includes(u.protocol) ? u.href : null;
  } catch {
    return null;
  }
}
export function DiagramInspector({
  detail,
  selected,
}: {
  detail: DiagramDetail;
  selected: string;
}) {
  const model = detail.diagram.nodes.find((n) => n.id === selected);
  const edge = detail.diagram.edges.find((e) => e.id === selected);
  const artifact =
    model?.artifact ||
    detail.source.graph.nodes.find(
      (n) =>
        n.artifact_type === 'INTER_BLOCK_INTERFACE' &&
        [edge?.source_node_id, edge?.target_node_id].includes(n.id),
    );
  if (!artifact && !edge) return null;
  const input = fields(artifact);
  const identity = detail.source.graph.nodes.find(
    (n) => n.artifact_type === 'COMPONENT_IDENTITY' && n.artifact_id === input.component_id,
  );
  const part = fields(identity);
  const rows =
    detail.source.matrix?.filter(
      (r) =>
        r.functional_block_ids.includes(artifact?.artifact_id || '') ||
        r.component_selection_ids.includes(artifact?.artifact_id || ''),
    ) || [];
  const evidenceIds = new Set([
    ...(model?.evidence_reviews || []).map(([id]) => id),
    ...(edge?.source_artifact_reference.evidence_ids || []),
  ]);
  const evidence = detail.source.graph.nodes.filter(
    (n) => n.artifact_type === 'ENGINEERING_EVIDENCE' && evidenceIds.has(n.artifact_id),
  );
  const findings = detail.source.graph.nodes.filter(
    (n) => n.artifact_type === 'COMPLETENESS_FINDING' && model?.finding_ids.includes(n.artifact_id),
  );
  return (
    <section className="panel">
      <h3>Engineering inspector</h3>
      <dl className="detail-dl">
        {Object.entries({
          Artifact: artifact?.title || edge?.label,
          Reference: artifact?.artifact_id || edge?.id,
          Version: artifact?.artifact_version,
          'Source status': artifact?.lifecycle_status,
          'Related check summary': model?.verification_summary,
          Manufacturer: part.manufacturer,
          'Exact MPN': part.manufacturer_part_number,
          'Physical quantity': input.quantity,
          Package: part.package,
          'Interface type': input.interface_type,
          Direction: input.direction,
          'Source block': input.source_block_id,
          'Destination block': input.target_block_id,
          Necessity: input.necessity,
          Integration: input.integration,
        })
          .filter(([, v]) => v !== undefined)
          .map(([k, v]) => (
            <div key={k}>
              <dt>{k}</dt>
              <dd>{display(v)}</dd>
            </div>
          ))}
      </dl>
      {input.parameters !== undefined && (
        <>
          <h4>Recorded electrical parameters</h4>
          <pre>{JSON.stringify(input.parameters, null, 2)}</pre>
        </>
      )}
      {artifact?.artifact_type.startsWith('POWER_') && (
        <>
          <h4>Recorded power attributes and provenance</h4>
          <pre style={{ maxHeight: 240, overflow: 'auto' }}>
            {JSON.stringify(artifact.data, null, 2)}
          </pre>
        </>
      )}
      <h4>Allocated requirements</h4>
      {rows.length ? (
        <table>
          <thead>
            <tr>
              <th>Requirement</th>
              <th>Priority</th>
              <th>Traceability</th>
              <th>Related verification</th>
            </tr>
          </thead>
          <tbody>
            {rows.map((r) => (
              <tr key={r.requirement_id}>
                <td>
                  {r.requirement_id} {r.requirement_title}
                </td>
                <td>{plain(r.priority)}</td>
                <td>{plain(r.traceability_status)}</td>
                <td>
                  {r.verification_outcomes.map(([id, status]) => `${id}: ${status}`).join(', ') ||
                    'NOT VERIFIED'}
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      ) : (
        <p>No scoped requirement allocation is recorded for this artifact.</p>
      )}
      <h4>Manufacturer evidence</h4>
      {evidence.length ? (
        evidence.map((e) => {
          const data = fields(e);
          const source = detail.source.graph.nodes.find(
            (n) => n.artifact_type === 'MANUFACTURER_SOURCE' && n.artifact_id === data.source_id,
          );
          const src = fields(source);
          const url = safeUrl(src.canonical_url || src.url || src.product_url);
          return (
            <details key={e.id}>
              <summary>
                {e.artifact_id}: {e.title} · {display(data.review_status)}
              </summary>
              {url && (
                <a href={url} target="_blank" rel="noreferrer">
                  Open recorded manufacturer source
                </a>
              )}
              <pre style={{ maxHeight: 240, overflow: 'auto', whiteSpace: 'pre-wrap' }}>
                {JSON.stringify(e.data, null, 2)}
              </pre>
            </details>
          );
        })
      ) : (
        <p>No referenced manufacturer evidence available in this scope. NOT VERIFIED.</p>
      )}
      <h4>Completeness findings</h4>
      {findings.length ? (
        findings.map((f) => (
          <details key={f.id}>
            <summary>
              {f.artifact_id}: {f.title} · {plain(f.lifecycle_status)}
            </summary>
            <pre>{JSON.stringify(f.data, null, 2)}</pre>
          </details>
        ))
      ) : (
        <p>No linked finding in this scope; this does not prove hardware completeness.</p>
      )}
    </section>
  );
}
