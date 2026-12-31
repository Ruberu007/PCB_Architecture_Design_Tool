import { act, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';
import extraction from '../../../crates/server/tests/fixtures/extraction-v1.json';
import { App } from '../App';
import {
  emptyRequirementWorkspace,
  type ProjectRequirement,
  type RequirementContent,
  type RequirementWorkspace,
} from '../types/requirements';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
const source = 'Use low power consumption.';
function fixtures(): RequirementWorkspace {
  const requirements: ProjectRequirement[] = extraction.requirements.map((r, i) => ({
    id: `REQ-${String(i + 1).padStart(3, '0')}`,
    project_id: 'a',
    analysis_id: 'analysis-a',
    content: r.content as RequirementContent,
    origin: r.origin as ProjectRequirement['origin'],
    confidence: r.confidence as ProjectRequirement['confidence'],
    review_status: 'PENDING_REVIEW',
    verification_status: 'UNVERIFIED',
    rationale: r.rationale,
    source_text: r.source_text,
    assumptions: r.assumptions,
    dependencies: [],
    revision: 1,
    content_revision: 1,
    created_at: '2026-10-14T00:00:00Z',
    updated_at: '2026-10-14T00:00:00Z',
  }));
  return {
    requirements,
    analyses: [
      {
        id: 'analysis-a',
        project_id: 'a',
        source_text: source,
        provider: 'OPENAI_COMPATIBLE',
        model: 'mock',
        prompt_version: 'requirements-v1',
        summary: extraction.summary,
        created_at: '2026-10-14T00:00:00Z',
      },
    ],
    missing_information: extraction.missing_information.map((v, i) => ({
      ...v,
      id: `MISS-${i}`,
      kind: 'MISSING_INFORMATION',
      analysis_id: 'analysis-a',
      status: 'OPEN',
      answer: null,
    })) as RequirementWorkspace['missing_information'],
    ambiguities: extraction.ambiguities.map((v, i) => ({
      ...v,
      id: `AMB-${i}`,
      kind: 'AMBIGUITY',
      analysis_id: 'analysis-a',
      status: 'OPEN',
      answer: null,
    })) as RequirementWorkspace['ambiguities'],
    assumptions: [],
    conflicts: [],
  };
}
function backend(initial = emptyRequirementWorkspace) {
  const states: Record<string, RequirementWorkspace> = {
    a: structuredClone(initial),
    b: structuredClone(emptyRequirementWorkspace),
  };
  let nextId = initial.requirements.length + 1;
  let analyze: () => Promise<Response> = async () => {
    states.a = fixtures();
    return response(states.a);
  };
  const request = vi.fn(async (url: string, options?: RequestInit) => {
    const method = options?.method || 'GET';
    if (url.endsWith('/ai/providers'))
      return response([{ provider: 'OPENAI_COMPATIBLE', available: true }]);
    if (url.endsWith('/ai/config'))
      return response({
        configured: true,
        config: {
          provider: 'OPENAI_COMPATIBLE',
          base_url: 'https://provider.test/v1',
          model: 'mock',
        },
        has_api_key: true,
        persistence: 'session',
      });
    if (url.endsWith('/api/projects'))
      return response(
        ['a', 'b'].map((id) => ({
          id,
          name: `Project ${id.toUpperCase()}`,
          description: 'Hardware context',
          natural_language_requirements: source,
          verification_state: 'UNVERIFIED',
        })),
      );
    const match = url.match(/\/projects\/([^/]+)\/requirements(?:\/(.*))?$/);
    if (!match) throw new Error('Unexpected endpoint');
    const [, project, suffix] = match;
    if (suffix === 'analyze') return analyze();
    const state = states[project];
    const input = options?.body ? JSON.parse(options.body as string) : {};
    if (method === 'GET') return response(state);
    if (!suffix && method === 'POST') {
      state.requirements.push({
        ...fixtures().requirements[0],
        id: `REQ-${String(nextId++).padStart(3, '0')}`,
        project_id: project,
        analysis_id: null,
        content: input.content,
        origin: 'ENGINEER_ADDED',
        confidence: null,
        source_text: '',
        rationale: 'Engineer input',
      });
    } else if (suffix) {
      const id = suffix.split('/')[0];
      const r = state.requirements.find((v) => v.id === id)!;
      if (method === 'PATCH') {
        r.content = input.content;
        r.review_status = 'MODIFIED_BY_ENGINEER';
        r.content_revision++;
      }
      if (suffix.endsWith('/review')) r.review_status = input.status;
      if (method === 'DELETE') state.requirements = state.requirements.filter((v) => v.id !== id);
      r.revision++;
    }
    return response(state);
  });
  vi.stubGlobal('fetch', request);
  return {
    request,
    states,
    setAnalysis: (handler: () => Promise<Response>) => {
      analyze = handler;
    },
  };
}
function response(value: unknown, status = 200) {
  return new Response(JSON.stringify(value), { status });
}
async function open(path = '/requirements', initial = emptyRequirementWorkspace) {
  const mock = backend(initial);
  window.location.hash = `#${path}`;
  render(<App />);
  await screen.findByRole('option', { name: 'Project A' });
  await waitFor(() =>
    expect(screen.queryByText('Loading project requirements…')).not.toBeInTheDocument(),
  );
  return mock;
}
describe('Live Milestone 2 requirements', () => {
  it('shows analysis loading, structured results, missing information, ambiguity and provenance without redirecting', async () => {
    const mock = await open();
    const user = userEvent.setup();
    let finish!: (r: Response) => void;
    mock.setAnalysis(
      () =>
        new Promise((resolve) => {
          finish = resolve;
        }),
    );
    await user.click(screen.getByRole('button', { name: 'Analyze requirements' }));
    expect(screen.getByRole('button', { name: 'Analyzing…' })).toBeDisabled();
    expect(screen.getByText('Analyzing requirements…')).toHaveAttribute('role', 'status');
    await act(async () => {
      finish(response(fixtures()));
    });
    expect(await screen.findByText('LTE connectivity technology')).toBeInTheDocument();
    expect(window.location.hash).toBe('#/requirements');
    expect(screen.getByText('What operating temperature range is required?')).toBeInTheDocument();
    expect(screen.getByText('What quantitative power limit is required?')).toBeInTheDocument();
    expect(screen.getAllByText('User stated').length).toBeGreaterThan(0);
    expect(screen.getByText('AI inferred', { selector: 'span' })).toBeInTheDocument();
    expect(screen.queryByText('DEMO DATA')).not.toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'LTE connectivity technology' }));
    const detail = screen.getByRole('dialog');
    expect(within(detail).getByText(extraction.requirements[0].source_text)).toBeInTheDocument();
    expect(within(detail).getByText('Unverified')).toBeInTheDocument();
  });
  it('renders controlled analysis errors without claiming success or losing existing requirements', async () => {
    const mock = await open('/requirements', fixtures());
    const user = userEvent.setup();
    mock.setAnalysis(async () =>
      response(
        {
          error: {
            code: 'INVALID_EXTRACTION',
            message: 'Invalid structured response; nothing was saved.',
          },
        },
        502,
      ),
    );
    await user.click(screen.getByRole('button', { name: 'Analyze requirements' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('nothing was saved');
    expect(screen.getByText('LTE connectivity technology')).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Analyze requirements' })).toBeEnabled();
  });
  it('edits a draft, approves it without verifying it, and shows it in the approved baseline', async () => {
    const mock = await open('/requirements', fixtures());
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Edit REQ-001' }));
    const description = screen.getByLabelText('Requirement description');
    await user.clear(description);
    await user.type(description, 'Engineer revised cellular intent');
    await user.click(screen.getByRole('button', { name: 'Save requirement draft' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(screen.getByText('Modified by engineer', { selector: 'span' })).toBeInTheDocument();
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Approve REQ-001' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Approve REQ-001' }));
    const row = screen.getByText('REQ-001').closest('tr')!;
    expect(await within(row).findByText('Approved')).toBeInTheDocument();
    expect(within(row).getByText('Unverified')).toBeInTheDocument();
    await user.click(
      within(screen.getByRole('navigation', { name: 'Engineering navigation' })).getByText(
        '1. Requirements',
      ),
    );
    await user.click(
      within(screen.getByRole('navigation', { name: 'Engineering navigation' })).getByRole('link', {
        name: /Requirement list/,
      }),
    );
    expect(screen.getByText('Engineer revised cellular intent')).toBeInTheDocument();
    expect(screen.getByText('REQ-002')).toBeInTheDocument();
    await user.click(screen.getByLabelText('Approved only'));
    expect(screen.queryByText('REQ-002')).not.toBeInTheDocument();
    const edit = mock.request.mock.calls.find(([, options]) => options?.method === 'PATCH');
    expect(JSON.parse(edit![1]!.body as string)).toMatchObject({ expected_revision: 1 });
    expect(JSON.parse(edit![1]!.body as string)).not.toHaveProperty('origin');
  });
  it('supports rejection and clarification while unresolved-priority approval stays disabled', async () => {
    await open('/requirements', fixtures());
    const user = userEvent.setup();
    expect(screen.getByRole('button', { name: 'Approve REQ-009' })).toBeDisabled();
    await user.click(screen.getByRole('button', { name: 'Reject REQ-002' }));
    expect(
      await within(screen.getByText('REQ-002').closest('tr')!).findByText('Rejected'),
    ).toBeInTheDocument();
    await user.click(
      within(screen.getByText('REQ-003').closest('tr')!).getByRole('button', {
        name: 'Needs clarification',
      }),
    );
    expect(
      await within(screen.getByText('REQ-003').closest('tr')!).findByText('Needs clarification', {
        selector: 'span',
      }),
    ).toBeInTheDocument();
  });
  it('creates a manual engineer-added draft and isolates project switches', async () => {
    await open('/engineering-requirements');
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Add requirement' }));
    await user.type(screen.getByLabelText('Title'), 'Service indicator');
    await user.type(
      screen.getByLabelText('Requirement description'),
      'Provide an engineer-specified status indicator',
    );
    await user.selectOptions(screen.getByLabelText('Priority'), 'HIGH');
    await user.click(screen.getByRole('button', { name: 'Save requirement draft' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(await screen.findByText('Engineer added', { selector: 'span' })).toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText('Project'), 'b');
    await waitFor(() => expect(screen.queryByText('Service indicator')).not.toBeInTheDocument());
    await user.selectOptions(screen.getByLabelText('Project'), 'a');
    expect(await screen.findByText('Service indicator')).toBeInTheDocument();
  });
  it('approves selected requirements one by one and reports a refusal without losing approvals', async () => {
    const mock = await open('/engineering-requirements', fixtures());
    const user = userEvent.setup();
    const original = mock.request.getMockImplementation()!;
    mock.request.mockImplementation(async (url, options) =>
      url.endsWith('/REQ-002/review')
        ? response({ error: { code: 'REVISION', message: 'Requirement changed.' } }, 409)
        : original(url, options),
    );
    expect(screen.getByRole('checkbox', { name: 'Select REQ-009' })).toBeDisabled();
    for (const id of ['REQ-001', 'REQ-002', 'REQ-003'])
      await user.click(screen.getByRole('checkbox', { name: `Select ${id}` }));
    await user.click(screen.getByRole('button', { name: 'Approve selected (3)' }));
    const reviews = () =>
      mock.request.mock.calls.filter(([url]) => String(url).endsWith('/review'));
    expect(reviews()).toHaveLength(0);
    await user.click(within(screen.getByRole('dialog')).getByRole('button', { name: 'Approve 3' }));
    expect(await screen.findByText(/1 of 3 requirements approved/)).toHaveTextContent(
      'REQ-002 was not approved: Requirement changed.',
    );
    expect(reviews()).toHaveLength(2);
    expect(JSON.parse(reviews()[0][1]!.body as string)).toEqual({
      status: 'APPROVED',
      expected_revision: 1,
    });
    const row = (id: string) => within(screen.getByText(id).closest('tr')!);
    expect(row('REQ-001').getByText('Approved')).toBeInTheDocument();
    expect(row('REQ-002').getByText('Pending review')).toBeInTheDocument();
    expect(row('REQ-003').getByText('Pending review')).toBeInTheDocument();
  });
});
