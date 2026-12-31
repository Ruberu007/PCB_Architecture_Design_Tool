// Opt-in only: disposable database created by serve_verification_fixture.
import { transferableAbortController } from 'node:util';
import { configure, render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi } from 'vitest';
import { VerificationWorkbench } from '../components/verification/VerificationWorkbench';
import type { VerificationWorkspace } from '../types/verification';
vi.mock('../config', () => ({
  runtime: { demoMode: false, apiBaseUrl: process.env.PCB_VERIFICATION_TEST_API_BASE_URL || '' },
}));
configure({ asyncUtilTimeout: 15000 });
const base = process.env.PCB_VERIFICATION_TEST_API_BASE_URL;
const project = process.env.PCB_VERIFICATION_TEST_PROJECT_ID;
async function workspace() {
  const response = await fetch(`${base}/api/projects/${project}/verification/workspace`, {
    headers: { 'X-PCB-Client': 'desktop-v1' },
  });
  expect(response.ok).toBe(true);
  return (await response.json()) as VerificationWorkspace;
}
describe.skipIf(!base || !project)('Verification UI against actual Rust API', () => {
  it('generates plans, runs, records retained exceptions, approves, reloads and invalidates inputs', async () => {
    vi.stubGlobal('AbortSignal', transferableAbortController().signal.constructor);
    vi.stubGlobal('AbortController', transferableAbortController().constructor);
    const before = await workspace();
    expect(before.prerequisite_met).toBe(true);
    expect(before.components.every((c) => c.manufacturer_part_number.startsWith('TEST-'))).toBe(
      true,
    );
    expect(before.runs).toHaveLength(0);
    const view = () => (
      <MemoryRouter>
        <VerificationWorkbench projectId={project!} />
      </MemoryRouter>
    );
    let rendered = render(view());
    const user = userEvent.setup();
    await user.type(
      await screen.findByLabelText('Engineer name'),
      'Synthetic integration reviewer',
    );
    await user.click(screen.getByRole('button', { name: 'Generate plans' }));
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Review verification plan' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Review verification plan' }));
    let dialog = screen.getByRole('dialog');
    await user.selectOptions(within(dialog).getByLabelText('Plan status'), 'REVIEWED');
    await user.click(within(dialog).getByRole('button', { name: 'Save plan' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Run verification' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Run verification' }));
    await waitFor(
      () => expect(screen.getByRole('button', { name: 'Review result' })).toBeEnabled(),
      { timeout: 15000 },
    );
    let current = await workspace();
    expect(current.results[0].outcome).toBe('NOT_VERIFIED');
    expect(current.coverage.evaluated).toBe(1);
    await user.click(screen.getByRole('button', { name: 'Review result' }));
    dialog = screen.getByRole('dialog');
    await user.selectOptions(within(dialog).getByLabelText('Review action'), 'EXCEPTION');
    await user.type(
      within(dialog).getByLabelText('Review rationale'),
      'Synthetic end-to-end report with explicit unresolved capability',
    );
    await user.type(
      within(dialog).getByLabelText('Known risk'),
      'GNSS capability and physical integration evidence incomplete',
    );
    await user.type(
      within(dialog).getByLabelText('Corrective action'),
      'Retrieve exact manufacturer data and conduct appropriate real tests',
    );
    await user.click(within(dialog).getByRole('button', { name: 'Record review' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Approve verification report' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Approve verification report' }));
    dialog = screen.getByRole('dialog');
    await user.type(
      within(dialog).getByLabelText('Approval rationale'),
      'Approve synthetic report with unresolved exception, no product verification claim',
    );
    await user.click(within(dialog).getByRole('checkbox'));
    await user.click(within(dialog).getByRole('button', { name: 'Approve verification report' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    current = await workspace();
    expect(current.baselines[0].approval_status).toBe('APPROVED_WITH_EXCEPTIONS');
    expect(current.baselines[0].run.results[0].outcome).toBe('NOT_VERIFIED');
    rendered.unmount();
    rendered = render(view());
    await screen.findByText(/VBASE.*Approved with exceptions/);
    await user.type(screen.getByLabelText('Engineer name'), 'Synthetic integration reviewer');
    await user.click(screen.getByRole('button', { name: 'Add assumption' }));
    dialog = screen.getByRole('dialog');
    await user.type(
      within(dialog).getByLabelText('description'),
      'Synthetic changed operating assumption',
    );
    await user.type(within(dialog).getByLabelText('source'), 'Software-only fixture declaration');
    await user.type(
      within(dialog).getByLabelText('impact'),
      'Reverification required, no manufacturer evidence',
    );
    await user.click(within(dialog).getByRole('button', { name: 'Save assumption' }));
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    current = await workspace();
    expect(current.results[0].execution_state).toBe('STALE');
    expect(current.coverage.evaluated).toBe(0);
    expect(current.baselines[0].approval_status).toBe('STALE');
    expect(current.baselines[0].run.results[0].outcome).toBe('NOT_VERIFIED');
    rendered.unmount();
  }, 45000);
});
