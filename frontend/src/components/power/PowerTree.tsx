import { plain } from '../../utils/format';
import { useState } from 'react';
import {
  ReactFlow,
  Background,
  Controls,
  MiniMap,
  MarkerType,
  type Node,
  type Edge,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import type { PowerRecord } from '../../types/power';
export function PowerTree({
  records,
  onSelect,
}: {
  records: PowerRecord[];
  onSelect: (id: string) => void;
}) {
  const [loads, setLoads] = useState(true);
  const [stages, setStages] = useState(true);
  const active = records.filter((r) => !['REJECTED', 'SUPERSEDED'].includes(r.status));
  const shown = active.filter((r) =>
    ['SOURCE', 'RAIL', ...(loads ? ['LOAD'] : []), ...(stages ? ['STAGE'] : [])].includes(
      r.entity.kind,
    ),
  );
  const ids = new Set(shown.map((r) => r.id));
  const depth = (id: string, visited = new Set<string>()): number => {
    if (visited.has(id)) return 0;
    visited.add(id);
    const r = active.find((r) => r.id === id);
    if (!r || r.entity.kind === 'SOURCE') return 0;
    if (r.entity.kind === 'LOAD') return 1 + depth(String(r.entity.input.rail_id), visited);
    if (r.entity.kind === 'STAGE') return 1 + depth(String(r.entity.input.input_node_id), visited);
    const feed = active.find(
      (s) => s.entity.kind === 'STAGE' && s.entity.input.output_rail_id === id,
    );
    return feed ? 1 + depth(feed.id, visited) : 1;
  };
  const rows: Record<number, number> = {};
  const nodes: Node[] = shown.map((r) => {
    const d = depth(r.id);
    const x = rows[d] || 0;
    rows[d] = x + 1;
    return {
      id: r.id,
      position: { x: x * 250, y: d * 135 },
      data: {
        label: `${r.id} · ${r.entity.input.name}\n${plain(r.entity.kind)} · ${plain(r.status)}`,
      },
      style: {
        width: 220,
        whiteSpace: 'pre-line',
        borderColor: r.status === 'APPROVED' ? '#398a72' : '#b58b39',
        background: '#172433',
        color: '#edf4fb',
      },
    };
  });
  const edges: Edge[] = [];
  const add = (source: string, target: string, label: string, id: string) => {
    if (ids.has(source) && ids.has(target))
      edges.push({
        id: `${id}:${source}:${target}`,
        source,
        target,
        label,
        markerEnd: { type: MarkerType.ArrowClosed },
        data: { recordId: id },
      });
  };
  for (const r of active) {
    const v = r.entity.input;
    if (r.entity.kind === 'STAGE') {
      if (stages) {
        add(String(v.input_node_id), r.id, 'input', r.id);
        add(r.id, String(v.output_rail_id), 'conversion', r.id);
      } else add(String(v.input_node_id), String(v.output_rail_id), 'conversion', r.id);
    }
    if (r.entity.kind === 'LOAD') add(String(v.rail_id), r.id, 'load', r.id);
    if (r.entity.kind === 'SEQUENCE')
      add(String(v.predecessor_rail_id), String(v.successor_rail_id), 'sequence', r.id);
  }
  return (
    <>
      <div className="graph-toolbar">
        <label>
          <input type="checkbox" checked={loads} onChange={(e) => setLoads(e.target.checked)} />
          Show loads
        </label>
        <label>
          <input type="checkbox" checked={stages} onChange={(e) => setStages(e.target.checked)} />
          Show conversion stages
        </label>
      </div>
      <div style={{ height: 560 }} aria-label="Live power distribution tree">
        <ReactFlow
          nodes={nodes}
          edges={edges}
          fitView
          onNodeClick={(_, n) => onSelect(n.id)}
          onEdgeClick={(_, e) => onSelect(String(e.data?.recordId))}
        >
          <Background />
          <Controls />
          <MiniMap />
        </ReactFlow>
      </div>
    </>
  );
}
