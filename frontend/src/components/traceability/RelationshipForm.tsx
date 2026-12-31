import { plain } from '../../utils/format';
import { useState } from 'react';
import type { TraceWorkspace, TraceLinkInput } from '../../types/traceability';
export function RelationshipForm({
  workspace: w,
  focus,
  disabled,
  save,
}: {
  workspace: TraceWorkspace;
  focus: string;
  disabled: boolean;
  save: (input: TraceLinkInput) => Promise<boolean>;
}) {
  const [source, setSource] = useState(focus),
    [target, setTarget] = useState(''),
    [relation, setRelation] = useState('RELATED_TO'),
    [rationale, setRationale] = useState(''),
    [evidence, setEvidence] = useState<string[]>([]);
  const node = (id: string) => w.assessment.graph.nodes.find((n) => n.id === id);
  return (
    <form
      onSubmit={(e) => {
        e.preventDefault();
        const a = node(source),
          b = node(target);
        if (a && b)
          void save({
            source_node_id: a.id,
            target_node_id: b.id,
            source_version: a.artifact_version,
            target_version: b.artifact_version,
            relationship_type: relation,
            evidence_ids: evidence,
            rationale,
          });
      }}
    >
      <h3>Create proposed relationship</h3>
      <p>New links require human review. Links created by the earlier stages are read-only here.</p>
      {[
        ['Source artifact', source, setSource],
        ['Target artifact', target, setTarget],
      ].map(([label, value, setter]) => (
        <label key={String(label)}>
          {String(label)}
          <select
            required
            value={String(value)}
            onChange={(e) => (setter as (v: string) => void)(e.target.value)}
          >
            <option value="">Choose artifact</option>
            {w.assessment.graph.nodes.map((n) => (
              <option key={n.id} value={n.id}>
                {n.artifact_type} · {n.artifact_id} · {n.title} @{n.artifact_version} ·{' '}
                {n.lifecycle_status}
              </option>
            ))}
          </select>
        </label>
      ))}
      <label>
        Relationship type
        <select value={relation} onChange={(e) => setRelation(e.target.value)}>
          {w.relationship_types.map((r) => (
            <option value={r} key={r}>
              {plain(r)}
            </option>
          ))}
        </select>
      </label>
      <label>
        Supporting evidence
        <select
          multiple
          value={evidence}
          onChange={(e) => setEvidence(Array.from(e.target.selectedOptions, (o) => o.value))}
        >
          {w.assessment.graph.nodes
            .filter(
              (n) => n.artifact_type === 'ENGINEERING_EVIDENCE' && n.lifecycle_status === 'CURRENT',
            )
            .map((n) => (
              <option key={n.id} value={n.artifact_id}>
                {n.artifact_id} · {n.title}
              </option>
            ))}
        </select>
      </label>
      <label>
        Relationship rationale
        <textarea
          required
          maxLength={4000}
          value={rationale}
          onChange={(e) => setRationale(e.target.value)}
        />
      </label>
      <button disabled={disabled || !source || !target || !rationale.trim()}>
        Create Relationship
      </button>
    </form>
  );
}
