import { render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, it, expect, vi } from 'vitest';
import { App } from '../App';
import { emptyRequirementWorkspace } from '../types/requirements';
import { emptyResearch } from '../types/research';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
function fixtures() {
  const architecture = (id: string) => ({
    id,
    project_id: 'a',
    name: `Architecture ${id}`,
    description: 'Conceptual wearable system',
    architecture_type: 'ENGINEER_DEFINED',
    origin: 'ENGINEER_CREATED',
    status: 'DRAFT',
    revision: 1,
    reference_ids: [],
    capabilities: [],
    assumptions: [],
    limitations: [],
    integration_compatibility: 'NOT_VERIFIED',
    verification_status: 'UNVERIFIED',
    created_at: 'today',
    updated_at: 'today',
  });
  const result = (id: string) => ({
    architecture_id: id,
    architecture_revision: 1,
    coverage: [
      {
        architecture_id: id,
        requirement_id: 'REQ-001',
        status: 'UNKNOWN',
        evidence_ids: [],
        explanation: 'No current approved GNSS evidence is linked',
        missing_information: ['GNSS investigation needed'],
        assessment_method: 'EVIDENCE_BASED',
        mandatory: true,
        missing_capability: true,
      },
    ],
    eligibility: 'INSUFFICIENT_EVIDENCE',
    feasibility: 'INSUFFICIENT_EVIDENCE',
    scores: [
      {
        criterion_id: 'POWER',
        normalized: null,
        raw_value: null,
        contribution: null,
        method: 'ENGINEER_RATED',
        rationale: 'Unknown power budget',
        evidence_ids: [],
      },
    ],
    score_completeness: 0,
    weighted_score: null,
    known_contribution: 0,
    risk_ids: [],
    unresolved: ['REQ-001: UNKNOWN'],
  });
  const results = ['SYSARCH-001', 'SYSARCH-002'].map(result);
  return {
    workspace: {
      architectures: ['SYSARCH-001', 'SYSARCH-002'].map(architecture),
      risks: [
        {
          id: 'RISK-001',
          architecture_id: 'SYSARCH-001',
          category: 'POWER',
          description: 'Unknown startup power budget',
          likelihood: null,
          impact: null,
          mitigation: 'Measure peak current',
          evidence_ids: [],
          origin: 'AI_IDENTIFIED',
          status: 'PENDING_REVIEW',
          score: null,
          severity: 'UNKNOWN',
          revision: 1,
          updated_at: 'today',
        },
      ],
      comparisons: [
        {
          id: 'CMP-001',
          name: 'Wearable alternatives',
          architecture_ids: ['SYSARCH-001', 'SYSARCH-002'],
          criteria: [
            {
              id: 'POWER',
              name: 'Power efficiency',
              category: 'POWER',
              description: 'Engineer preference',
              weight: 100,
              direction: 'HIGHER_IS_BETTER',
              evaluation_method: 'ENGINEER_RATED',
              enabled: true,
              normalization: 'ENGINEER_RATED',
              minimum: null,
              maximum: null,
              target: null,
              unit: null,
            },
          ],
          ratings: [],
          revision: 1,
          status: 'READY_FOR_REVIEW',
          created_at: 'today',
          evaluations: [
            {
              id: 'EVAL-001',
              fingerprint: 'fingerprint',
              status: 'CURRENT',
              evaluated_at: 'today',
              results,
              inputs: {},
            },
          ],
          recommendations: [
            {
              id: 'REC-001',
              comparison_id: 'CMP-001',
              evaluation_id: 'EVAL-001',
              provider: 'MOCK',
              model: 'mock',
              outcome: 'INSUFFICIENT_EVIDENCE',
              recommended_architecture_ids: [],
              rationale: 'Runtime is not established',
              strengths: [],
              weaknesses: ['GNSS evidence is incomplete'],
              risks: ['Unverified interfaces'],
              unresolved_questions: ['Need runtime measurements'],
              evidence_ids: [],
              confidence: 'LOW',
              review_status: 'PENDING_REVIEW',
              created_at: 'today',
            },
          ],
        },
      ],
      selections: [] as object[],
      severity_bands: { medium: 5, high: 10, critical: 17 },
      fingerprint: 'fingerprint',
    },
    assessments: results,
  };
}
function backend() {
  const data = fixtures();
  let failure = false;
  const req = {
    id: 'REQ-001',
    project_id: 'a',
    analysis_id: null,
    content: {
      category: 'GNSS',
      title: 'GNSS positioning',
      description: 'GNSS positioning is mandatory',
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
  };
  const request = vi.fn(async (url: string, options?: RequestInit) => {
    const response = (body: unknown, status = 200) =>
      new Response(JSON.stringify(body), { status });
    if (url.endsWith('/api/projects'))
      return response(
        ['a', 'b'].map((id) => ({
          id,
          name: `Project ${id.toUpperCase()}`,
          description: 'Wearable',
          natural_language_requirements: 'GNSS positioning',
          verification_state: 'UNVERIFIED',
        })),
      );
    if (url.endsWith('/requirements'))
      return response({ ...emptyRequirementWorkspace, requirements: [req] });
    if (url.endsWith('/research')) return response(emptyResearch);
    if (url.endsWith('/comparison-workspace')) {
      if (failure) throw new Error('offline');
      return response(
        url.includes('/projects/a/')
          ? data
          : {
              workspace: {
                ...data.workspace,
                architectures: [],
                risks: [],
                comparisons: [],
                selections: [],
              },
              assessments: [],
            },
      );
    }
    if (url.endsWith('/ai/providers')) return response([]);
    if (url.endsWith('/ai/config')) return response({ configured: false });
    if (url.endsWith('/select')) {
      const body = JSON.parse(options?.body as string);
      if (!body.acknowledged)
        return response(
          {
            error: {
              code: 'INVALID_REQUEST',
              message: 'Explicit acknowledgment is required for unknowns and open risks',
            },
          },
          400,
        );
      data.workspace.selections = [
        {
          id: 'SEL-001',
          architecture_id: 'SYSARCH-001',
          architecture_revision: 1,
          comparison_id: 'CMP-001',
          evaluation_id: 'EVAL-001',
          fingerprint: 'fingerprint',
          rationale: body.rationale,
          actor: 'LOCAL_ENGINEER',
          acknowledged: true,
          known_risks: [],
          unverified_requirements: ['REQ-001: UNKNOWN'],
          selected_at: 'today',
          status: 'CURRENT',
          requirement_revisions: [['REQ-001', 1]],
          evidence_revisions: [],
          baseline: data.workspace.architectures[0],
        },
      ];
      return response({ selection_id: 'SEL-001' });
    }
    if (url.endsWith('/system-architectures') && options?.method === 'POST')
      return response({ id: 'SYSARCH-003' }, 201);
    if (url.endsWith('/criteria') || url.endsWith('/evaluate') || url.endsWith('/ratings'))
      return response({ saved: true });
    throw new Error(`Unexpected endpoint ${url}`);
  });
  vi.stubGlobal('fetch', request);
  return {
    data,
    request,
    fail: (v: boolean) => {
      failure = v;
    },
  };
}
async function open() {
  window.location.hash = '#/architecture-comparison';
  render(<App />);
  await screen.findByRole('option', { name: 'Project A' });
  await screen.findByText('SYSARCH-001 · Architecture SYSARCH-001');
}
describe('Live architecture comparison', () => {
  it('renders real candidates and conceptual creation without using demo winner state', async () => {
    const b = backend();
    await open();
    expect(screen.queryByText('DEMO DATA')).not.toBeInTheDocument();
    expect(screen.getAllByText(/INSUFFICIENT EVIDENCE/).length).toBeGreaterThan(0);
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Create architecture manually' }));
    const d = screen.getByRole('dialog');
    await user.type(within(d).getByRole('textbox', { name: 'Name' }), 'Architecture C');
    await user.type(
      within(d).getByRole('textbox', { name: 'Description' }),
      'Unverified third alternative',
    );
    await user.click(within(d).getByRole('button', { name: 'Save architecture' }));
    await waitFor(() =>
      expect(
        b.request.mock.calls.some(
          ([url, options]) => url.endsWith('/system-architectures') && options?.method === 'POST',
        ),
      ).toBe(true),
    );
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });
  it('shows unknown coverage, inspectable missing capability cells, and incomplete weighted results', async () => {
    backend();
    await open();
    const user = userEvent.setup();
    await user.click(screen.getByRole('tab', { name: 'Coverage' }));
    await user.click(screen.getAllByRole('button', { name: 'UNKNOWN · Missing capability' })[0]);
    expect(
      within(screen.getByRole('dialog')).getByText('No current approved GNSS evidence is linked'),
    ).toBeInTheDocument();
    expect(
      within(screen.getByRole('dialog')).getByText('GNSS investigation needed'),
    ).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'Close details' }));
    await user.click(screen.getByRole('tab', { name: 'Decision matrix' }));
    expect(screen.getAllByText('INCOMPLETE / NOT RANKABLE')).toHaveLength(2);
    expect(screen.getAllByText('0.0%')).toHaveLength(2);
  });
  it('validates weights before submission and keeps AI recommendations visually separate', async () => {
    const b = backend();
    await open();
    const user = userEvent.setup();
    await user.click(screen.getByRole('tab', { name: 'Criteria' }));
    const weight = screen.getByRole('spinbutton', { name: 'Weight for POWER (%)' });
    await user.clear(weight);
    await user.type(weight, '90');
    expect(screen.getByRole('alert')).toHaveTextContent('Weight total: 90%');
    expect(screen.getByRole('button', { name: 'Save criteria and weights' })).toBeDisabled();
    expect(b.request.mock.calls.some(([url]) => url.endsWith('/criteria'))).toBe(false);
    await user.click(screen.getByRole('tab', { name: 'AI recommendation' }));
    expect(screen.getByText('Runtime is not established')).toBeInTheDocument();
    expect(screen.getByText('LOW reasoning confidence', { exact: false })).toBeInTheDocument();
    expect(screen.queryByText('SELECTED BY ENGINEER')).not.toBeInTheDocument();
  });
  it('shows AI risks as unreviewed estimates with unknown likelihood and impact', async () => {
    backend();
    await open();
    await userEvent.setup().click(screen.getByRole('tab', { name: 'Risks' }));
    expect(screen.getByText('Unknown startup power budget')).toBeInTheDocument();
    expect(screen.getByText(/AI ESTIMATE \/ NOT REVIEWED/)).toBeInTheDocument();
    expect(screen.getByText('PENDING REVIEW')).toBeInTheDocument();
  });
  it('requires an explicit local selection rationale and acknowledgment and persists the human decision', async () => {
    const b = backend();
    await open();
    const user = userEvent.setup();
    await user.click(screen.getByRole('tab', { name: 'Decision matrix' }));
    await user.click(screen.getByRole('button', { name: 'Select SYSARCH-001 manually' }));
    const d = screen.getByRole('dialog');
    await user.type(
      within(d).getByRole('textbox', { name: 'Selection rationale' }),
      'Accept uncertainty for the next engineering investigation',
    );
    const gap = within(d).getByRole('checkbox', { name: /missing mandatory capability/ });
    expect(gap).not.toBeChecked();
    await user.click(gap);
    await user.click(within(d).getByRole('button', { name: 'Confirm selection' }));
    await waitFor(() =>
      expect(
        within(d).getByText('Explicit acknowledgment is required for unknowns and open risks'),
      ).toBeInTheDocument(),
    );
    await user.click(
      within(d).getByRole('checkbox', { name: /explicitly acknowledge mandatory failures/ }),
    );
    await user.click(within(d).getByRole('button', { name: 'Confirm selection' }));
    await screen.findByText('LOCAL_ENGINEER · Unknown date · CMP-001 / EVAL-001');
    expect(screen.getAllByText('SELECTED BY ENGINEER').length).toBeGreaterThan(0);
    expect(b.data.workspace.selections).toHaveLength(1);
  });
  it('clears prior project candidates on switch and exposes network failures', async () => {
    const b = backend();
    await open();
    const user = userEvent.setup();
    await user.selectOptions(screen.getByRole('combobox', { name: 'PROJECT' }), 'b');
    expect(await screen.findByText('No system architecture candidates yet.')).toBeInTheDocument();
    expect(screen.queryByText('SYSARCH-001 · Architecture SYSARCH-001')).not.toBeInTheDocument();
    b.fail(true);
    await user.click(screen.getByRole('button', { name: 'Refresh comparison' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('could not be reached');
  });
});
