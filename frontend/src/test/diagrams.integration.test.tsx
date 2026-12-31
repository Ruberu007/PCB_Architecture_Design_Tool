// Disposable synthetic server only; never point this test at a user project.
import { transferableAbortController } from 'node:util';
import { render, screen, waitFor, configure } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi } from 'vitest';
import SystemDiagramWorkbench from '../components/diagrams/SystemDiagramWorkbench';
import { plain } from '../utils/format';
import { diagramTypes, type DiagramWorkspace } from '../types/diagrams';
vi.mock('../config', () => ({
  runtime: { demoMode: false, apiBaseUrl: process.env.PCB_DIAGRAM_TEST_API_BASE_URL || '' },
}));
const base = process.env.PCB_DIAGRAM_TEST_API_BASE_URL,
  project = process.env.PCB_DIAGRAM_TEST_PROJECT_ID;
const headers = { 'Content-Type': 'application/json', 'X-PCB-Client': 'desktop-v1' };
configure({ asyncUtilTimeout: 15000 });
async function workspace() {
  const r = await fetch(`${base}/api/projects/${project}/diagrams`, { headers });
  expect(r.ok).toBe(true);
  return (await r.json()) as DiagramWorkspace;
}
describe.skipIf(!base || !project)('Milestone 12 actual React/Rust workflow', () => {
  it('generates, reviews five views, freezes baseline, builds and inspects a package', async () => {
    vi.stubGlobal('AbortSignal', transferableAbortController().signal.constructor);
    vi.stubGlobal('AbortController', transferableAbortController().constructor);
    const before = await workspace();
    expect(before.prerequisite_met).toBe(true);
    expect(before.diagrams).toHaveLength(0);
    const view = (packageOnly = false) => (
      <MemoryRouter>
        <SystemDiagramWorkbench projectId={project!} packageOnly={packageOnly} />
      </MemoryRouter>
    );
    let rendered = render(view());
    const u = userEvent.setup();
    await u.type(
      await screen.findByLabelText(/Your name/),
      'Synthetic diagram integration engineer',
    );
    for (const type of diagramTypes) {
      await u.selectOptions(screen.getByLabelText('Diagram type'), type);
      await waitFor(() =>
        expect(screen.getByRole('button', { name: 'Generate Diagram' })).toBeEnabled(),
      );
      await u.click(screen.getByRole('button', { name: 'Generate Diagram' }));
      await screen.findByRole('heading', { name: `${plain(type)} · revision 1` });
      await u.click(screen.getByRole('button', { name: 'Validate Diagram' }));
      await waitFor(() =>
        expect(screen.getByRole('button', { name: 'Validate Diagram' })).toBeEnabled(),
      );
      await u.clear(screen.getByLabelText('Rationale'));
      await u.type(
        screen.getByLabelText('Rationale'),
        'Synthetic architecture accepted with explicit unverified findings',
      );
      const ack = screen.getByLabelText(/I acknowledge this approves architecture presentation/);
      if (!(ack as HTMLInputElement).checked) await u.click(ack);
      await u.click(screen.getByRole('button', { name: 'Record Presentation Review' }));
      await screen.findByText('Presentation review recorded.');
      await waitFor(() =>
        expect(screen.getByRole('button', { name: 'Approve Diagram Baseline' })).toBeEnabled(),
      );
      await u.click(screen.getByRole('button', { name: 'Approve Diagram Baseline' }));
      await screen.findByText('Diagram baseline approval recorded.');
    }
    rendered.unmount();
    rendered = render(view(true));
    // The engineer name is remembered. A reason and the acknowledgment are still required.
    expect(await screen.findByLabelText(/Your name/)).toHaveValue(
      'Synthetic diagram integration engineer',
    );
    const approve = screen.getByRole('button', { name: 'Approve final architecture' });
    expect(approve).toBeDisabled();
    expect(screen.getByRole('button', { name: 'Create package' })).toBeDisabled();
    await u.type(screen.getByLabelText(/Reason for your decision/), 'Synthetic final approval');
    await u.click(screen.getByLabelText(/does not mean the design is ready for manufacturing/));
    await u.click(approve);
    await screen.findByText('Final architecture approved.');
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Create package' })).toBeEnabled(),
    );
    await u.click(screen.getByRole('button', { name: 'Create package' }));
    await waitFor(async () =>
      expect((await workspace()).packages.at(-1)?.generation_status).toBe('COMPLETED'),
    );
    const after = await workspace();
    expect(after.diagrams).toHaveLength(5);
    expect(after.final_baselines.at(-1)?.approval_status).toBe('APPROVED_WITH_EXCEPTIONS');
    const id = after.packages.at(-1)!.id;
    for (const [format, prefix] of [
      ['pdf', '%PDF-'],
      ['zip', 'PK'],
      ['json', '{'],
    ]) {
      const r = await fetch(
        `${base}/api/projects/${project}/engineering-package/${id}/download?format=${format}`,
        { headers },
      );
      expect(r.ok).toBe(true);
      const data = new Uint8Array(await r.arrayBuffer());
      expect(String.fromCharCode(...data.slice(0, prefix.length))).toBe(prefix);
    }
    rendered.unmount();
    rendered = render(view(true));
    expect(await screen.findByText(/Approved with exceptions/)).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Download PDF' })).toBeEnabled();
    rendered.unmount();
  }, 120000);
});
