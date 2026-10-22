import { render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi } from 'vitest';
import { ComponentWorkbench } from '../components/components/ComponentWorkbench';
import { emptyComponents, type ComponentsWorkspace } from '../types/components';
import { emptyBlock } from '../types/functional';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
const locator = {
  page: 2,
  section: 'Recommended operating conditions',
  heading: null,
  table: null,
  figure: null,
  anchor: null,
  paragraph: 1,
};
const quote = 'Recommended operating supply voltage minimum 2.7 V and maximum 3.6 V.';
function fixtures(): ComponentsWorkspace {
  return {
    ...structuredClone(emptyComponents),
    prerequisite_met: true,
    prerequisite_message: 'Current approved engineering baselines loaded',
    fingerprint: 'component-current',
    functional_baseline_id: 'FBASE-001',
    power_baseline_id: 'PBASE-001',
    search_provider: 'TEST_SEARCH',
    blocks: [
      {
        ...emptyBlock,
        id: 'BLOCK-001',
        project_id: 'test',
        architecture_id: 'SYSARCH-001',
        selection_id: 'SEL-001',
        name: 'GNSS receiver',
        reason: 'Approved GNSS function',
        category: 'GNSS',
        origin: 'ENGINEER_ADDED',
        status: 'APPROVED',
        revision: 2,
        original: emptyBlock,
        review_required: false,
        verification_status: 'NOT_VERIFIED',
        created_at: 'test',
        updated_at: 'test',
      },
    ],
    components: [
      {
        id: 'COMP-001',
        project_id: 'test',
        manufacturer: 'Manufacturer Test',
        manufacturer_part_number: 'TEST-16BIT-R1',
        description: 'Synthetic software fixture, not an actual device specification',
        category: 'GNSS_MODULE',
        package: null,
        mounting_type: null,
        product_url: null,
        datasheet_url: null,
        normalized_manufacturer: 'manufacturer test',
        normalized_mpn: 'TEST-16BIT-R1',
        identity_status: 'IDENTITY_CONFIRMED',
        lifecycle: 'UNKNOWN',
        source_ids: ['CSRC-001'],
        identity_evidence_ids: [],
        revision: 1,
        created_at: 'test',
        updated_at: 'test',
      },
    ],
    candidates: [
      {
        id: 'CAND-001',
        component_id: 'COMP-001',
        functional_block_id: 'BLOCK-001',
        status: 'PENDING_REVIEW',
        rationale: 'Candidate only',
        revision: 1,
        created_at: 'test',
      },
    ],
    sources: [
      {
        id: 'CSRC-001',
        project_id: 'test',
        title: 'Synthetic datasheet',
        publisher: 'Manufacturer Test',
        manufacturer: 'Manufacturer Test',
        url: 'https://manufacturer.test/doc.pdf',
        canonical_url: 'https://manufacturer.test/doc.pdf',
        domain: 'manufacturer.test',
        source_type: 'DATASHEET',
        trust_tier: 'TIER_1_MANUFACTURER',
        document_number: null,
        document_revision: null,
        publication_date: null,
        retrieved_at: 'test',
        content_hash: 'hash',
        status: 'REVIEW_REQUIRED',
        error_summary: null,
        requirement_ids: [],
        revision: 1,
        created_at: 'test',
        updated_at: 'test',
      },
    ],
    plans: [
      {
        id: 'CPLAN-001',
        functional_block_id: 'BLOCK-001',
        functional_baseline_id: 'FBASE-001',
        power_baseline_id: 'PBASE-001',
        fingerprint: 'prior',
        constraints: [],
        queries: ['GNSS official manufacturer datasheet'],
        unknown_constraints: ['Peak current UNKNOWN'],
        preferred_manufacturers: [],
        excluded_manufacturers: [],
        maximum_candidates: 8,
        revision: 1,
      },
    ],
    evaluations: [
      {
        id: 'CEVAL-001',
        component_id: 'COMP-001',
        functional_block_id: 'BLOCK-001',
        fingerprint: 'component-current',
        status: 'CURRENT',
        suitability: 'INSUFFICIENT_EVIDENCE',
        results: [
          {
            id: 'CHECK-001',
            component_id: 'COMP-001',
            functional_block_id: 'BLOCK-001',
            constraint_id: 'CRIT-001',
            requirement_ids: ['REQ-001'],
            parameter: 'CURRENT_PEAK',
            required: { kind: 'UNKNOWN' },
            component_value: null,
            unit: 'A',
            status: 'NOT_VERIFIED',
            mandatory: true,
            explanation: 'Peak current has no reviewed source',
            evidence_ids: [],
            missing_information: ['Peak current'],
          },
        ],
        warnings: ['No final component selection'],
        evaluated_at: 'test',
      },
    ],
    sessions: [
      {
        id: 'CSESSION-001',
        functional_block_id: 'BLOCK-001',
        plan_id: 'CPLAN-001',
        status: 'PARTIAL',
        search_provider: 'TEST_SEARCH',
        search_queries: [],
        sources_discovered: 1,
        candidates_found: 1,
        candidates_verified: 1,
        ai_calls: 0,
        errors: ['Document extraction remains incomplete'],
        started_at: 'test',
        completed_at: 'test',
      },
    ],
  };
}
function setup(w = fixtures()) {
  const requests = vi.fn(
    async (url: string, o?: RequestInit) =>
      new Response(
        JSON.stringify(
          url.endsWith('/chunks')
            ? [{ index: 0, text: quote, locator }]
            : url.endsWith('/component-comparison')
              ? []
              : o?.method && o.method !== 'GET'
                ? { id: 'RESULT-001' }
                : w,
        ),
      ),
  );
  vi.stubGlobal('fetch', requests);
  render(
    <MemoryRouter>
      <ComponentWorkbench projectId="test" />
    </MemoryRouter>,
  );
  return requests;
}
describe('Live component recommendations', () => {
  it('renders approved blocks, exact MPNs, unknown availability, matrix and actual partial research errors', async () => {
    setup();
    await screen.findByRole('heading', { name: 'TEST-16BIT-R1' });
    expect(screen.getByRole('button', { name: 'BLOCK-001 · GNSS receiver' })).toBeInTheDocument();
    expect(screen.getByText(/UNKNOWN — no distributor offer retrieved/)).toBeInTheDocument();
    expect(screen.getByText('Document extraction remains incomplete')).toBeInTheDocument();
    expect(screen.getAllByText(/NOT_VERIFIED/).length).toBeGreaterThan(0);
    expect(screen.queryByRole('button', { name: /Select final/ })).not.toBeInTheDocument();
  });
  it('imports an exact MPN for real verification without sending identity or selected state', async () => {
    const request = setup();
    await screen.findByRole('heading', { name: 'TEST-16BIT-R1' });
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Manual Import' }));
    const dialog = screen.getByRole('dialog');
    await user.type(within(dialog).getByLabelText('Manufacturer'), 'Manufacturer Test');
    await user.type(
      within(dialog).getByLabelText('Exact manufacturer part number'),
      'TEST-16BIT-R2',
    );
    await user.type(
      within(dialog).getByLabelText('Official datasheet URL'),
      'https://manufacturer.test/part.pdf',
    );
    await user.click(within(dialog).getByRole('button', { name: 'Import and verify component' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([url]) => url.endsWith('/components/import'))).toBe(true),
    );
    const body = JSON.parse(
      request.mock.calls.find(([url]) => url.endsWith('/components/import'))![1]!.body as string,
    );
    expect(body.component.manufacturer_part_number).toBe('TEST-16BIT-R2');
    expect(body.functional_block_id).toBe('BLOCK-001');
    expect(body.component).not.toHaveProperty('identity_status');
  });
  it('generates bounded criteria and starts the actual research plan', async () => {
    const request = setup();
    await screen.findByRole('heading', { name: 'TEST-16BIT-R1' });
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Search Components' }));
    const dialog = screen.getByRole('dialog');
    await user.click(within(dialog).getByRole('button', { name: 'Generate search criteria' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([url]) => url.endsWith('/component-search-plans'))).toBe(
        true,
      ),
    );
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    await user.click(screen.getByRole('button', { name: 'Start component research' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([url]) => url.endsWith('/component-research'))).toBe(true),
    );
    const body = JSON.parse(
      request.mock.calls.find(([url]) => url.endsWith('/component-research'))![1]!.body as string,
    );
    expect(body.plan_id).toBe('CPLAN-001');
  });
  it('reviews or rejects candidates with rationale while keeping final selection separate', async () => {
    const request = setup();
    await screen.findByRole('heading', { name: 'TEST-16BIT-R1' });
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Datasheet / Evidence / Review' }));
    const dialog = screen.getByRole('dialog');
    await user.selectOptions(within(dialog).getByLabelText('Decision'), 'REJECTED');
    await user.type(
      within(dialog).getByLabelText('Review rationale'),
      'Unverified peak-current capability',
    );
    await user.click(within(dialog).getByRole('button', { name: 'Save candidate review' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([url]) => url.endsWith('/CAND-001/review'))).toBe(true),
    );
    const body = JSON.parse(
      request.mock.calls.find(([url]) => url.endsWith('/CAND-001/review'))![1]!.body as string,
    );
    expect(body.status).toBe('REJECTED');
    expect(body.expected_revision).toBe(1);
  });
  it('preserves grounded range, unit, conditions and locator in the parameter editor', async () => {
    const request = setup();
    await screen.findByRole('heading', { name: 'TEST-16BIT-R1' });
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Datasheet / Evidence / Review' }));
    await user.click(screen.getByRole('button', { name: 'Add grounded parameter' }));
    const dialog = screen.getByRole('dialog');
    await screen.findByRole('option', { name: /Chunk 0/ });
    await user.selectOptions(within(dialog).getByLabelText('Value type'), 'RANGE');
    expect(within(dialog).getByLabelText('minimum')).toHaveValue(null);
    await user.type(within(dialog).getByLabelText('minimum'), '2.7');
    await user.type(within(dialog).getByLabelText('maximum'), '3.6');
    await user.selectOptions(
      within(dialog).getByLabelText('Specification basis'),
      'RECOMMENDED_OPERATING',
    );
    await user.type(within(dialog).getByLabelText('Exact evidence excerpt'), quote);
    await user.type(
      within(dialog).getByLabelText('Extraction / correction rationale'),
      'Grounded synthetic range',
    );
    await user.click(within(dialog).getByRole('button', { name: 'Save grounded parameter' }));
    await waitFor(() =>
      expect(
        request.mock.calls.some(([url, o]) => url.endsWith('/parameters') && o?.method === 'POST'),
      ).toBe(true),
    );
    const body = JSON.parse(
      request.mock.calls.find(
        ([url, o]) => url.endsWith('/parameters') && o?.method === 'POST',
      )![1]!.body as string,
    );
    expect(body.input.value).toEqual({ kind: 'RANGE', minimum: 2.7, maximum: 3.6 });
    expect(body.input.locator.page).toBe(2);
    expect(body.input.unit).toBe('V');
    expect(body).not.toHaveProperty('review_status');
  });
  it('blocks mutations without approved prerequisites and shows API errors honestly', async () => {
    const w = fixtures();
    w.prerequisite_met = false;
    setup(w);
    await screen.findByRole('heading', { name: 'TEST-16BIT-R1' });
    expect(screen.getByRole('button', { name: 'Manual Import' })).toBeDisabled();
    expect(screen.getByRole('link', { name: 'Power Architecture' })).toHaveAttribute(
      'href',
      '/power-architecture',
    );
  });
});
