import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi } from 'vitest';
import { TraceabilityWorkbench } from '../components/traceability/TraceabilityWorkbench';
import type { TraceWorkspace, TraceNode, TraceEdge } from '../types/traceability';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
function node(type: string, id: string, title = id): TraceNode {
  return {
    id: `${type}:${id}`,
    project_id: 'project',
    artifact_type: type,
    artifact_id: id,
    artifact_version: '1',
    title,
    summary: title,
    lifecycle_status: 'CURRENT',
    source_baseline_id: 'BASE-001',
    data: {},
  };
}
function fixture(): TraceWorkspace {
  const req = node('REQUIREMENT', 'REQ-001', 'ADC resolution'),
    block = node('FUNCTIONAL_BLOCK', 'BLOCK-001', 'ADC acquisition'),
    sel = node('COMPONENT_SELECTION', 'SEL-001', 'Synthetic TEST-16BIT x2'),
    evidence = node('ENGINEERING_EVIDENCE', 'EVID-001', 'Synthetic operating data'),
    source = node('MANUFACTURER_SOURCE', 'SRC-001', 'Synthetic test datasheet'),
    check = node('VERIFICATION_CHECK', 'CHK-001'),
    result = node('VERIFICATION_RESULT', 'VER-001');
  result.data = { outcome: 'FAIL', summary: 'Resolution insufficient' };
  evidence.data = {
    source_id: 'SRC-001',
    evidence_text: 'Synthetic guaranteed 12-bit output',
    source_hash: 'hash',
    locator: { page: 2 },
  };
  source.data = { url: 'https://manufacturer.test/test', document_revision: 'R1' };
  const edge = (id: string, a: TraceNode, b: TraceNode, r: string): TraceEdge => ({
    id,
    project_id: 'project',
    source_node_id: a.id,
    target_node_id: b.id,
    source_version: '1',
    target_version: '1',
    relationship_type: r,
    origin: 'EXISTING_DOMAIN_RELATIONSHIP',
    review_status: 'SYSTEM_DERIVED',
    source_record_ids: ['ALLOC-001'],
    evidence_ids: [],
    rationale: 'Synthetic authoritative association',
    created_at: 'test',
    updated_at: 'test',
  });
  return {
    project_id: 'project',
    project_name: 'Synthetic DAQ',
    fingerprint: 'current',
    review_stamp: 'review-stamp',
    prerequisite_met: true,
    prerequisite_message: 'Current compatible baselines required',
    assessment: {
      graph: {
        project_id: 'project',
        baseline_context: { consistent: true },
        nodes: [req, block, sel, evidence, source, check, result],
        edges: [
          edge('TRACE-1', req, block, 'ALLOCATED_TO'),
          edge('TRACE-2', block, sel, 'IMPLEMENTED_BY'),
          edge('TRACE-3', sel, evidence, 'SUPPORTED_BY_EVIDENCE'),
          edge('TRACE-4', req, check, 'VERIFIED_BY'),
          edge('TRACE-5', check, result, 'RESULTED_IN'),
        ],
        graph_version: 'v1',
        fingerprint: 'current',
        status: 'CURRENT',
        generated_at: 'test',
        reused_node_ids: [],
      },
      matrix: [
        {
          requirement_id: 'REQ-001',
          requirement_version: '1',
          requirement_title: 'ADC resolution',
          priority: 'HIGH',
          architecture_ids: [],
          functional_block_ids: ['BLOCK-001'],
          component_selection_ids: ['SEL-001'],
          evidence_ids: ['EVID-001'],
          verification_plan_ids: [],
          verification_ids: ['VER-001'],
          completeness_finding_ids: [],
          engineering_decision_ids: [],
          verification_outcomes: [['VER-001', 'FAIL']],
          traceability_status: 'TRACEABLE',
          missing_relationships: [],
          implementation_applicability: 'COMPONENT_OR_BLOCK_MAPPING',
        },
      ],
      coverage: {
        approved_requirements: 1,
        with_functional_allocation: 1,
        with_implementation: 1,
        with_evidence: 1,
        with_verification: 1,
        with_current_verification: 1,
        traceable: 1,
        partial: 0,
        untraceable: 0,
        review_required: 0,
        stale: 0,
        orphan_components: 0,
        broken_links: 0,
        stale_links: 0,
        open_issues: 0,
        allocation_percent: 100,
        implementation_percent: 100,
        evidence_percent: 100,
        verification_percent: 100,
        current_traceability_percent: 100,
      },
      justifications: [],
      issues: [],
    },
    relationships: [],
    edge_reviews: [],
    issue_reviews: [],
    impacts: [],
    impact_reviews: [],
    baselines: [],
    exports: [],
    relationship_types: ['RELATED_TO', 'ALLOCATED_TO', 'IMPLEMENTED_BY'],
  };
}
function backend(w = fixture()) {
  const request = vi.fn(async (url: RequestInfo | URL, init?: RequestInit) => {
    const u = String(url);
    if (u.endsWith('/workspace')) return new Response(JSON.stringify(w));
    if (u.includes('/forward/') || u.includes('/backward/'))
      return new Response(
        JSON.stringify({
          paths: [
            {
              start_node: 'REQUIREMENT:REQ-001',
              end_node: 'COMPONENT_SELECTION:SEL-001',
              node_sequence: [
                'REQUIREMENT:REQ-001',
                'FUNCTIONAL_BLOCK:BLOCK-001',
                'COMPONENT_SELECTION:SEL-001',
              ],
              edge_sequence: ['TRACE-1', 'TRACE-2'],
              path_length: 2,
              provenance: ['ALLOC-001'],
              status: 'CURRENT',
            },
          ],
          truncated: false,
          examined: 3,
          next_offset: null,
          direction: 'FORWARD',
          included_noncurrent: false,
        }),
      );
    if (u.includes('/export?'))
      return new Response(
        JSON.stringify({
          filename: 'synthetic-traceability.json',
          mime: 'application/json',
          content: '{"verification":"FAIL","synthetic":true}',
          record: { id: 'EXP-001' },
        }),
      );
    if (init?.method === 'POST') return new Response(JSON.stringify({ id: 'synthetic' }));
    return new Response('{}', { status: 404 });
  });
  vi.stubGlobal('fetch', request);
  return request;
}
function view() {
  render(
    <MemoryRouter>
      <TraceabilityWorkbench projectId="project" />
    </MemoryRouter>,
  );
}
describe('live engineering traceability', () => {
  it('shows actual matrix associations and preserves FAIL independently of TRACEABLE', async () => {
    backend();
    view();
    await screen.findByText('Traceability Overview');
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Matrix' }));
    await user.click(screen.getByRole('button', { name: 'REQ-001 · ADC resolution' }));
    expect(screen.getByText('Selected Requirement: REQ-001')).toBeInTheDocument();
    expect(screen.getAllByText(/VER-001: FAIL/).length).toBeGreaterThan(0);
    expect(screen.getByText('Synthetic guaranteed 12-bit output')).toBeInTheDocument();
    await user.type(screen.getByLabelText('Search requirements'), 'No matching target');
    expect(
      screen.queryByRole('button', { name: 'REQ-001 · ADC resolution' }),
    ).not.toBeInTheDocument();
  });
  it('runs bounded forward paths with provenance', async () => {
    const request = backend();
    view();
    await screen.findByText('Traceability Overview');
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Matrix' }));
    await user.click(screen.getByRole('button', { name: 'REQ-001 · ADC resolution' }));
    await user.click(screen.getByRole('button', { name: 'View Forward Traceability' }));
    expect(await screen.findByText('REQ-001 → BLOCK-001 → SEL-001 · CURRENT')).toBeInTheDocument();
    expect(
      request.mock.calls.some(([u]) =>
        String(u).includes('/forward/REQUIREMENT/REQ-001?depth=6&limit=100'),
      ),
    ).toBe(true);
  });
  it('focuses graph artifacts and exposes selected relationship provenance', async () => {
    backend();
    view();
    await screen.findByText('Traceability Overview');
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Graph' }));
    await user.click(screen.getByText('Accessible graph artifact and relationship list'));
    await user.click(screen.getByRole('button', { name: 'TRACE-1 · ALLOCATED TO' }));
    expect(screen.getByText('Relationship Details: TRACE-1')).toBeInTheDocument();
    expect(screen.getByText('Synthetic authoritative association')).toBeInTheDocument();
  });
  it('creates versioned proposed links and requires explicit approval acknowledgment', async () => {
    const request = backend();
    view();
    await screen.findByText('Traceability Overview');
    const user = userEvent.setup();
    await user.type(screen.getByLabelText('Engineer name'), 'Test engineer');
    await user.click(screen.getByRole('button', { name: 'Review' }));
    await user.click(screen.getByRole('button', { name: 'Create Manual Relationship' }));
    await user.selectOptions(
      screen.getByLabelText('Target artifact'),
      'COMPONENT_SELECTION:SEL-001',
    );
    await user.type(
      screen.getByLabelText('Relationship rationale'),
      'Explicit advisory relationship only',
    );
    await user.click(screen.getByRole('button', { name: 'Create Relationship' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([u]) => String(u).endsWith('/relationships'))).toBe(true),
    );
    const call = request.mock.calls.find(([u]) => String(u).endsWith('/relationships'))!;
    expect(JSON.parse(String(call[1]?.body))).toMatchObject({
      actor: 'Test engineer',
      expected_fingerprint: 'current',
      input: { source_version: '1', target_version: '1', relationship_type: 'RELATED_TO' },
    });
    expect(screen.getByRole('button', { name: 'Approve Traceability Baseline' })).toBeDisabled();
  });
  it('previews change impact and exports usable content without modifying selections', async () => {
    const request = backend();
    view();
    await screen.findByText('Traceability Overview');
    const user = userEvent.setup();
    await user.type(screen.getByLabelText('Engineer name'), 'Test engineer');
    await user.click(screen.getByRole('button', { name: 'Change Impact' }));
    await user.selectOptions(
      screen.getByLabelText('Select artifact'),
      'COMPONENT_SELECTION:SEL-001',
    );
    await user.type(
      screen.getByLabelText('Proposed change description'),
      'Replace selected ADC for investigation',
    );
    await user.click(screen.getByRole('button', { name: 'Run Change Impact Analysis' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([u]) => String(u).endsWith('/impact/analyze'))).toBe(true),
    );
    expect(
      request.mock.calls.every(([u]) => !String(u).includes('component-selection/records')),
    ).toBe(true);
    await user.click(screen.getByRole('button', { name: 'Export' }));
    await user.click(screen.getByRole('button', { name: 'Export Traceability Report' }));
    expect(await screen.findByRole('status')).toHaveTextContent(
      'Export ready: synthetic-traceability.json',
    );
  });
  it('shows a backend error instead of a fabricated graph', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(
        async () =>
          new Response(JSON.stringify({ error: { message: 'Project not found' } }), {
            status: 404,
          }),
      ),
    );
    view();
    expect(await screen.findByRole('alert')).toHaveTextContent('Project not found');
    expect(screen.queryByText('Traceability Overview')).not.toBeInTheDocument();
  });
});
