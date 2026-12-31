import { readable } from '../../utils/format';
import { useState } from 'react';
import {
  ReactFlow,
  Background,
  Controls,
  MiniMap,
  Handle,
  Position,
  useNodesState,
  type Node,
  type NodeProps,
  type Edge,
  MarkerType,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import type { FunctionalWorkspace } from '../../types/functional';
type BlockNode = Node<
  { label: string; category: string; status: string; necessity: string; group: string },
  'functional'
>;
function FunctionalNode({ id, data }: NodeProps<BlockNode>) {
  return (
    <div className={`engineering-node functional-node group-${data.group.toLowerCase()}`}>
      <Handle type="target" position={Position.Top} />
      <span className="node-kind">
        {data.group} · {readable(data.category)}
      </span>
      <strong>{data.label}</strong>
      <span className="mono">{id}</span>
      <small>
        {readable(data.status)} · {readable(data.necessity)}
      </small>
      <Handle type="source" position={Position.Bottom} />
    </div>
  );
}
const nodeTypes = { functional: FunctionalNode };
const group = (category: string) =>
  ['CELLULAR', 'GNSS', 'BLE', 'WIFI', 'RF', 'COMMUNICATION'].includes(category)
    ? 'COMMUNICATION'
    : ['BATTERY', 'CHARGING', 'POWER'].includes(category)
      ? 'POWER'
      : ['DEBUG', 'INTERFACE', 'MECHANICAL_INTERFACE'].includes(category)
        ? 'INTERFACE'
        : ['SENSOR', 'PROTECTION', 'PROCESSING'].includes(category)
          ? category
          : 'OTHER';
export function FunctionalGraph({
  workspace: w,
  onNode,
  onEdge,
}: {
  workspace: FunctionalWorkspace;
  onNode: (id: string) => void;
  onEdge: (kind: 'dependency' | 'interface', id: string) => void;
}) {
  const [showInterfaces, setShowInterfaces] = useState(true);
  const [showDependencies, setShowDependencies] = useState(true);
  const active = w.blocks.filter((b) => !['REJECTED', 'SUPERSEDED'].includes(b.status));
  const [nodes, , onNodesChange] = useNodesState<BlockNode>(
    active.map((b, index) => ({
      id: b.id,
      type: 'functional',
      position: { x: (index % 3) * 310, y: Math.floor(index / 3) * 190 },
      data: {
        label: b.name,
        category: b.category,
        status: b.status,
        necessity: b.necessity,
        group: group(b.category),
      },
      ariaLabel: `${b.id} ${b.name} ${b.status} ${b.necessity}`,
    })),
  );
  const ids = new Set(active.map((b) => b.id));
  const edges: Edge[] = [];
  for (const b of active)
    if (b.parent_block_id && ids.has(b.parent_block_id))
      edges.push({
        id: `parent-${b.id}`,
        source: b.parent_block_id,
        target: b.id,
        label: 'PARENT / CHILD',
        style: { stroke: '#8896a5', strokeDasharray: '2 5' },
        selectable: false,
      });
  if (showDependencies)
    for (const d of w.dependencies.filter(
      (d) =>
        !['REJECTED', 'SUPERSEDED'].includes(d.status) &&
        ids.has(d.source_block_id) &&
        ids.has(d.target_block_id),
    ))
      edges.push({
        id: `dependency:${d.id}`,
        source: d.source_block_id,
        target: d.target_block_id,
        label: readable(d.dependency_type),
        type: 'smoothstep',
        style: { stroke: '#8592a3', strokeDasharray: '5 5' },
        markerEnd: { type: MarkerType.ArrowClosed },
        ariaLabel: `Dependency ${d.id} ${d.dependency_type}`,
      });
  if (showInterfaces)
    for (const i of w.interfaces.filter(
      (i) =>
        !['REJECTED', 'SUPERSEDED'].includes(i.status) &&
        ids.has(i.source_block_id) &&
        ids.has(i.target_block_id),
    ))
      edges.push({
        id: `interface:${i.id}`,
        source: i.source_block_id,
        target: i.target_block_id,
        label: `${i.interface_type} · ${i.direction}`,
        type: 'smoothstep',
        style: {
          stroke:
            i.interface_type === 'POWER'
              ? '#b48434'
              : i.interface_type === 'RF'
                ? '#8b67a2'
                : '#507e9b',
          strokeWidth: 2,
        },
        markerEnd: { type: MarkerType.ArrowClosed },
        ariaLabel: `Interface ${i.id} ${i.interface_type}`,
      });
  return (
    <section className="graph-workspace" aria-label="Live functional block diagram">
      <div className="graph-toolbar">
        <label>
          <input
            type="checkbox"
            checked={showInterfaces}
            onChange={(e) => setShowInterfaces(e.target.checked)}
          />
          Show interfaces
        </label>
        <label>
          <input
            type="checkbox"
            checked={showDependencies}
            onChange={(e) => setShowDependencies(e.target.checked)}
          />
          Show dependencies
        </label>
        <span className="muted">
          Drag for layout · click nodes or edges for details · layout is presentation only
        </span>
      </div>
      <div className="functional-graph">
        <ReactFlow
          nodes={nodes}
          edges={edges}
          nodeTypes={nodeTypes}
          onNodesChange={onNodesChange}
          onNodeClick={(_, node) => onNode(node.id)}
          onEdgeClick={(_, edge) => {
            const [kind, id] = edge.id.split(':');
            if (kind === 'dependency' || kind === 'interface') onEdge(kind, id);
          }}
          fitView
          minZoom={0.15}
          maxZoom={2}
          nodesConnectable={false}
        >
          <Background />
          <MiniMap />
          <Controls />
        </ReactFlow>
      </div>
    </section>
  );
}
