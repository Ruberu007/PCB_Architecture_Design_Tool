// Explicit opt-in against milestone6_smoke only: edits disposable synthetic projects.
import { transferableAbortController } from 'node:util';
import { render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi, beforeAll } from 'vitest';
import { PowerWorkbench } from '../components/power/PowerWorkbench';
import { display } from '../types/power';
vi.mock('../config', () => ({
  runtime: { demoMode: false, apiBaseUrl: process.env.PCB_POWER_TEST_API_BASE_URL || '' },
}));
const base = process.env.PCB_POWER_TEST_API_BASE_URL;
describe.skipIf(!base)('Power UI against disposable real Rust API', () => {
  let projects: { id: string; name: string }[];
  beforeAll(async () => {
    vi.stubGlobal('AbortSignal', transferableAbortController().signal.constructor);
    vi.stubGlobal('AbortController', transferableAbortController().constructor);
    projects = await fetch(`${base}/api/projects`, {
      headers: { 'X-PCB-Client': 'desktop-v1' },
    }).then((r) => r.json());
    expect(projects.every((p) => p.name.includes('SYNTHETIC SOFTWARE TEST'))).toBe(true);
  });
  it('calculates, validates, approves, reloads and invalidates wearable inputs through the UI', async () => {
    const p = projects.find((p) => p.name.includes('Wearable'))!;
    const view = () => (
      <MemoryRouter>
        <PowerWorkbench projectId={p.id} />
      </MemoryRouter>
    );
    let rendered = render(view());
    await screen.findByText('PWR-001');
    expect(screen.getByText(/Selected SYSARCH-001/)).toHaveTextContent('FBASE-001');
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Suggest power architecture' }));
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Validate power architecture' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Validate power architecture' }));
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Approve power architecture' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Approve power architecture' }));
    let dialog = screen.getByRole('dialog');
    await user.type(
      within(dialog).getByLabelText('Approval rationale'),
      'Synthetic UI review with unresolved issues',
    );
    await user.click(within(dialog).getByRole('checkbox'));
    await user.click(
      within(dialog).getByRole('button', { name: 'Confirm power baseline approval' }),
    );
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    const baseline = await fetch(`${base}/api/projects/${p.id}/power-architecture/baseline`, {
      headers: { 'X-PCB-Client': 'desktop-v1' },
    }).then((r) => r.json());
    await screen.findByText(new RegExp(baseline.id));
    rendered.unmount();
    rendered = render(view());
    await screen.findByText(new RegExp(baseline.id));
    expect(screen.getByText(new RegExp(baseline.id))).toHaveTextContent('CURRENT');
    await user.click(screen.getByRole('button', { name: 'Load current profiles' }));
    const row = screen.getByRole('button', { name: /PROFILE-001 ·/ }).closest('tr')!;
    await user.click(within(row).getByRole('button', { name: 'Edit' }));
    dialog = screen.getByRole('dialog');
    const input = within(dialog).getByLabelText('typical.value');
    await user.clear(input);
    await user.type(input, '101');
    await user.type(within(dialog).getByLabelText('Edit rationale'), 'Synthetic input edit');
    await user.click(within(dialog).getByRole('button', { name: 'Save power input' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    await waitFor(() =>
      expect(screen.getByText(new RegExp(baseline.id))).toHaveTextContent('STALE'),
    );
    rendered.unmount();
  }, 30000);
  it('renders the DAQ graph and seven-rail conversion budget from the real backend', async () => {
    const p = projects.find((p) => p.name.includes('High-Speed DAQ'))!;
    render(
      <MemoryRouter>
        <PowerWorkbench projectId={p.id} />
      </MemoryRouter>,
    );
    await screen.findByText('PWR-001');
    await userEvent.click(screen.getByRole('button', { name: 'Calculate power budget' }));
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Calculate power budget' })).toBeEnabled(),
    );
    const c = await fetch(`${base}/api/projects/${p.id}/power-architecture/budget`, {
      headers: { 'X-PCB-Client': 'desktop-v1' },
    }).then((r) => r.json());
    expect(c.scenarios[0].rails).toHaveLength(7);
    expect(c.average_power_w).toBeGreaterThan(0);
    expect(screen.getAllByText(display(c.average_power_w, 'W')).length).toBeGreaterThan(0);
    expect(
      screen.getByRole('table', { name: 'Scenario budget · declared inputs, SI units' }),
    ).toBeInTheDocument();
    expect(screen.getByLabelText('Live power distribution tree')).toBeInTheDocument();
  });
});
