import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi, beforeEach } from 'vitest';
import SystemDiagramWorkbench from '../components/diagrams/SystemDiagramWorkbench';
const api = vi.hoisted(() => ({
  load: vi.fn(),
  detail: vi.fn(),
  mutate: vi.fn(),
  download: vi.fn(),
}));
vi.mock('../api/diagrams', () => ({ diagramApi: api }));
vi.mock('@xyflow/react', () => ({
  ReactFlow: ({
    children,
    nodes,
    onNodeClick,
  }: {
    children: React.ReactNode;
    nodes: { id: string; data: { label: string } }[];
    onNodeClick: (_: unknown, n: unknown) => void;
  }) => (
    <div>
      {nodes.map((n) => (
        <button key={n.id} onClick={() => onNodeClick(null, n)}>
          {n.data.label}
        </button>
      ))}
      {children}
    </div>
  ),
  Background: () => null,
  Controls: () => null,
  MiniMap: () => null,
  NodeResizer: () => null,
  Handle: () => null,
  Position: { Left: 'left', Right: 'right' },
  MarkerType: { ArrowClosed: 'arrow' },
  useNodesState: (n: unknown[]) => [n, vi.fn(), vi.fn()],
}));
const d = {
  id: 'D1',
  project_id: 'p',
  name: 'SYSTEM_OVERVIEW',
  diagram_type: 'SYSTEM_OVERVIEW',
  revision: 1,
  lifecycle_status: 'GENERATED',
  source_fingerprint: 'fp',
  source_baseline_context: {},
  created_at: 'test',
  layout: {
    mode: 'LEFT_TO_RIGHT',
    positions: { N1: { x: 40, y: 100, width: 260, height: 110 } },
    viewport: { x: 0, y: 0, zoom: 1 },
    collapsed_groups: [],
    visible_layers: [],
    annotations: [],
    groups: [],
    styles: {},
    edge_routes: {},
  },
  nodes: [
    {
      id: 'N1',
      artifact: {
        id: 'N1',
        project_id: 'p',
        artifact_type: 'FUNCTIONAL_BLOCK',
        artifact_id: 'F1',
        artifact_version: '1',
        title: 'Actual recorded processor',
        summary: 'Unresolved implementation',
        lifecycle_status: 'CURRENT',
        data: {},
      },
      node_type: 'UNRESOLVED_FUNCTION',
      parent_node_id: null,
      verification: [['VER1', 'NOT_VERIFIED']],
      traceability: [['REQ1', 'REVIEW_REQUIRED']],
      finding_ids: [],
    },
  ],
  edges: [],
};
const w = {
  project_id: 'p',
  project_name: 'Synthetic test project',
  fingerprint: 'fp',
  prerequisite_met: false,
  message: 'Current approved baselines required',
  diagrams: [d],
  reviews: [],
  final_baselines: [],
  packages: [],
  issues: [],
};
beforeEach(() => {
  vi.clearAllMocks();
  api.load.mockResolvedValue(w);
  api.detail.mockResolvedValue({
    diagram: d,
    validation: { status: 'VALID_WITH_WARNINGS', issues: ['SOURCE_BASELINES_REQUIRE_REVIEW'] },
    source: { graph: { nodes: [], edges: [] } },
  });
  api.mutate.mockResolvedValue(d);
  api.download.mockResolvedValue(undefined);
});
function mount() {
  render(
    <MemoryRouter>
      <SystemDiagramWorkbench projectId="p" />
    </MemoryRouter>,
  );
}
describe('Live diagram workspace', () => {
  it('inspects actual records and gates approval on baselines', async () => {
    mount();
    const u = userEvent.setup();
    await u.click(await screen.findByText('Open current revision 1'));
    await screen.findByRole('button', { name: 'Actual recorded processor' });
    expect(screen.getByRole('button', { name: 'Approve Diagram Baseline' })).toBeDisabled();
    await u.click(screen.getByRole('button', { name: 'Actual recorded processor' }));
    expect(screen.getByText(/"artifact_id": "F1"/)).toBeInTheDocument();
    expect(screen.getByText(/"NOT_VERIFIED"/)).toBeInTheDocument();
  });
  it('captures and saves layout as a presentation mutation', async () => {
    mount();
    const u = userEvent.setup();
    await u.type(await screen.findByLabelText('Engineer label'), 'Engineer A');
    await u.click(screen.getByText('Open current revision 1'));
    await u.click(await screen.findByText('Capture layout'));
    await u.click(screen.getByRole('button', { name: 'Save Layout' }));
    await waitFor(() =>
      expect(api.mutate).toHaveBeenCalledWith(
        'p',
        'diagrams/D1/layout',
        expect.objectContaining({
          expected_revision: 1,
          expected_fingerprint: 'fp',
          input: expect.objectContaining({ mode: 'MANUAL' }),
        }),
        'PATCH',
      ),
    );
  });
  it('switches view types and reports source-change errors', async () => {
    mount();
    const u = userEvent.setup();
    expect(await screen.findByText('Regenerate Diagram')).toBeDisabled();
    await u.type(screen.getByLabelText('Engineer label'), 'Engineer A');
    await u.selectOptions(screen.getByLabelText('Diagram type'), 'POWER_DISTRIBUTION');
    api.mutate.mockRejectedValueOnce(new Error('Source baselines changed'));
    await u.click(screen.getByText('Generate Diagram'));
    expect(await screen.findByRole('alert')).toHaveTextContent('Source baselines changed');
    expect(api.mutate).toHaveBeenCalledWith(
      'p',
      'diagrams/generate',
      expect.objectContaining({ input: { diagram_type: 'POWER_DISTRIBUTION', diagram_id: null } }),
    );
  });
  it('exports the exact displayed revision', async () => {
    mount();
    const u = userEvent.setup();
    await u.click(await screen.findByText('Open current revision 1'));
    await u.click(await screen.findByRole('button', { name: 'SVG' }));
    await waitFor(() =>
      expect(api.download).toHaveBeenCalledWith(
        'p',
        'diagrams/D1/export?format=svg&revision=1',
        'SYSTEM_OVERVIEW.svg',
      ),
    );
  });
});

it('opens the latest current snapshot regardless of backend list order', async () => {
  const latest = { ...d, id: 'D-new', revision: 2, created_at: '2026-11-08T12:00:00Z' };
  const stale = {
    ...d,
    id: 'D-stale',
    revision: 99,
    lifecycle_status: 'STALE',
    source_fingerprint: 'old',
    created_at: '2026-11-09T12:00:00Z',
  };
  for (const diagrams of [
    [latest, d, stale],
    [stale, d, latest],
  ]) {
    api.load.mockResolvedValueOnce({ ...w, diagrams });
    const view = render(
      <MemoryRouter>
        <SystemDiagramWorkbench projectId="p" />
      </MemoryRouter>,
    );
    await userEvent.click(await screen.findByText('Open current revision 2'));
    await waitFor(() => expect(api.detail).toHaveBeenCalledWith('p', 'D-new'));
    view.unmount();
    api.detail.mockClear();
  }
});
