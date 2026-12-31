import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi } from 'vitest';
import { CompletenessWorkbench } from '../components/completeness/CompletenessWorkbench';
import type { CompletenessWorkspace } from '../types/completeness';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
function fixture(): CompletenessWorkspace {
  const finding = {
    id: 'GAP-001',
    key: 'FUNC:POWER',
    function_id: 'FUNC:POWER',
    finding_type: 'UNVERIFIED_DEPENDENCY',
    category: 'POWER',
    title: 'Supply implementation',
    description: 'No evidence of current headroom',
    severity: 'MEDIUM',
    confidence: 'LOW',
    determination: 'NOT_VERIFIED',
    origin: 'RULE_DETECTED',
    rule_id: 'HC:M6:v1',
    applicability: 'UNKNOWN',
    requirement_ids: ['REQ-001'],
    block_ids: ['BLOCK-001'],
    selection_ids: [],
    interface_ids: [],
    power_rail_ids: ['RAIL-001'],
    verification_ids: [],
    evidence_ids: [],
    input_records: ['RAIL-001'],
    investigation: 'Review exact supply implementation',
    review_status: 'PENDING_REVIEW',
    resolution_status: 'OPEN',
    state: 'CURRENT',
  };
  const fn = {
    id: 'FUNC:POWER',
    name: 'Supply implementation',
    category: 'POWER',
    obligation_type: 'ARCHITECTURE_REQUIRED',
    origin: 'M6_POWER_IMPLEMENTATION',
    requirement_ids: ['REQ-001'],
    block_ids: ['BLOCK-001'],
    dependency_ids: ['DEP-001'],
    selection_ids: [],
    interface_ids: [],
    power_rail_ids: ['RAIL-001'],
    evidence_ids: [],
    applicability: 'UNKNOWN',
    implementation_status: 'NOT_VERIFIED',
    implementation_type: 'UNKNOWN',
    reason: 'Supply needs review',
  };
  const metrics = {
    required_functions: 1,
    implemented: 0,
    partially_implemented: 0,
    missing: 0,
    not_verified: 1,
    confirmed_missing: 0,
    likely_missing: 0,
    unverified_dependencies: 1,
    open_critical: 0,
    resolved: 0,
    functional_coverage_percent: 0,
    dependency_review_percent: 0,
    resolution_rate_percent: 0,
    status: 'INSUFFICIENT_EVIDENCE',
  };
  return {
    prerequisite_met: true,
    prerequisite_message: 'Approved baselines required',
    fingerprint: 'current',
    review_stamp: 'reviews',
    runs: [
      {
        id: 'HCRUN-001',
        project_id: 'project',
        fingerprint: 'current',
        baseline_refs: { component: 'COMPBASE-001' },
        verification_baseline_id: 'VBASE-001',
        verification_baseline_version: 1,
        rule_set_version: 'v1',
        status: 'COMPLETED',
        started_at: 'test',
        completed_at: 'test',
        affected_only: false,
        reused_function_ids: [],
        input_snapshot: { synthetic: true },
        analysis: { functions: [fn], findings: [finding], groups: [], metrics },
      },
    ],
    findings: [finding],
    functions: [fn],
    dependencies: [],
    metrics,
    reviews: [],
    resolutions: [],
    baselines: [],
    ai_suggestions: [],
    selections: [],
    components: [],
    sources: [],
    evidence: [],
    power_records: [],
    interfaces: [],
    groups: [],
  };
}
function backend(w = fixture()) {
  const request = vi.fn(async (url: RequestInfo | URL, init?: RequestInit) => {
    if (String(url).endsWith('/workspace')) return new Response(JSON.stringify(w));
    if (init?.method === 'POST') return new Response(JSON.stringify({ id: 'synthetic' }));
    return new Response('{}', { status: 404 });
  });
  vi.stubGlobal('fetch', request);
  return request;
}
function view() {
  render(
    <MemoryRouter>
      <CompletenessWorkbench projectId="project" />
    </MemoryRouter>,
  );
}
describe('hardware completeness', () => {
  it('loads current backend findings and separate coverage views', async () => {
    backend();
    view();
    expect(await screen.findByText('Selected Finding: GAP-001')).toBeInTheDocument();
    expect(screen.getByText('Review exact supply implementation')).toBeInTheDocument();
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Function Coverage' }));
    expect(screen.getByText('Supply needs review')).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Power' }));
    expect(screen.getByText('Approved power records')).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'History' }));
    expect(screen.getAllByText(/HCRUN-001 · COMPLETED/)[0]).toBeInTheDocument();
  });
  it('runs analysis and records human decisions with optimistic fingerprint', async () => {
    const request = backend();
    view();
    await screen.findByText('Selected Finding: GAP-001');
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Run Analysis' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([u]) => String(u).endsWith('/analyze'))).toBe(true),
    );
    await user.type(screen.getByLabelText('Engineer name'), 'Test engineer');
    await user.type(
      screen.getByLabelText('Review rationale'),
      'Review evidence before selecting hardware',
    );
    await user.click(screen.getByRole('button', { name: 'Request More Evidence' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([u]) => String(u).endsWith('/review'))).toBe(true),
    );
    const call = request.mock.calls.find(([u]) => String(u).endsWith('/review'))!;
    expect(JSON.parse(String(call[1]?.body))).toMatchObject({
      actor: 'Test engineer',
      expected_fingerprint: 'current',
      input: { decision: 'NEEDS_MORE_EVIDENCE', accept_risk: false },
    });
    expect(screen.getAllByText('Not verified').length).toBeGreaterThan(0);
  });
  it('creates resolution proposals without claiming verified resolution and gates approval', async () => {
    const request = backend();
    view();
    await screen.findByText('Selected Finding: GAP-001');
    const user = userEvent.setup();
    await user.type(screen.getByLabelText('Engineer name'), 'Test engineer');
    await user.type(screen.getByLabelText('Proposed action'), 'Review integrated regulator');
    await user.type(
      screen.getByLabelText('Required verification (one per line)'),
      'Electrical compatibility',
    );
    await user.click(screen.getByRole('button', { name: 'Create Resolution Plan' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([u]) => String(u).endsWith('/resolution'))).toBe(true),
    );
    await user.click(screen.getByRole('button', { name: 'Approval' }));
    expect(screen.getByRole('button', { name: 'Approve Completeness Assessment' })).toBeDisabled();
    await user.type(
      screen.getByLabelText('Approval rationale'),
      'Reviewed assessment with retained exceptions',
    );
    await user.click(screen.getByRole('checkbox'));
    expect(screen.getByRole('button', { name: 'Approve Completeness Assessment' })).toBeEnabled();
  });
  it('displays backend errors and never fabricates analysis success', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(
        async () =>
          new Response(JSON.stringify({ error: { message: 'Project unavailable' } }), {
            status: 404,
          }),
      ),
    );
    view();
    expect(await screen.findByRole('alert')).toHaveTextContent('Project unavailable');
    expect(screen.queryByText('GAP-001')).not.toBeInTheDocument();
  });
});

it('separates unallocated model functions from confirmed missing hardware', async () => {
  const w = fixture();
  w.functions[0] = { ...w.functions[0], origin: 'M5_APPROVED_BLOCK', applicability: 'APPLICABLE' };
  backend(w);
  view();
  expect(await screen.findByText('Unallocated Required Blocks')).toBeInTheDocument();
  expect(
    screen.getByText(/A zero missing count does not establish hardware completeness/),
  ).toBeInTheDocument();
  expect(screen.getAllByText('Not verified').length).toBeGreaterThan(0);
});
