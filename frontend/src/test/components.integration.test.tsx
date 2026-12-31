// Opt in only against milestone7_smoke after the real-document retrieval check.
import { transferableAbortController } from 'node:util';
import { render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi, beforeAll } from 'vitest';
import { ComponentWorkbench } from '../components/components/ComponentWorkbench';
vi.mock('../config', () => ({
  runtime: { demoMode: false, apiBaseUrl: process.env.PCB_COMPONENT_TEST_API_BASE_URL || '' },
}));
const base = process.env.PCB_COMPONENT_TEST_API_BASE_URL;
describe.skipIf(!base)('Component UI against disposable real Rust API', () => {
  let projects: { id: string; name: string }[];
  beforeAll(async () => {
    vi.stubGlobal('AbortSignal', transferableAbortController().signal.constructor);
    vi.stubGlobal('AbortController', transferableAbortController().constructor);
    projects = await fetch(`${base}/api/projects`, {
      headers: { 'X-PCB-Client': 'desktop-v1' },
    }).then((r) => r.json());
    expect(projects.every((p) => p.name.includes('SYNTHETIC SOFTWARE TEST'))).toBe(true);
  });
  for (const [projectName, block, mpn] of [
    ['Wearable', 'BLOCK-003', 'MAX-M10S-00B'],
    ['High-Speed DAQ', 'BLOCK-004', 'ADS127L11IPWR'],
  ]) {
    it(`reviews and reloads the ${projectName} candidate without selecting it`, async () => {
      const p = projects.find((p) => p.name.includes(projectName))!;
      const view = () => (
        <MemoryRouter>
          <ComponentWorkbench projectId={p.id} />
        </MemoryRouter>
      );
      let rendered = render(view());
      const user = userEvent.setup();
      await user.click(await screen.findByRole('button', { name: new RegExp(`${block} ·`) }));
      expect((await screen.findAllByText(new RegExp(mpn))).length).toBeGreaterThan(0);
      expect(screen.getAllByText(/Insufficient evidence/).length).toBeGreaterThan(0);
      await user.click(screen.getByRole('button', { name: 'Datasheet / Evidence / Review' }));
      const dialog = screen.getByRole('dialog');
      await user.selectOptions(within(dialog).getByLabelText('Decision'), 'NEEDS_INVESTIGATION');
      await user.type(
        within(dialog).getByLabelText('Review rationale'),
        'Real identity retrieved; operating limits require further evidence',
      );
      await user.click(within(dialog).getByRole('button', { name: 'Save candidate review' }));
      await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
      await waitFor(() =>
        expect(
          screen.getByRole('button', { name: 'Record reviewed candidate list' }),
        ).toBeEnabled(),
      );
      await user.click(screen.getByRole('button', { name: 'Record reviewed candidate list' }));
      const baseline = screen.getByRole('dialog');
      await user.type(
        within(baseline).getByLabelText('Candidate baseline rationale'),
        'Retain unresolved alternative for further engineering investigation',
      );
      await user.click(
        within(baseline).getByRole('button', { name: 'Confirm candidate baseline' }),
      );
      await screen.findByText(/CBASE-001/);
      rendered.unmount();
      rendered = render(view());
      await screen.findByText(/CBASE-001/);
      expect(screen.queryByRole('button', { name: /final selection/i })).not.toBeInTheDocument();
      rendered.unmount();
    }, 30000);
  }
});
