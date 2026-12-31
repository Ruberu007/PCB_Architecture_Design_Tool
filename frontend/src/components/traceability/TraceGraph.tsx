import { plain, readable } from '../../utils/format';
import {
  ReactFlow,
  Background,
  Controls,
  MiniMap,
  Handle,
  Position,
  useNodesState,
  MarkerType,
  type Node,
  type NodeProps,
  type Edge,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import type { TraceGraph as Graph } from '../../types/traceability';
type ArtifactNode = Node<{ label: string; kind: string; status: string }, 'artifact'>;
function Artifact({ data }: NodeProps<ArtifactNode>) {
  return (
    <div className="engineering-node">
      <Handle type="target" position={Position.Top} />
      <span className="node-kind">{readable(data.kind)}</span>
      <strong>{data.label}</strong>
      <small>{plain(data.status)}</small>
      <Handle type="source" position={Position.Bottom} />
    </div>
  );
}
const nodeTypes = { artifact: Artifact };
export function TraceGraph({
  graph,
  focus,
  artifactType,
  relationshipType,
  reviewStatus,
  outcome,
  onNode,
  onEdge,
}: {
  graph: Graph;
  focus: string;
  artifactType: string;
  relationshipType: string;
  reviewStatus: string;
  outcome: string;
  onNode: (id: string) => void;
  onEdge: (id: string) => void;
}) {
  const selected = new Set([focus]);
  let frontier = [focus];
  for (let d = 0; d < 2; d++) {
    const next: string[] = [];
    for (const e of graph.edges) {
      if (
        (relationshipType && e.relationship_type !== relationshipType) ||
        (reviewStatus && e.review_status !== reviewStatus)
      )
        continue;
      if (
        frontier.includes(e.source_node_id) &&
        selected.size < 80 &&
        !selected.has(e.target_node_id)
      ) {
        selected.add(e.target_node_id);
        next.push(e.target_node_id);
      }
      if (
        frontier.includes(e.target_node_id) &&
        selected.size < 80 &&
        !selected.has(e.source_node_id)
      ) {
        selected.add(e.source_node_id);
        next.push(e.source_node_id);
      }
    }
    frontier = next;
  }
  const models = graph.nodes.filter(
    (n) =>
      selected.has(n.id) &&
      (!artifactType || n.artifact_type === artifactType || n.id === focus) &&
      (!outcome ||
        n.data.outcome === outcome ||
        n.data.determination === outcome ||
        n.id === focus),
  );
  const ids = new Set(models.map((n) => n.id));
  const [nodes, , onNodesChange] = useNodesState<ArtifactNode>(
    models.map((n, i) => ({
      id: n.id,
      type: 'artifact',
      position: { x: (i % 3) * 310, y: Math.floor(i / 3) * 170 },
      data: { label: n.title, kind: n.artifact_type, status: n.lifecycle_status },
      ariaLabel: `${n.artifact_id} ${n.title} ${n.lifecycle_status}`,
    })),
  );
  const edges: Edge[] = graph.edges
    .filter(
      (e) =>
        ids.has(e.source_node_id) &&
        ids.has(e.target_node_id) &&
        (!relationshipType || e.relationship_type === relationshipType) &&
        (!reviewStatus || e.review_status === reviewStatus),
    )
    .map((e) => ({
      id: e.id,
      source: e.source_node_id,
      target: e.target_node_id,
      label: readable(e.relationship_type),
      type: 'smoothstep',
      style: {
        stroke: e.review_status === 'STALE' ? '#b7791f' : '#547a96',
        strokeDasharray: e.review_status === 'PENDING_REVIEW' ? '5 3' : undefined,
      },
      markerEnd: { type: MarkerType.ArrowClosed },
      ariaLabel: `${e.id} ${e.relationship_type}`,
    }));
  return (
    <>
      <p>
        Focused graph: {models.length} artifacts, {edges.length} relationships. Two hops, maximum 80
        nodes. Use forward/backward paths for deeper investigation.
      </p>
      <div className="graph-workspace" style={{ height: 560 }}>
        <ReactFlow
          nodes={nodes}
          edges={edges}
          nodeTypes={nodeTypes}
          onNodesChange={onNodesChange}
          onNodeClick={(_, n) => onNode(n.id)}
          onEdgeClick={(_, e) => onEdge(e.id)}
          fitView
          minZoom={0.15}
          maxZoom={2}
          nodesConnectable={false}
        >
          <Background />
          <Controls />
          <MiniMap />
        </ReactFlow>
      </div>
      <details>
        <summary>Accessible graph artifact and relationship list</summary>
        {models.map((n) => (
          <button key={n.id} onClick={() => onNode(n.id)}>
            {n.artifact_id} · {n.title}
          </button>
        ))}
        {edges.map((e) => (
          <button key={e.id} onClick={() => onEdge(e.id)}>
            {e.id} · {String(e.label)}
          </button>
        ))}
      </details>
    </>
  );
}
