import { render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi } from 'vitest';
import { VerificationWorkbench } from '../components/verification/VerificationWorkbench';
import type { VerificationWorkspace } from '../types/verification';
import { emptyConditions } from '../types/components';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
function fixture(): VerificationWorkspace {
  const spec = {
    key: 'PRIMARY',
    requirement_ids: ['REQ-001'],
    check_type: 'NUMERIC_MINIMUM',
    parameter: 'ADC_RESOLUTION',
    operation: 'AT_LEAST',
    expected: { kind: 'NUMERIC', minimum: 16, typical: null, maximum: 16 },
    unit: 'bit',
    conditions: emptyConditions,
    peer_conditions: emptyConditions,
    selection_ids: [],
    peer_selection_id: null,
    implementation_id: null,
    quantity_mode: 'EACH_COMPONENT',
    mandatory: true,
    critical: true,
    rationale: 'Approved synthetic criterion',
  };
  const plan = {
    id: 'VPLAN-001',
    input: {
      requirement_id: 'REQ-001',
      method: 'ANALYSIS',
      scope: 'COMPONENT_LEVEL',
      acceptance_criteria: 'At least 16 bit resolution',
      required_inputs: [],
      required_evidence: [],
      planned_checks: [spec],
      status: 'REVIEWED',
      rationale: 'Synthetic software test',
    },
    requirement_revision: 1,
    revision: 1,
  };
  const result = {
    id: 'VER-001',
    requirement_id: 'REQ-001',
    plan_id: plan.id,
    method: 'ANALYSIS',
    scope: 'COMPONENT_LEVEL',
    outcome: 'FAIL',
    execution_state: 'COMPLETED',
    summary: 'Resolution does not meet approved criterion',
    checks: [
      {
        id: 'VCHK-001',
        spec,
        status: 'FAIL',
        actual_value: { kind: 'NUMERIC', minimum: 12, typical: null, maximum: 12 },
        explanation: 'Guaranteed 12 bit is below required 16 bit',
        evidence_ids: [],
        input_references: [],
        calculation_ids: ['VCALC-001'],
        missing_information: [],
        limitations: [],
      },
    ],
    evidence_ids: [],
    calculation_ids: ['VCALC-001'],
    assumptions: [],
    limitations: [],
    reviewed_status: 'PENDING_REVIEW',
  };
  return {
    prerequisite_met: true,
    prerequisite_message: 'Approved synthetic revisions',
    fingerprint: 'current',
    review_stamp: 'reviews',
    baseline_refs: {
      architecture_id: 'SYSARCH-001',
      functional_baseline_id: 'FBASE-001',
      power_baseline_id: 'PBASE-001',
      component_baseline_id: 'COMPBASE-001',
      component_baseline_version: 1,
    },
    requirements: [
      {
        id: 'REQ-001',
        content: {
          title: '16-bit ADC resolution',
          description: 'Synthetic required resolution',
          target: { kind: 'NUMBER', value: 16 },
          unit: 'bit',
        },
        content_revision: 1,
      },
      {
        id: 'REQ-002',
        content: {
          title: 'IP67 enclosure',
          description: 'Physical testing required',
          target: { kind: 'BOOLEAN', value: true },
          unit: 'none',
        },
        content_revision: 1,
      },
    ],
    plans: [plan],
    links: [],
    evidence: [],
    assumptions: [],
    reviews: [],
    runs: [
      {
        id: 'VRUN-001',
        status: 'COMPLETED',
        results: [result],
        calculations: [],
        engine_version: 'verification-v1',
      },
    ],
    results: [result],
    calculations: [
      {
        id: 'VCALC-001',
        formula: 'guaranteed minimum >= approved minimum',
        inputs: [],
        result: result.checks[0].actual_value,
        unit: 'bit',
        calculation_version: 'verification-v1',
        assumptions: [],
      },
    ],
    issues: [
      {
        id: 'VISSUE-001',
        requirement_id: 'REQ-001',
        issue_type: 'CONSTRAINT_FAILED',
        severity: 'HIGH',
        description: 'ADC resolution is insufficient',
        evidence_ids: [],
        status: 'OPEN',
        origin: 'RULE_DETECTED',
      },
    ],
    coverage: {
      total_requirements: 2,
      with_plans: 1,
      with_evidence: 0,
      evaluated: 1,
      pass: 0,
      fail: 1,
      warning: 0,
      not_verified: 0,
      stale: 0,
      planning_percent: 50,
      evaluation_percent: 50,
      pass_percent: 0,
      success_rate_percent: 0,
    },
    baselines: [],
    ai_suggestions: [],
    selections: [],
    components: [],
    parameters: [],
    sources: [],
    blocks: [],
    interfaces: [],
    implementation_options: [],
  } as unknown as VerificationWorkspace;
}
function backend(w = fixture()) {
  const request = vi.fn(
    async (_url: string, init?: RequestInit) =>
      new Response(
        JSON.stringify(!init?.method || init.method === 'GET' ? w : { id: 'new-record' }),
        { status: 200, headers: { 'Content-Type': 'application/json' } },
      ),
  );
  vi.stubGlobal('fetch', request);
  return request;
}
function view() {
  render(
    <MemoryRouter>
      <VerificationWorkbench projectId="p" />
    </MemoryRouter>,
  );
}
async function engineer() {
  const user = userEvent.setup();
  await user.type(await screen.findByLabelText('Engineer name'), 'Test engineer');
  return user;
}
describe('live requirement verification', () => {
  it('shows coverage, failed checks, formulas, unknown requirements and filters', async () => {
    backend();
    view();
    const user = await engineer();
    expect(screen.getByText(/Guaranteed 12 bit/)).toBeInTheDocument();
    expect(screen.getByText(/Planning: 1\/2/)).toBeInTheDocument();
    expect(screen.getByText('ADC resolution is insufficient')).toBeInTheDocument();
    await user.click(screen.getByText(/VCALC-001 · guaranteed/));
    expect(screen.getByText(/Output:.*12/)).toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText('Result filter'), 'FAIL');
    expect(screen.queryByRole('button', { name: /REQ-002 · IP67/ })).not.toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText('Result filter'), 'NOT_RUN');
    expect(screen.getByRole('button', { name: /REQ-002 · IP67/ })).toBeInTheDocument();
  });
  it('runs selected requirements against the current fingerprint', async () => {
    const request = backend();
    view();
    const user = await engineer();
    await user.click(screen.getByLabelText('Select REQ-001 for run'));
    await user.click(screen.getByRole('button', { name: 'Run selected requirements' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([u]) => u.endsWith('/verification/run'))).toBe(true),
    );
    expect(
      JSON.parse(
        String(request.mock.calls.find(([u]) => u.endsWith('/verification/run'))![1]?.body),
      ),
    ).toEqual({
      expected_fingerprint: 'current',
      requirement_ids: ['REQ-001'],
      affected_only: false,
    });
  });
  it('records exceptions without editing FAIL and requires approval acknowledgment', async () => {
    const request = backend();
    view();
    const user = await engineer();
    await user.click(screen.getByRole('button', { name: 'Review result' }));
    let dialog = screen.getByRole('dialog');
    await user.selectOptions(within(dialog).getByLabelText('Review action'), 'EXCEPTION');
    await user.type(
      within(dialog).getByLabelText('Review rationale'),
      'Retain failure pending replacement',
    );
    await user.type(within(dialog).getByLabelText('Known risk'), 'Insufficient resolution');
    await user.type(within(dialog).getByLabelText('Corrective action'), 'Select a suitable ADC');
    await user.click(within(dialog).getByRole('button', { name: 'Record review' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([u]) => u.endsWith('/verification/review'))).toBe(true),
    );
    const body = JSON.parse(
      String(request.mock.calls.find(([u]) => u.endsWith('/verification/review'))![1]?.body),
    );
    expect(body.input.action).toBe('EXCEPTION');
    expect(body.input.outcome).toBeUndefined();
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    await user.click(screen.getByRole('button', { name: 'Approve verification report' }));
    dialog = screen.getByRole('dialog');
    const approve = within(dialog).getByRole('button', { name: 'Approve verification report' });
    expect(approve).toBeDisabled();
    await user.type(
      within(dialog).getByLabelText('Approval rationale'),
      'Reviewed report with unresolved exception',
    );
    await user.click(within(dialog).getByRole('checkbox'));
    await user.click(approve);
    await waitFor(() =>
      expect(request.mock.calls.some(([u]) => u.endsWith('/verification/approve'))).toBe(true),
    );
    expect(
      JSON.parse(
        String(request.mock.calls.find(([u]) => u.endsWith('/verification/approve'))![1]?.body),
      ),
    ).toMatchObject({ expected_review_stamp: 'reviews', acknowledged: true, run_id: 'VRUN-001' });
  });
  it('shows controlled API errors and prerequisite gates', async () => {
    const w = fixture();
    w.prerequisite_met = false;
    backend(w);
    view();
    await engineer();
    expect(screen.getByRole('button', { name: 'Run verification' })).toBeDisabled();
    vi.stubGlobal(
      'fetch',
      vi.fn(
        async () =>
          new Response(
            JSON.stringify({
              error: { code: 'INVALID_REQUEST', message: 'Evidence reference rejected' },
            }),
            { status: 400 },
          ),
      ),
    );
    await userEvent.click(screen.getByRole('button', { name: 'Generate plans' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('Evidence reference rejected');
  });
});
