import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, it, expect, vi } from 'vitest';
import { App } from '../App';
import { emptyResearch, sourceHref, type ResearchWorkspace } from '../types/research';
import { emptyRequirementWorkspace } from '../types/requirements';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
const requirement = {
  id: 'REQ-001',
  project_id: 'a',
  analysis_id: null,
  content: {
    category: 'GNSS',
    title: 'GNSS cold start',
    description: 'Cold start at most 30 seconds',
    requirement_type: 'NUMERIC',
    target: null,
    unit: 's',
    minimum: null,
    maximum: 30,
    tolerance: null,
    priority: 'MANDATORY',
  },
  review_status: 'APPROVED',
  verification_status: 'UNVERIFIED',
  origin: 'ENGINEER_ADDED',
  confidence: null,
  rationale: '',
  source_text: '',
  assumptions: [],
  dependencies: [],
  revision: 1,
  content_revision: 1,
  created_at: 'today',
  updated_at: 'today',
};
function fixtures(): ResearchWorkspace {
  return {
    ...structuredClone(emptyResearch),
    sources: [
      {
        id: 'SRC-001',
        project_id: 'a',
        title: 'GNSS reference design',
        publisher: 'Texas Instruments',
        manufacturer: 'Texas Instruments',
        url: 'https://www.ti.com/design.pdf',
        canonical_url: 'https://www.ti.com/design.pdf',
        domain: 'www.ti.com',
        source_type: 'REFERENCE_DESIGN',
        trust_tier: 'TIER_1_MANUFACTURER',
        document_number: 'TEST-001',
        document_revision: 'A',
        publication_date: null,
        retrieved_at: 'today',
        content_hash: 'abc123',
        status: 'REVIEW_REQUIRED',
        error_summary: null,
        requirement_ids: ['REQ-001'],
        revision: 1,
        created_at: 'today',
        updated_at: 'today',
      },
    ],
    evidence: [
      {
        id: 'EVID-001',
        project_id: 'a',
        source_id: 'SRC-001',
        requirement_links: [{ requirement_id: 'REQ-001', content_revision: 1 }],
        claim: 'Document describes GNSS receiver and antenna',
        claim_type: 'ARCHITECTURE',
        support_level: 'SUPPORTS',
        extracted_value: null,
        unit: null,
        evidence_text: 'GNSS receiver and antenna support a cold start time of 26 s.',
        locator: {
          page: 7,
          section: null,
          heading: null,
          table: null,
          figure: null,
          anchor: null,
          paragraph: null,
        },
        extraction_method: 'AI_EXTRACTED',
        confidence: 'MEDIUM',
        review_status: 'PENDING_REVIEW',
        source_hash: 'abc123',
        source_chunk_index: 3,
        revision: 1,
        created_at: 'today',
        updated_at: 'today',
      },
    ],
    architectures: [
      {
        id: 'ARCH-001',
        project_id: 'a',
        name: 'Documented GNSS architecture',
        manufacturer: 'Texas Instruments',
        description: 'Receiver and antenna topology from reference design',
        source_ids: ['SRC-001'],
        related_requirement_ids: ['REQ-001'],
        evidence_ids: ['EVID-001'],
        functional_blocks: ['GNSS receiver', 'antenna'],
        architecture_type: 'MANUFACTURER_REFERENCE_DESIGN',
        status: 'AI_IDENTIFIED',
        confidence: 'MEDIUM',
        revision: 1,
        created_at: 'today',
        updated_at: 'today',
      },
    ],
    coverage: [
      {
        requirement_id: 'REQ-001',
        status: 'EVIDENCE_FOUND',
        tier_1_evidence: 1,
        lower_tier_evidence: 0,
        approved_evidence: 0,
        conflicting_evidence: 0,
      },
    ],
  };
}
function backend(initial = emptyResearch) {
  const data = structuredClone(initial);
  let failure = false;
  const request = vi.fn(async (url: string, options?: RequestInit) => {
    const method = options?.method || 'GET';
    const respond = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status });
    if (url.endsWith('/api/projects'))
      return respond(
        ['a', 'b'].map((id) => ({
          id,
          name: `Project ${id.toUpperCase()}`,
          description: 'Hardware project',
          natural_language_requirements: 'GNSS cold start',
          verification_state: 'UNVERIFIED',
        })),
      );
    if (url.endsWith('/requirements'))
      return respond({ ...emptyRequirementWorkspace, requirements: [requirement] });
    if (url.endsWith('/research/config'))
      return respond({
        search_provider: 'MANUAL_URLS',
        automatic_search: false,
        configuration_error: null,
        max_queries: 6,
        max_sources: 8,
        max_extraction_calls: 4,
      });
    if (url.endsWith('/research')) {
      if (failure) throw new Error('offline');
      return respond(url.includes('/projects/a/') ? data : emptyResearch);
    }
    if (method === 'GET' && url.endsWith('/sources/SRC-001'))
      return respond({
        source: data.sources[0],
        chunks: [
          { index: 3, text: data.evidence[0].evidence_text, locator: data.evidence[0].locator },
        ],
      });
    if (url.endsWith('/sources/import')) return respond({ session_id: 'RS-001' }, 202);
    if (url.endsWith('/sources/SRC-001/review')) {
      const body = JSON.parse(options?.body as string);
      data.sources[0].status = body.status;
      data.sources[0].revision++;
      return respond({ saved: true });
    }
    if (url.endsWith('/evidence/EVID-001/approve'))
      return respond(
        {
          error: {
            code: 'INVALID_REQUEST',
            message: 'Approve the source and current baseline first',
          },
        },
        400,
      );
    if (method === 'GET' && url.endsWith('/ai/providers')) return respond([]);
    if (method === 'GET' && url.endsWith('/ai/config')) return respond({ configured: false });
    throw new Error(`Unexpected endpoint ${url}`);
  });
  vi.stubGlobal('fetch', request);
  return {
    request,
    fail: (value: boolean) => {
      failure = value;
    },
  };
}
async function open() {
  window.location.hash = '#/reference-architectures';
  render(<App />);
  await screen.findByRole('option', { name: 'Project A' });
  await screen.findByText(/1 approved requirements/);
  await waitFor(() =>
    expect(screen.queryByText('Loading project research…')).not.toBeInTheDocument(),
  );
}
describe('Live research workspace', () => {
  it('shows empty states and gates research on approved selection while manual import remains available', async () => {
    const mock = backend();
    await open();
    const user = userEvent.setup();
    expect(screen.getByRole('button', { name: /Start research/ })).toBeDisabled();
    expect(screen.getByText(/No sources yet/)).toBeInTheDocument();
    await user.click(screen.getByRole('checkbox', { name: /REQ-001/ }));
    await user.type(
      screen.getByRole('textbox', { name: /Public source URLs/ }),
      'https://www.ti.com/design.pdf',
    );
    await user.click(screen.getByRole('button', { name: 'Import and research URLs' }));
    await waitFor(() =>
      expect(
        mock.request.mock.calls.some(
          ([url, options]) =>
            url.endsWith('/sources/import') &&
            JSON.parse(options?.body as string).requirement_ids[0] === 'REQ-001',
        ),
      ).toBe(true),
    );
    expect(screen.getByRole('button', { name: /Start research/ })).toBeDisabled();
    expect(screen.queryByText('DEMO DATA')).not.toBeInTheDocument();
  });
  it('reviews real source provenance and displays grounded quotes with page links and actionable approval errors', async () => {
    const mock = backend(fixtures());
    await open();
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'SRC-001 · GNSS reference design' }));
    const dialog = screen.getByRole('dialog');
    expect(within(dialog).getByText('abc123')).toBeInTheDocument();
    await user.click(within(dialog).getByRole('button', { name: 'Approve source' }));
    await waitFor(() =>
      expect(within(dialog).getByRole('button', { name: 'Approve source' })).toBeDisabled(),
    );
    expect(
      mock.request.mock.calls.some(
        ([url, options]) =>
          url.endsWith('/sources/SRC-001/review') &&
          JSON.parse(options?.body as string).status === 'APPROVED',
      ),
    ).toBe(true);
    await user.click(within(dialog).getByRole('button', { name: 'Close details' }));
    await user.click(screen.getByRole('tab', { name: /Evidence/ }));
    expect(
      screen.getByText('GNSS receiver and antenna support a cold start time of 26 s.'),
    ).toBeInTheDocument();
    expect(screen.getByRole('link', { name: /SRC-001/ })).toHaveAttribute(
      'href',
      'https://www.ti.com/design.pdf#page=7',
    );
    await user.click(screen.getByRole('button', { name: /EVID-001 ·/ }));
    await user.click(
      within(screen.getByRole('dialog')).getByRole('button', { name: 'Approve evidence' }),
    );
    expect(await screen.findByRole('alert')).toHaveTextContent(
      'Approve the source and current baseline first',
    );
  });
  it('exposes coverage and comparison approval separately from architecture selection', async () => {
    backend(fixtures());
    await open();
    const user = userEvent.setup();
    await user.click(screen.getByRole('tab', { name: 'Coverage' }));
    expect(screen.getByRole('columnheader', { name: 'Conflicts' })).toBeInTheDocument();
    expect(screen.getByText('Evidence found')).toBeInTheDocument();
    await user.click(screen.getByRole('tab', { name: /Architectures/ }));
    await user.click(screen.getByRole('button', { name: /ARCH-001 ·/ }));
    expect(
      within(screen.getByRole('dialog')).getByRole('button', { name: 'Approve for comparison' }),
    ).toBeInTheDocument();
    expect(
      screen.queryByRole('button', { name: /Select architecture|Select winner/ }),
    ).not.toBeInTheDocument();
  });
  it('shows network failure with retry and clears research when projects change', async () => {
    const mock = backend(fixtures());
    mock.fail(true);
    await open();
    expect(await screen.findByRole('alert')).toHaveTextContent('could not be reached');
    mock.fail(false);
    const user = userEvent.setup();
    await user.click(within(screen.getByRole('alert')).getByRole('button', { name: 'Retry' }));
    expect(await screen.findByRole('button', { name: /SRC-001 ·/ })).toBeInTheDocument();
    const select = screen.getByRole('option', { name: 'Project B' }).closest('select')!;
    await user.selectOptions(select, 'b');
    expect(await screen.findByText(/No sources yet/)).toBeInTheDocument();
    expect(screen.queryByText(/SRC-001 ·/)).not.toBeInTheDocument();
  });
  it('never renders unsafe source URL schemes', () => {
    expect(sourceHref('javascript:alert(1)')).toBeUndefined();
    expect(sourceHref('https://user:secret@example.com/a')).toBeUndefined();
    expect(sourceHref('https://www.ti.com/design.pdf')).toBe('https://www.ti.com/design.pdf');
  });
});
