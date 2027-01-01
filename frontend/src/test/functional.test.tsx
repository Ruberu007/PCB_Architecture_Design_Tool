import { render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, it, expect, vi } from 'vitest';
import { App } from '../App';
import {
  emptyFunctional,
  emptyBlock,
  type FunctionalWorkspace,
  type FunctionalBlock,
} from '../types/functional';
import { emptyRequirementWorkspace } from '../types/requirements';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
function fixtures(): FunctionalWorkspace {
  const input = {
    ...emptyBlock,
    name: 'GNSS positioning function',
    description: 'Conceptual receiver function, no component selected',
    category: 'GNSS' as const,
    reason: 'Approved GNSS requirement',
    requirement_ids: ['REQ-001'],
    assumptions: ['Antenna architecture unknown'],
  };
  const block: FunctionalBlock = {
    ...input,
    id: 'BLOCK-001',
    project_id: 'a',
    architecture_id: 'SYSARCH-001',
    selection_id: 'SEL-001',
    origin: 'AI_SUGGESTED',
    status: 'PENDING_REVIEW',
    revision: 1,
    original: input,
    created_at: 'today',
    updated_at: 'today',
    review_required: false,
    verification_status: 'NOT_VERIFIED',
  };
  return {
    ...structuredClone(emptyFunctional),
    fingerprint: 'functional-current',
    selection_current: true,
    selection: {
      id: 'SEL-001',
      architecture_id: 'SYSARCH-001',
      architecture_revision: 1,
      comparison_id: 'CMP-001',
      evaluation_id: 'EVAL-001',
      fingerprint: 'm4-current',
      rationale: 'Explicit planning decision',
      actor: 'LOCAL_ENGINEER',
      acknowledged: true,
      known_risks: [],
      unverified_requirements: [],
      selected_at: 'today',
      status: 'CURRENT',
      requirement_revisions: [['REQ-001', 1]],
      evidence_revisions: [],
      baseline: {
        id: 'SYSARCH-001',
        project_id: 'a',
        name: 'Synthetic wearable concept',
        description: 'No real product evidence',
        architecture_type: 'ENGINEER_DEFINED',
        origin: 'ENGINEER_CREATED',
        status: 'SELECTED_BY_ENGINEER',
        revision: 1,
        reference_ids: [],
        capabilities: [],
        assumptions: [],
        limitations: [],
        integration_compatibility: 'NOT_VERIFIED',
        verification_status: 'UNVERIFIED',
        created_at: 'today',
        updated_at: 'today',
      },
    },
    blocks: [block],
    approved_requirements: [
      {
        id: 'REQ-001',
        project_id: 'a',
        analysis_id: null,
        content: {
          category: 'GNSS',
          title: 'GNSS positioning',
          description: 'Positioning required',
          requirement_type: 'BOOLEAN',
          target: { kind: 'BOOLEAN', value: true },
          unit: null,
          minimum: null,
          maximum: null,
          tolerance: null,
          priority: 'MANDATORY',
        },
        origin: 'ENGINEER_ADDED',
        confidence: null,
        verification_status: 'UNVERIFIED',
        review_status: 'APPROVED',
        rationale: '',
        source_text: '',
        assumptions: [],
        dependencies: [],
        revision: 1,
        content_revision: 1,
        created_at: 'today',
        updated_at: 'today',
      },
    ],
    allocation_matrix: [
      {
        requirement_id: 'REQ-001',
        title: 'GNSS positioning',
        mandatory: true,
        block_ids: ['BLOCK-001'],
        evidence_ids: [],
        status: 'NEEDS_REVIEW',
        explanation: 'Human allocation review is pending',
      },
    ],
    allocations: [
      {
        id: 'ALLOC-001',
        block_id: 'BLOCK-001',
        requirement_id: 'REQ-001',
        reason: 'Positioning responsibility',
        partial: false,
        evidence_ids: [],
        origin: 'AI_SUGGESTED',
        status: 'PENDING_REVIEW',
        revision: 1,
      },
    ],
    issues: [
      {
        id: 'FI-missing',
        category: 'MISSING_ALLOCATION',
        severity: 'CRITICAL',
        description: 'GNSS allocation needs human review',
        block_ids: ['BLOCK-001'],
        requirement_ids: ['REQ-001'],
        evidence_ids: [],
        origin: 'RULE_DETECTED',
        status: 'OPEN',
        rationale: '',
        suggested_category: 'GNSS',
        suggested_name: 'GNSS positioning',
      },
    ],
    dependencies: [
      {
        id: 'DEP-001',
        source_block_id: 'BLOCK-001',
        target_block_id: 'BLOCK-002',
        dependency_type: 'COMMUNICATES_WITH',
        necessity: 'CONDITIONALLY_REQUIRED',
        reason: 'Conditional host exchange',
        evidence_ids: [],
        origin: 'AI_SUGGESTED',
        status: 'PENDING_REVIEW',
        revision: 1,
      },
    ],
    interfaces: [
      {
        id: 'IF-001',
        source_block_id: 'BLOCK-001',
        target_block_id: 'BLOCK-002',
        interface_type: 'OTHER',
        direction: 'UNSPECIFIED',
        description: 'Unresolved host link',
        parameters: [{ name: 'Logic level', value: null, unit: 'V', evidence_ids: [] }],
        evidence_ids: [],
        assumptions: ['Electrical requirements unknown'],
        origin: 'AI_SUGGESTED',
        status: 'PENDING_REVIEW',
        revision: 1,
      },
    ],
  };
}
function backend(w: FunctionalWorkspace) {
  const calls: { url: string; method: string; body: Record<string, unknown> }[] = [];
  const fetch = vi.fn(async (url: string, options?: RequestInit) => {
    const method = options?.method || 'GET';
    const body = options?.body ? JSON.parse(String(options.body)) : {};
    calls.push({ url, method, body });
    if (url.endsWith('/projects'))
      return new Response(
        JSON.stringify(
          ['a', 'b'].map((id) => ({
            id,
            name: `Project ${id.toUpperCase()}`,
            description: 'Synthetic test',
            natural_language_requirements: 'GNSS',
            verification_state: 'UNVERIFIED',
            created_at: 'today',
            updated_at: 'today',
          })),
        ),
      );
    if (url.endsWith('/ai/config'))
      return new Response(
        JSON.stringify({ configured: false, has_api_key: false, persistence: 'session' }),
      );
    if (url.endsWith('/ai/providers')) return new Response(JSON.stringify([]));
    if (url.endsWith('/requirements'))
      return new Response(JSON.stringify(emptyRequirementWorkspace));
    if (url.endsWith('/functional-workspace'))
      return new Response(JSON.stringify(url.includes('/b/') ? emptyFunctional : w));
    if (url.endsWith('/functional-architecture/validate')) {
      w.validations.push({
        id: 'FVAL-001',
        fingerprint: w.fingerprint,
        created_at: 'today',
        issues: w.issues,
        allocations: w.allocation_matrix,
      });
      return new Response(JSON.stringify({ id: 'FVAL-001' }));
    }
    if (url.endsWith('/functional-architecture/approve')) {
      if (!body.acknowledged)
        return new Response(
          JSON.stringify({
            error: {
              code: 'ACK_REQUIRED',
              message: 'Explicit acknowledgment is required for unresolved issues',
            },
          }),
          { status: 400 },
        );
      w.baselines.push({
        id: 'FBASE-001',
        project_id: 'a',
        architecture_id: 'SYSARCH-001',
        selection_id: 'SEL-001',
        fingerprint: w.fingerprint,
        status: 'CURRENT',
        rationale: body.rationale,
        acknowledged: true,
        actor: 'LOCAL_ENGINEER',
        created_at: 'today',
        blocks: w.blocks,
        dependencies: [],
        interfaces: [],
        allocations: [],
        issues: w.issues,
        assumptions: [],
        requirement_revisions: [['REQ-001', 1]],
        evidence_revisions: [],
      });
      return new Response(JSON.stringify({ id: 'FBASE-001' }));
    }
    if (url.endsWith('/functional-blocks') && method === 'POST') {
      const input = body as unknown as typeof emptyBlock;
      w.blocks.push({
        ...w.blocks[0],
        ...input,
        id: 'BLOCK-003',
        original: input,
        origin: 'ENGINEER_ADDED',
        status: 'DRAFT',
      });
      return new Response(JSON.stringify({ id: 'BLOCK-003' }));
    }
    if (url.endsWith('/functional-blocks/BLOCK-001') && method === 'PATCH') {
      Object.assign(w.blocks[0], body.input, { revision: 2, status: 'DRAFT' });
      return new Response(JSON.stringify({ id: 'BLOCK-001' }));
    }
    if (url.endsWith('/review')) return new Response(JSON.stringify({ saved: true }));
    throw new Error(`Unexpected endpoint ${method} ${url}`);
  });
  vi.stubGlobal('fetch', fetch);
  return { fetch, calls };
}
async function open() {
  window.location.hash = '#/functional-blocks';
  render(<App />);
  await screen.findByRole('option', { name: 'Project A' });
  await screen.findByRole('tab', { name: 'Blocks' });
}
describe('Live functional architecture', () => {
  it('renders backend diagram, block table, details and retained provenance', async () => {
    backend(fixtures());
    await open();
    const user = userEvent.setup();
    await user.click(screen.getByRole('tab', { name: 'Diagram' }));
    expect(
      screen.getByRole('region', { name: 'Live functional block diagram' }),
    ).toBeInTheDocument();
    expect(screen.getByLabelText('Show interfaces')).toBeChecked();
    expect(screen.getByText('GNSS positioning function')).toBeInTheDocument();
    await user.click(screen.getByRole('tab', { name: 'Blocks' }));
    expect(
      screen.getByRole('table', { name: 'Persisted functional block register' }),
    ).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'View BLOCK-001' }));
    const d = screen.getByRole('dialog');
    expect(within(d).getByText('Approved GNSS requirement')).toBeInTheDocument();
    expect(within(d).getByText('AI_SUGGESTED')).toBeInTheDocument();
    expect(within(d).getByText('Original suggestion (retained)')).toBeInTheDocument();
  });
  it('shows dependencies, unknown interfaces, allocation reasons and missing functions', async () => {
    backend(fixtures());
    await open();
    const user = userEvent.setup();
    await user.click(screen.getByRole('tab', { name: 'Dependencies' }));
    expect(screen.getByText('Conditional host exchange')).toBeInTheDocument();
    await user.click(screen.getByRole('tab', { name: 'Interfaces' }));
    expect(screen.getByText(/Logic level: Unknown V/)).toBeInTheDocument();
    await user.click(screen.getByRole('tab', { name: 'Requirement allocation' }));
    expect(
      screen.getByRole('table', { name: 'Approved requirement allocation matrix' }),
    ).toHaveTextContent('Needs review');
    await user.click(screen.getByRole('button', { name: 'ALLOC-001 · Pending review' }));
    expect(
      within(screen.getByRole('dialog')).getByText(/Positioning responsibility/),
    ).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Close details' }));
    await user.click(screen.getByRole('tab', { name: 'Missing functions' }));
    expect(screen.getByText('GNSS allocation needs human review')).toBeInTheDocument();
    expect(
      screen.getByRole('button', { name: 'Add suggested block: GNSS positioning' }),
    ).toBeEnabled();
  });
  it('adds and edits functions while stripping protected status, origin and ID fields', async () => {
    const { calls } = backend(fixtures());
    await open();
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Add functional block' }));
    let d = screen.getByRole('dialog');
    await user.type(within(d).getByLabelText('Block name'), 'Status indication');
    await user.type(within(d).getByLabelText('Description'), 'Conceptual user indication');
    await user.type(
      within(d).getByLabelText('Reason for this function'),
      'Explicit engineer investigation',
    );
    await user.click(within(d).getByRole('button', { name: 'Save functional block' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(calls.some((c) => c.method === 'POST' && c.body.name === 'Status indication')).toBe(
      true,
    );
    await user.click(screen.getByRole('tab', { name: 'Blocks' }));
    await user.click(screen.getByRole('button', { name: 'Edit BLOCK-001' }));
    d = screen.getByRole('dialog');
    await user.clear(within(d).getByLabelText('Block name'));
    await user.type(within(d).getByLabelText('Block name'), 'Reviewed GNSS function');
    await user.click(within(d).getByRole('button', { name: 'Save functional block' }));
    await waitFor(() => expect(calls.some((c) => c.method === 'PATCH')).toBe(true));
    const update = calls.find((c) => c.method === 'PATCH')!;
    expect(update.body.expected_revision).toBe(1);
    for (const key of ['id', 'status', 'origin']) expect(update.body.input).not.toHaveProperty(key);
  });
  it('requires current validation, rationale and acknowledgment for human baseline approval', async () => {
    backend(fixtures());
    await open();
    const user = userEvent.setup();
    await user.click(screen.getByRole('tab', { name: 'Human review' }));
    expect(screen.getByRole('button', { name: 'Approve functional architecture' })).toBeDisabled();
    await user.click(screen.getByRole('button', { name: 'Validate functional architecture' }));
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Approve functional architecture' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Approve functional architecture' }));
    const d = screen.getByRole('dialog');
    expect(within(d).getByText(/unresolved critical issues/)).toBeInTheDocument();
    await user.type(
      within(d).getByLabelText('Approval rationale'),
      'Engineer accepts functional planning uncertainty',
    );
    await user.click(
      within(d).getByRole('button', { name: 'Confirm functional baseline approval' }),
    );
    expect(
      await within(d).findByText('Explicit acknowledgment is required for unresolved issues'),
    ).toBeInTheDocument();
    await user.click(within(d).getByRole('checkbox'));
    await user.click(
      within(d).getByRole('button', { name: 'Confirm functional baseline approval' }),
    );
    expect(await screen.findByText('FBASE-001 · Current')).toBeInTheDocument();
    expect(screen.getAllByText(/Local engineer/).length).toBeGreaterThan(0);
  });
  it('blocks generation without a current selected architecture', async () => {
    const w = fixtures();
    w.selection = null;
    w.selection_current = false;
    w.blocks = [];
    backend(w);
    await open();
    expect(
      screen.getByRole('heading', { name: 'No system architecture has been selected.' }),
    ).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Open Architecture Comparison' })).toHaveAttribute(
      'href',
      '#/architecture-comparison',
    );
    expect(screen.getByRole('button', { name: 'AI functional decomposition' })).toBeDisabled();
  });
  it('clears prior project data and exposes a retryable network failure', async () => {
    const { fetch } = backend(fixtures());
    await open();
    const user = userEvent.setup();
    await user.selectOptions(screen.getByLabelText('Project'), 'b');
    expect(
      await screen.findByRole('heading', { name: 'No system architecture has been selected.' }),
    ).toBeInTheDocument();
    expect(screen.queryByText('Synthetic wearable concept')).not.toBeInTheDocument();
    fetch.mockImplementation(async () => {
      throw new Error('offline');
    });
    await user.click(screen.getByRole('button', { name: 'Refresh functional architecture' }));
    expect(await screen.findByRole('alert')).toBeInTheDocument();
  });
});

it('keeps historical issue decisions visible without applying them to changed conditions', async () => {
  const w = fixtures();
  w.issue_review_history = [
    {
      issue_id: 'FI-legacy',
      selection_id: 'SEL-old',
      status: 'ACCEPTED_RISK',
      rationale: 'Decision for the previous engineering condition',
      applicable: false,
    },
  ];
  backend(w);
  await open();
  await userEvent.setup().click(screen.getByRole('tab', { name: 'Engineering issues' }));
  expect(screen.getByText('Functional issue decision history')).toBeInTheDocument();
  expect(screen.getByText('Decision for the previous engineering condition')).toBeInTheDocument();
  expect(
    screen.getByText('Historical decision; current condition requires review'),
  ).toBeInTheDocument();
});
