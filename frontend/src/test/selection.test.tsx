import { render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi } from 'vitest';
import { SelectionWorkbench } from '../components/selection/SelectionWorkbench';
import { emptySelectionWorkspace, type SelectionWorkspace } from '../types/selection';
import { emptyBlock } from '../types/functional';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
function fixture(): SelectionWorkspace {
  const w = structuredClone(emptySelectionWorkspace);
  w.prerequisite_met = true;
  w.prerequisite_message = 'Current baselines';
  w.fingerprint = 'selection-current';
  w.upstream_stamp = 'upstream';
  w.technical_stamp = 'technical';
  w.architecture_id = 'SYSARCH-001';
  w.candidate_baseline_id = 'CBASE-001';
  w.candidates.prerequisite_met = true;
  w.candidates.functional_baseline_id = 'FBASE-001';
  w.candidates.power_baseline_id = 'PBASE-001';
  w.candidates.blocks = [
    {
      ...emptyBlock,
      name: 'Test processing',
      id: 'BLOCK-001',
      project_id: 'p',
      architecture_id: 'a',
      selection_id: 's',
      origin: 'ENGINEER_ADDED',
      status: 'APPROVED',
      revision: 1,
      created_at: 'test',
      updated_at: 'test',
      original: emptyBlock,
      review_required: false,
      verification_status: 'UNVERIFIED',
    },
  ];
  w.candidates.components = [
    {
      id: 'COMP-001',
      project_id: 'p',
      manufacturer: 'Synthetic Test Manufacturer',
      manufacturer_part_number: 'TEST-8-R1',
      description: 'Software fixture only',
      category: 'PROCESSOR',
      package: null,
      mounting_type: null,
      product_url: null,
      datasheet_url: null,
      normalized_manufacturer: 'synthetic test manufacturer',
      normalized_mpn: 'TEST-8-R1',
      identity_status: 'IDENTITY_CONFIRMED',
      lifecycle: 'UNKNOWN',
      source_ids: [],
      identity_evidence_ids: [],
      revision: 1,
      created_at: 'test',
      updated_at: 'test',
    },
  ];
  const candidate = {
    id: 'CAND-001',
    component_id: 'COMP-001',
    functional_block_id: 'BLOCK-001',
    status: 'REVIEWED',
    rationale: 'Synthetic review',
    revision: 1,
    created_at: 'test',
  };
  w.candidates.candidates = [candidate];
  w.candidates.baselines = [
    {
      id: 'CBASE-001',
      fingerprint: 'current',
      status: 'CURRENT',
      functional_baseline_id: 'FBASE-001',
      power_baseline_id: 'PBASE-001',
      candidates: [candidate],
      evaluations: [],
      rankings: [],
      unresolved_issues: ['Power unknown'],
      rationale: 'Reviewed test candidate',
      created_at: 'test',
    },
  ];
  w.validation.summary = {
    functional_blocks: 1,
    implemented: 0,
    partial: 0,
    not_implemented: 1,
    not_verified: 0,
    component_types: 0,
    physical_components: 0,
    power_review_required: 0,
    critical_issues: 0,
  };
  w.validation.completeness = [
    {
      block_id: 'BLOCK-001',
      status: 'NOT_IMPLEMENTED',
      selection_ids: [],
      rationale: 'No actual allocation',
    },
  ];
  return w;
}
function backend(w: SelectionWorkspace) {
  const request = vi.fn(async (url: string, options?: RequestInit) => {
    if (options?.method && options.method !== 'GET')
      return new Response(JSON.stringify({ id: 'SEL-001' }));
    if (url.endsWith('/workspace')) return new Response(JSON.stringify(w));
    throw Error(`Unexpected endpoint ${url}`);
  });
  vi.stubGlobal('fetch', request);
  return request;
}
function view() {
  return render(
    <MemoryRouter>
      <SelectionWorkbench projectId="p" />
    </MemoryRouter>,
  );
}
async function open(name: string) {
  const user = userEvent.setup();
  await user.click(await screen.findByRole('button', { name }));
  return { user, dialog: screen.getByRole('dialog') };
}
async function actorAndReason(user: ReturnType<typeof userEvent.setup>, dialog: HTMLElement) {
  await user.type(
    within(dialog).getByLabelText('Engineering rationale'),
    'Explicit test decision with unresolved specifications',
  );
  await user.type(within(dialog).getByLabelText('Local engineer label'), 'Test engineer');
}
describe('Live component selection', () => {
  it('loads real candidate context and requires a local human selection action', async () => {
    const request = backend(fixture());
    view();
    const { user, dialog } = await open('Select reviewed candidate');
    await user.selectOptions(within(dialog).getByLabelText('Selection status'), 'SELECTED');
    await user.clear(within(dialog).getByLabelText('Quantity'));
    await user.type(within(dialog).getByLabelText('Quantity'), '2');
    await user.click(within(dialog).getByLabelText(/I acknowledge unresolved compatibility/));
    await actorAndReason(user, dialog);
    await user.click(within(dialog).getByRole('button', { name: 'Confirm engineer action' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([url]) => url.endsWith('/records/selections'))).toBe(true),
    );
    const body = JSON.parse(
      String(request.mock.calls.find(([url]) => url.endsWith('/records/selections'))![1]!.body),
    );
    expect(body.input).toMatchObject({
      component_id: 'COMP-001',
      quantity: 2,
      status: 'SELECTED',
      acknowledged_unknowns: true,
    });
    expect(body).toMatchObject({
      actor: 'Test engineer',
      expected_fingerprint: 'selection-current',
    });
  });
  it('represents integrated allocations separately from physical quantity', async () => {
    const w = fixture();
    w.selections = [
      {
        id: 'SEL-001',
        project_id: 'p',
        input: {
          component_id: 'COMP-001',
          quantity: 2,
          status: 'SELECTED',
          role: 'PRIMARY',
          origin: 'ENGINEER_SELECTED',
          rationale: 'Two actual fixture instances',
          evidence_ids: [],
          acknowledged_unknowns: true,
          reference_designators: [],
        },
        revision: 1,
        upstream_stamp: 'upstream',
        actor: 'LOCAL_UNAUTHENTICATED:Test',
        created_at: 'test',
        updated_at: 'test',
        deleted: false,
      },
    ];
    w.validation.summary.physical_components = 2;
    const request = backend(w);
    view();
    const { user, dialog } = await open('Allocate component');
    await user.selectOptions(
      within(dialog).getByLabelText('Allocation type'),
      'INTEGRATED_FUNCTION',
    );
    await user.selectOptions(
      within(dialog).getByLabelText('Implementation status'),
      'PARTIALLY_IMPLEMENTED',
    );
    await user.type(
      within(dialog).getByLabelText('Capability and quantity/channel coverage rationale'),
      'Partial processing capability; pin availability remains unknown',
    );
    await actorAndReason(user, dialog);
    await user.click(within(dialog).getByRole('button', { name: 'Confirm engineer action' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([url]) => url.endsWith('/records/allocations'))).toBe(true),
    );
    const body = JSON.parse(
      String(request.mock.calls.find(([url]) => url.endsWith('/records/allocations'))![1]!.body),
    );
    expect(body.input).toMatchObject({
      selection_id: 'SEL-001',
      block_id: 'BLOCK-001',
      allocation_type: 'INTEGRATED_FUNCTION',
      status: 'PARTIALLY_IMPLEMENTED',
    });
  });
  it('keeps unknown comparison and blocking validation visible', async () => {
    backend(fixture());
    view();
    expect(await screen.findByText(/Current validation: Required/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Approve Component Architecture' })).toBeDisabled();
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Compare Candidates' }));
    await user.click(screen.getByLabelText('Synthetic Test Manufacturer · TEST-8-R1'));
    expect(screen.getByText('Unknown (declared; fit requires evidence)')).toBeInTheDocument();
    expect(screen.getAllByText('Unknown').length).toBeGreaterThan(0);
  });
  it('requires rationale, actor and acknowledgment for explicit architecture approval', async () => {
    const w = fixture();
    w.validation.can_approve = true;
    w.validation.fingerprint = w.fingerprint;
    w.saved_validations = [{ ...w.validation, id: 'SVAL-001' }];
    const request = backend(w);
    view();
    const { user, dialog } = await open('Approve Component Architecture');
    await user.type(
      within(dialog).getByLabelText('Approval rationale'),
      'Reviewed all exceptions and unresolved engineering risks',
    );
    await user.type(within(dialog).getByLabelText('Approving local engineer'), 'Test engineer');
    await user.click(within(dialog).getByRole('checkbox'));
    await user.click(
      within(dialog).getByRole('button', { name: 'Confirm component architecture approval' }),
    );
    await waitFor(() =>
      expect(request.mock.calls.some(([url]) => url.endsWith('/approve'))).toBe(true),
    );
    const body = JSON.parse(
      String(request.mock.calls.find(([url]) => url.endsWith('/approve'))![1]!.body),
    );
    expect(body).toMatchObject({
      expected_fingerprint: 'selection-current',
      acknowledged: true,
      actor: 'Test engineer',
    });
  });
  it('gates missing prerequisites and renders backend errors without demo selections', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(
        async () =>
          new Response(JSON.stringify({ error: { message: 'Selection backend unavailable' } }), {
            status: 503,
          }),
      ),
    );
    view();
    expect(await screen.findByRole('alert')).toHaveTextContent('Selection backend unavailable');
    expect(screen.queryByText('TEST-8-R1')).not.toBeInTheDocument();
  });
  it('records a controlled exception against the detected issue without editing its result', async () => {
    const w = fixture();
    w.validation.issues = [
      {
        key: 'COMPAT:SEL-001:BLOCK-001:CRIT-001',
        issue_type: 'INCOMPATIBLE_COMPONENT',
        severity: 'CRITICAL',
        description: 'Confirmed mandatory voltage failure',
        selection_id: 'SEL-001',
        block_ids: ['BLOCK-001'],
        requirement_ids: ['REQ-001'],
        component_ids: ['COMP-001'],
        evidence_ids: [],
        origin: 'RULE_DETECTED',
        status: 'OPEN',
        blocking: true,
        waivable: true,
        exception_id: null,
      },
    ];
    const request = backend(w);
    view();
    const { user, dialog } = await open('Add engineering exceptions');
    for (const [label, value] of [
      ['Exception type', 'Controlled engineering waiver'],
      ['Technical justification', 'Explicit redesign is planned to address voltage conflict'],
      ['Known risk', 'Existing supply is incompatible'],
      ['Required corrective action', 'Revise approved power architecture before implementation'],
      ['Local engineer label', 'Test engineer'],
    ])
      await user.type(within(dialog).getByLabelText(label), value);
    await user.click(within(dialog).getByRole('button', { name: 'Confirm engineer action' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([url]) => url.endsWith('/records/exceptions'))).toBe(true),
    );
    const body = JSON.parse(
      String(request.mock.calls.find(([url]) => url.endsWith('/records/exceptions'))![1]!.body),
    );
    expect(body.input).toMatchObject({
      issue_key: 'COMPAT:SEL-001:BLOCK-001:CRIT-001',
      selection_id: 'SEL-001',
      requirement_ids: ['REQ-001'],
    });
    expect(screen.getByText('Confirmed mandatory voltage failure')).toBeInTheDocument();
  });
});
