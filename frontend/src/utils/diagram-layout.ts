import type { SystemEdge, SystemNode } from '../types/domain';
/** Presentation-only DAG layout. This performs no engineering/power calculation. */
export function layoutGraph(nodes: SystemNode[], edges: SystemEdge[]): SystemNode[] {
  const incoming = new Map(nodes.map((node) => [node.id, 0]));
  const level = new Map(nodes.map((node) => [node.id, 0]));
  const known = new Set(nodes.map((node) => node.id));
  const validEdges = edges.filter((edge) => known.has(edge.source) && known.has(edge.target));
  validEdges.forEach((edge) => incoming.set(edge.target, incoming.get(edge.target)! + 1));
  const queue = nodes.filter((node) => incoming.get(node.id) === 0).map((node) => node.id);
  while (queue.length) {
    const id = queue.shift()!;
    for (const edge of validEdges.filter((item) => item.source === id)) {
      level.set(edge.target, Math.max(level.get(edge.target)!, level.get(id)! + 1));
      incoming.set(edge.target, incoming.get(edge.target)! - 1);
      if (incoming.get(edge.target) === 0) queue.push(edge.target);
    }
  }
  const columns = new Map<number, number>();
  return nodes.map((node) => {
    const depth = level.get(node.id)!;
    const column = columns.get(depth) || 0;
    columns.set(depth, column + 1);
    return { ...node, x: column * 290, y: depth * 170 };
  });
}
