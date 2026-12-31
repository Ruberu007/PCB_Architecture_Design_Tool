import { readable } from '../../utils/format';
import { Handle, Position, type Node, type NodeProps } from '@xyflow/react';
import { Boxes, Cpu, BatteryCharging, Cable, Radio } from 'lucide-react';
import type { SystemNode } from '../../types/domain';
import { StatusBadge } from '../common/StatusBadge';
export type EngineeringFlowNode = Node<{ model: SystemNode }, 'engineering'>;
const icons = {
  FUNCTIONAL_BLOCK: Boxes,
  COMPONENT: Cpu,
  POWER_BLOCK: BatteryCharging,
  CONNECTOR: Cable,
  EXTERNAL_INTERFACE: Radio,
};
export function EngineeringNode({ data, selected }: NodeProps<EngineeringFlowNode>) {
  const node = data.model;
  const Icon = icons[node.kind];
  return (
    <div
      className={`engineering-node node-${node.kind.toLowerCase()} ${selected ? 'node-selected' : ''}`}
    >
      <Handle type="target" position={Position.Top} />
      <div className="node-kind">
        <Icon size={14} />
        <span>{readable(node.kind)}</span>
      </div>
      <strong>{node.label}</strong>
      <div className="node-footer">
        <span className="mono">{node.blockId || node.id}</span>
        <StatusBadge status={node.state} compact />
      </div>
      <Handle type="source" position={Position.Bottom} />
    </div>
  );
}
