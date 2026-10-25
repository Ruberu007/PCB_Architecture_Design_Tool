// Opt-in disposable synthetic fixture; never use this test against a user database.
import { transferableAbortController } from 'node:util';
import { configure, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi } from 'vitest';
import { CompletenessWorkbench } from '../components/completeness/CompletenessWorkbench';
import type { CompletenessWorkspace } from '../types/completeness';
vi.mock('../config', () => ({
  runtime: { demoMode: false, apiBaseUrl: process.env.PCB_COMPLETENESS_TEST_API_BASE_URL || '' },
}));
configure({ asyncUtilTimeout: 15000 });
const base = process.env.PCB_COMPLETENESS_TEST_API_BASE_URL,
  project = process.env.PCB_COMPLETENESS_TEST_PROJECT_ID;
async function workspace() {
  const r = await fetch(`${base}/api/projects/${project}/completeness/workspace`, {
    headers: { 'X-PCB-Client': 'desktop-v1' },
  });
  expect(r.ok).toBe(true);
  return (await r.json()) as CompletenessWorkspace;
}
describe.skipIf(!base || !project)('Completeness UI against actual Rust API', () => {
  it('runs, reviews, plans, approves, reloads and invalidates a saved assessment', async () => {
    vi.stubGlobal('AbortSignal', transferableAbortController().signal.constructor);
    vi.stubGlobal('AbortController', transferableAbortController().constructor);
    const before = await workspace();
    expect(before.prerequisite_met).toBe(true);
    expect(before.runs).toHaveLength(0);
    expect(before.components.every((c) => c.manufacturer_part_number.startsWith('TEST-'))).toBe(
      true,
    );
    const view = () => (
      <MemoryRouter>
        <CompletenessWorkbench projectId={project!} />
      </MemoryRouter>
    );
    let rendered = render(view());
    const user = userEvent.setup();
    await user.type(
      await screen.findByLabelText('Engineer name'),
      'Synthetic API integration reviewer',
    );
    await user.click(screen.getByRole('button', { name: 'Run Analysis' }));
    await screen.findByText(/Selected Finding: GAP-/);
    let w = await workspace();
    expect(w.runs).toHaveLength(1);
    expect(w.metrics.confirmed_missing).toBe(0);
    expect(w.findings.some((f) => f.origin === 'VERIFICATION_DERIVED')).toBe(true);
    await user.type(
      screen.getByLabelText('Proposed action'),
      'Review integrated supply and manufacturer operating conditions',
    );
    await user.type(
      screen.getByLabelText('Required verification (one per line)'),
      'Supply compatibility and peak-current headroom',
    );
    await user.click(screen.getByRole('button', { name: 'Create Resolution Plan' }));
    await screen.findByText(/HPLAN-001/);
    for (const f of w.findings) {
      await user.click(screen.getByRole('button', { name: f.id }));
      await user.type(
        screen.getByLabelText('Review rationale'),
        'Reviewed synthetic investigation; unknown implementation remains unknown',
      );
      await user.clear(screen.getByLabelText('Known unresolved risk'));
      await user.type(
        screen.getByLabelText('Known unresolved risk'),
        'Manufacturer and physical verification evidence remains incomplete',
      );
      await user.clear(screen.getByLabelText('Corrective action'));
      await user.type(
        screen.getByLabelText('Corrective action'),
        'Complete exact-part and hardware verification before product use',
      );
      await user.click(screen.getByRole('button', { name: 'Accept Unresolved Risk' }));
      await waitFor(() =>
        expect(screen.getByRole('button', { name: 'Accept Unresolved Risk' })).toBeEnabled(),
      );
    }
    w = await workspace();
    expect(w.findings.every((f) => f.resolution_status === 'ACCEPTED_RISK')).toBe(true);
    expect(w.metrics.resolved).toBe(0);
    await user.click(screen.getByRole('button', { name: 'Approval' }));
    await user.clear(screen.getByLabelText('Approval rationale'));
    await user.type(
      screen.getByLabelText('Approval rationale'),
      'Reviewed synthetic completeness report with explicit retained exceptions',
    );
    await user.click(screen.getByRole('checkbox'));
    await user.click(screen.getByRole('button', { name: 'Approve Completeness Assessment' }));
    await screen.findByText(/HCBASE-001@1/);
    rendered.unmount();
    rendered = render(view());
    await screen.findByLabelText('Engineer name');
    await user.click(screen.getByRole('button', { name: 'History' }));
    expect(await screen.findByText(/HCBASE-001@1/)).toBeInTheDocument();
    w = await workspace();
    expect(w.baselines[0].approval_status).toBe('APPROVED_WITH_EXCEPTIONS');
    const vr = await fetch(`${base}/api/projects/${project}/verification/workspace`, {
      headers: { 'X-PCB-Client': 'desktop-v1' },
    });
    const v = await vr.json();
    const changed = await fetch(`${base}/api/projects/${project}/verification/assumptions`, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json', 'X-PCB-Client': 'desktop-v1' },
      body: JSON.stringify({
        expected_fingerprint: v.fingerprint,
        expected_revision: null,
        actor: 'Synthetic integration reviewer',
        input: {
          requirement_ids: ['REQ-001'],
          description: 'Synthetic change invalidates completeness assessment',
          source: 'Software fixture',
          impact: 'Current evidence requires new analysis',
          accepted: false,
        },
      }),
    });
    expect(changed.ok).toBe(true);
    await user.click(screen.getByRole('button', { name: 'Refresh' }));
    await waitFor(async () => expect((await workspace()).metrics.status).toBe('STALE'));
    w = await workspace();
    expect(w.baselines[0].approval_status).toBe('STALE');
    expect(
      w.baselines[0].run.analysis.findings.every((f) => f.determination === 'NOT_VERIFIED'),
    ).toBe(true);
    rendered.unmount();
  }, 60000);
});
