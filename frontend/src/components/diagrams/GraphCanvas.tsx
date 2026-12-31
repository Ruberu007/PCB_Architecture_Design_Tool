import { useState } from 'react';
import {
  ReactFlow,
  ReactFlowProvider,
  Background,
  BackgroundVariant,
  MiniMap,
  useNodesState,
  useReactFlow,
  MarkerType,
  type Edge,
} from '@xyflow/react';
import '@xyflow/react/dist/style.css';
import { ZoomIn, ZoomOut, Maximize, LayoutGrid, Download } from 'lucide-react';
import type { SystemEdge, SystemNode } from '../../types/domain';
import { EngineeringNode, type EngineeringFlowNode } from './EngineeringNode';
import { Button } from '../common/Button';
import { layoutGraph } from '../../utils/diagram-layout';
const nodeTypes = { engineering: EngineeringNode };
const flowNode = (model: SystemNode): EngineeringFlowNode => ({
  id: model.id,
  type: 'engineering',
  position: { x: model.x, y: model.y },
  data: { model },
  ariaLabel: `${model.label}, ${model.kind}, ${model.state}`,
});
export function GraphCanvas(props: {
  nodes: SystemNode[];
  edges: SystemEdge[];
  title: string;
  onNodeSelect: (node: SystemNode) => void;
  powerOnly?: boolean;
}) {
  return (
    <ReactFlowProvider>
      <Graph {...props} />
    </ReactFlowProvider>
  );
}
function Graph({
  nodes: models,
  edges: connections,
  title,
  onNodeSelect,
  powerOnly,
}: {
  nodes: SystemNode[];
  edges: SystemEdge[];
  title: string;
  onNodeSelect: (node: SystemNode) => void;
  powerOnly?: boolean;
}) {
  const [nodes, setNodes, onNodesChange] = useNodesState<EngineeringFlowNode>(models.map(flowNode));
  const [showPower, setShowPower] = useState(true);
  const [showInterfaces, setShowInterfaces] = useState(true);
  const viewport = useReactFlow<EngineeringFlowNode>();
  const edges: Edge[] = connections
    .filter((edge) => (edge.interface === 'POWER' ? showPower : showInterfaces))
    .map((edge) => ({
      id: edge.id,
      source: edge.source,
      target: edge.target,
      type: 'smoothstep',
      label: edge.label,
      style: {
        stroke: edge.interface === 'POWER' ? '#ae7e28' : '#547a96',
        strokeWidth: edge.interface === 'POWER' ? 2 : 1.5,
        strokeDasharray: edge.interface === 'POWER' ? undefined : '5 3',
      },
      labelStyle: { fill: '#495c6e', fontSize: 12 },
      labelBgStyle: { fill: '#f8fafc' },
      markerEnd: {
        type: MarkerType.ArrowClosed,
        color: edge.interface === 'POWER' ? '#ae7e28' : '#547a96',
        width: 14,
        height: 14,
      },
      ariaLabel: `${edge.interface} connection from ${edge.source} to ${edge.target}`,
    }));
  function autoLayout() {
    setNodes(layoutGraph(models, connections).map(flowNode));
    requestAnimationFrame(() => {
      void viewport.fitView({ padding: 0.15, duration: 0 });
    });
  }
  return (
    <section className="graph-workspace" aria-label={title}>
      <div className="graph-toolbar">
        <div className="graph-controls">
          <Button
            size="icon"
            aria-label="Zoom in"
            onClick={() => void viewport.zoomIn({ duration: 0 })}
          >
            <ZoomIn size={15} />
          </Button>
          <Button
            size="icon"
            aria-label="Zoom out"
            onClick={() => void viewport.zoomOut({ duration: 0 })}
          >
            <ZoomOut size={15} />
          </Button>
          <Button
            size="small"
            onClick={() => void viewport.fitView({ padding: 0.15, duration: 0 })}
          >
            <Maximize size={14} />
            Fit view
          </Button>
          <Button size="small" onClick={autoLayout}>
            <LayoutGrid size={14} />
            Auto layout
          </Button>
        </div>
        <div className="graph-controls">
          {!powerOnly && (
            <>
              <label className="graph-toggle">
                <input
                  type="checkbox"
                  checked={showPower}
                  onChange={(e) => setShowPower(e.target.checked)}
                />
                Power
              </label>
              <label className="graph-toggle">
                <input
                  type="checkbox"
                  checked={showInterfaces}
                  onChange={(e) => setShowInterfaces(e.target.checked)}
                />
                Interfaces
              </label>
            </>
          )}
          <Button size="small" disabled title="Diagram export is a future integration">
            <Download size={14} />
            Export
          </Button>
        </div>
      </div>
      <div className="graph-surface">
        <ReactFlow<EngineeringFlowNode>
          nodes={nodes}
          edges={edges}
          nodeTypes={nodeTypes}
          onNodesChange={onNodesChange}
          onNodeClick={(_, node) => onNodeSelect(node.data.model)}
          fitView
          fitViewOptions={{ padding: 0.15 }}
          minZoom={0.2}
          maxZoom={1.7}
          nodesConnectable={false}
          edgesReconnectable={false}
          deleteKeyCode={null}
          attributionPosition="bottom-right"
        >
          <Background variant={BackgroundVariant.Dots} gap={22} size={1} color="#d6dce4" />
          <MiniMap
            nodeColor={(node) =>
              (node.data.model as SystemNode).kind === 'POWER_BLOCK' ? '#d4b876' : '#9fb5c8'
            }
            pannable
            zoomable
          />
        </ReactFlow>
      </div>
      <div className="graph-legend">
        <span>
          <i className="edge-sample edge-power" />
          Power
        </span>
        {!powerOnly && (
          <span>
            <i className="edge-sample edge-interface" />
            Communication interface
          </span>
        )}
        <span className="muted">Demo diagram · drag to arrange · click a node for details</span>
      </div>
    </section>
  );
}
