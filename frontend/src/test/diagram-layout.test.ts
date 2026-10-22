import { expect, it } from 'vitest';
import { layoutGraph } from '../utils/diagram-layout';
import {
  demoPowerEdges,
  demoPowerNodes,
  demoSystemEdges,
  demoSystemNodes,
} from '../data/demo/workspace';
it('lays out every fixture node once without overlap and retains engineering states', () => {
  for (const [nodes, edges] of [
    [demoPowerNodes, demoPowerEdges],
    [demoSystemNodes, demoSystemEdges],
  ] as const) {
    const result = layoutGraph(nodes, edges);
    expect(new Set(result.map((n) => `${n.x},${n.y}`)).size).toBe(nodes.length);
    expect(result.map((n) => [n.id, n.state])).toEqual(nodes.map((n) => [n.id, n.state]));
    expect(nodes).not.toEqual(result);
  }
});
