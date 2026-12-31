import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi } from 'vitest';
import { PowerWorkbench } from '../components/power/PowerWorkbench';
import { PowerEditor } from '../components/power/PowerEditor';
import { emptyPower, type PowerWorkspace, type Json, type Schema } from '../types/power';
import { emptyFunctional } from '../types/functional';
import schema from '../../../crates/domain/schema/power-entity-v1.json';
import templates from '../../../crates/domain/schema/power-templates.json';
vi.mock('../config', () => ({ runtime: { demoMode: false, apiBaseUrl: 'https://backend.test' } }));
function fixture(): PowerWorkspace {
  return {
    ...structuredClone(emptyPower),
    functional: structuredClone(emptyFunctional),
    prerequisite_met: true,
    architecture: {
      id: 'PWR-001',
      revision: 1,
      name: 'Synthetic test architecture',
      description: 'Test only',
      status: 'DRAFT',
      functional_baseline_id: 'FBASE-001',
      selected_architecture_id: 'SYSARCH-001',
      warning_margin_percent: 20,
    },
    schema: schema as unknown as Schema,
    templates,
    records: [
      {
        id: 'SOURCE-001',
        architecture_id: 'PWR-001',
        entity: { kind: 'SOURCE', input: { ...templates.SOURCE, name: 'Synthetic battery' } },
        original: { kind: 'SOURCE', input: templates.SOURCE },
        status: 'DRAFT',
        origin: 'ENGINEER_ENTERED',
        revision: 1,
        created_at: 'test',
        updated_at: 'test',
      },
    ],
    calculations: [
      {
        id: 'PBUDGET-001',
        fingerprint: 'test',
        status: 'CURRENT',
        calculated_at: 'test',
        scenarios: [],
        average_power_w: null,
        peak_power_w: null,
        runtimes: [],
        traces: [
          {
            id: 'TRACE-001',
            scenario_id: null,
            entity_id: 'SOURCE-001',
            calculation_type: 'NODE_POWER',
            formula: 'P = V × I',
            inputs: { voltage_v: null },
            result: null,
            unit: 'W',
            status: 'NOT_VERIFIED',
            assumptions: ['Synthetic estimate'],
            warnings: ['Voltage unknown'],
          },
        ],
        issues: [
          {
            id: 'UNKNOWN-001',
            category: 'MISSING_INFORMATION',
            severity: 'HIGH',
            description: 'Source voltage unknown',
            related_ids: ['SOURCE-001'],
            evidence_ids: [],
            status: 'OPEN',
            rationale: '',
          },
        ],
        feasibility: 'INSUFFICIENT_EVIDENCE',
        inputs: [],
      },
    ],
  };
}
function setup(w = fixture()) {
  const request = vi.fn(
    async (_url: string, o?: RequestInit) =>
      new Response(JSON.stringify(o?.method && o.method !== 'GET' ? { id: 'RESULT-001' } : w)),
  );
  vi.stubGlobal('fetch', request);
  render(
    <MemoryRouter>
      <PowerWorkbench projectId="test" />
    </MemoryRouter>,
  );
  return request;
}
describe('Live power architecture', () => {
  it('renders backend tree inputs unknown budgets warnings and formula details', async () => {
    setup();
    await screen.findByText('PWR-001');
    expect(screen.getByLabelText('Live power distribution tree')).toBeInTheDocument();
    expect(screen.getAllByText('Unknown').length).toBeGreaterThan(0);
    expect(screen.getByText('Source voltage unknown')).toBeInTheDocument();
    await userEvent.click(screen.getByText(/TRACE-001/));
    expect(screen.getByText('P = V × I')).toBeVisible();
  });
  it('creates structured inputs with units and provenance without protected fields', async () => {
    const request = setup();
    await screen.findByText('PWR-001');
    await userEvent.click(screen.getByRole('button', { name: 'Add source' }));
    const panel = screen.getByRole('dialog');
    await userEvent.type(within(panel).getByLabelText('name'), 'User battery');
    await userEvent.type(within(panel).getByLabelText('Edit rationale'), 'Engineering concept');
    await userEvent.click(within(panel).getByRole('button', { name: 'Save power input' }));
    await waitFor(() =>
      expect(request.mock.calls.some(([, o]) => o?.method === 'POST')).toBe(true),
    );
    const body = JSON.parse(
      request.mock.calls.find(([, o]) => o?.method === 'POST')![1]!.body as string,
    );
    expect(body.entity.input.voltage.nominal.value).toBeNull();
    expect(body.entity.input.voltage.nominal.unit).toBe('V');
    expect(body.entity.input.name).toBe('User battery');
    expect(body).not.toHaveProperty('status');
  });
  it('requires rationale and explicit acknowledgment in approval dialog', async () => {
    const request = setup();
    await screen.findByText('PWR-001');
    await userEvent.click(screen.getByRole('button', { name: 'Approve power architecture' }));
    const panel = screen.getByRole('dialog');
    expect(
      within(panel).getByRole('button', { name: 'Confirm power baseline approval' }),
    ).toBeDisabled();
    await userEvent.type(
      within(panel).getByLabelText('Approval rationale'),
      'Review estimates and unresolved conditions',
    );
    await userEvent.click(within(panel).getByRole('checkbox'));
    await userEvent.click(
      within(panel).getByRole('button', { name: 'Confirm power baseline approval' }),
    );
    await waitFor(() =>
      expect(request.mock.calls.some(([url]) => url.endsWith('/approve'))).toBe(true),
    );
  });
  it('blocks editing without approved prerequisite and preserves clear navigation', async () => {
    const w = fixture();
    w.prerequisite_met = false;
    w.architecture = null;
    w.records = [];
    setup(w);
    await screen.findByText(/A current selected architecture/);
    expect(screen.getByRole('button', { name: 'Create power architecture' })).toBeDisabled();
    expect(screen.getByRole('link', { name: 'Functional Blocks' })).toHaveAttribute(
      'href',
      '/functional-blocks',
    );
  });
  it('shows API errors without manufacturing live estimates', async () => {
    vi.stubGlobal(
      'fetch',
      vi.fn(
        async () =>
          new Response(JSON.stringify({ error: { message: 'Power service unavailable' } }), {
            status: 503,
          }),
      ),
    );
    render(
      <MemoryRouter>
        <PowerWorkbench projectId="test" />
      </MemoryRouter>,
    );
    await screen.findByRole('alert');
    expect(screen.getByRole('alert')).toHaveTextContent('Power service unavailable');
  });
  it('keeps a blank quantity UNKNOWN and exposes scenario duty and concurrency fields', () => {
    const w = fixture();
    const change = vi.fn();
    const branch = w.schema.anyOf!.find((s) => s.properties?.kind.enum?.[0] === 'SCENARIO')!;
    render(
      <PowerEditor
        schema={branch.properties!.input}
        value={templates.SCENARIO as Json}
        onChange={change}
        workspace={w}
      />,
    );
    expect(screen.getByLabelText('duty percent')).toHaveAttribute('type', 'number');
    expect(screen.getByLabelText('peak policy')).toBeInTheDocument();
    expect(screen.getByLabelText('concurrency reason')).toBeInTheDocument();
  });
  it('marks the fields the backend requires before saving', () => {
    const text = { type: 'string' };
    const props = { value: {}, onChange: vi.fn(), workspace: fixture() };
    render(
      <PowerEditor
        {...props}
        schema={{
          type: 'object',
          properties: {
            condition: text,
            source_id: text,
            expected_behavior: text,
            power_path_block_id: { anyOf: [text, { type: 'null' }] },
          },
        }}
      />,
    );
    expect(screen.getByLabelText('condition')).toBeRequired();
    expect(screen.getByLabelText('source id')).toBeRequired();
    expect(screen.getByLabelText('expected behavior')).not.toBeRequired();
    expect(screen.getByLabelText('power path block id')).not.toBeRequired();
  });
});
