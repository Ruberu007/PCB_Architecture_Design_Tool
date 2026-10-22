// Explicit opt-in: edits only the labelled milestone8_smoke fixture.
import { transferableAbortController } from 'node:util';
import { render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { beforeAll, describe, it, expect, vi } from 'vitest';
import { SelectionWorkbench } from '../components/selection/SelectionWorkbench';
import type { SelectionWorkspace } from '../types/selection';
vi.mock('../config', () => ({
  runtime: { demoMode: false, apiBaseUrl: process.env.PCB_SELECTION_TEST_API_BASE_URL || '' },
}));
const base = process.env.PCB_SELECTION_TEST_API_BASE_URL;
async function api<T>(p: string, path: string, body?: unknown): Promise<T> {
  const response = await fetch(`${base}/api/projects/${p}/${path}`, {
    method: body === undefined ? 'GET' : 'POST',
    headers: { 'X-PCB-Client': 'desktop-v1', 'Content-Type': 'application/json' },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const value = await response.json();
  expect(response.ok, JSON.stringify(value)).toBe(true);
  return value;
}
describe.skipIf(!base)(
  'Human selection UI against actual Rust API and retrieved candidates',
  () => {
    let projects: { id: string; name: string }[];
    beforeAll(async () => {
      vi.stubGlobal('AbortSignal', transferableAbortController().signal.constructor);
      vi.stubGlobal('AbortController', transferableAbortController().constructor);
      projects = await fetch(`${base}/api/projects`, {
        headers: { 'X-PCB-Client': 'desktop-v1' },
      }).then((r) => r.json());
      expect(projects.length).toBeGreaterThan(0);
      expect(projects.every((p) => p.name.includes('SYNTHETIC SOFTWARE TEST'))).toBe(true);
    });
    for (const [name, block, quantity] of [
      ['Wearable', 'BLOCK-003', 1],
      ['High-Speed DAQ', 'BLOCK-004', 2],
    ] as const) {
      it(`${name}: selects, allocates, approves with explicit exceptions, reloads and invalidates a revision`, async () => {
        const p = projects.find((p) => p.name.includes(name))!;
        const path = 'component-selection/workspace';
        const before = await api<SelectionWorkspace>(p.id, path);
        expect(before.prerequisite_met).toBe(true);
        const powerBefore = await api<{ fingerprint: string }>(p.id, 'power-workspace');
        const candidate = before.candidates.components.find(
          (c) => c.identity_status === 'IDENTITY_CONFIRMED',
        )!;
        expect(candidate).toBeTruthy();
        const view = () => (
          <MemoryRouter>
            <SelectionWorkbench projectId={p.id} />
          </MemoryRouter>
        );
        let rendered = render(view());
        const user = userEvent.setup();
        const existing = before.selections.find(
          (s) =>
            s.input.component_id === candidate.id && s.input.status === 'SELECTED' && !s.deleted,
        );
        await user.click(
          await screen.findByRole('button', {
            name: existing ? `Review ${existing.id}` : 'Select reviewed candidate',
          }),
        );
        let dialog = screen.getByRole('dialog');
        await user.selectOptions(within(dialog).getByLabelText('Reviewed candidate'), candidate.id);
        await user.selectOptions(within(dialog).getByLabelText('Selection status'), 'SELECTED');
        await user.clear(within(dialog).getByLabelText('Quantity'));
        await user.type(within(dialog).getByLabelText('Quantity'), String(quantity));
        const ack = within(dialog).getByLabelText(/I acknowledge unresolved compatibility/);
        if (!(ack as HTMLInputElement).checked) await user.click(ack);
        await user.clear(within(dialog).getByLabelText('Engineering rationale'));
        await user.type(
          within(dialog).getByLabelText('Engineering rationale'),
          'Synthetic workflow choice from an actual retrieved identity; electrical suitability remains unknown',
        );
        await user.type(
          within(dialog).getByLabelText('Local engineer label'),
          'SYNTHETIC SOFTWARE TEST',
        );
        await user.click(within(dialog).getByRole('button', { name: 'Confirm engineer action' }));
        await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
        let w = await api<SelectionWorkspace>(p.id, path);
        const chosen = w.selections.find(
          (s) =>
            s.input.component_id === candidate.id && s.input.status === 'SELECTED' && !s.deleted,
        )!;
        expect(chosen.input.quantity).toBe(quantity);
        expect(w.validation.summary.physical_components).toBe(quantity);
        expect(w.instances?.length).toBe(quantity);
        await waitFor(() =>
          expect(screen.getByRole('button', { name: 'Allocate component' })).toBeEnabled(),
        );
        const existingAllocation = w.allocations.find(
          (a) => !a.deleted && a.input.selection_id === chosen.id && a.input.block_id === block,
        );
        await user.click(
          screen.getByRole('button', {
            name: existingAllocation
              ? `Review / edit ${existingAllocation.id}`
              : 'Allocate component',
          }),
        );
        dialog = screen.getByRole('dialog');
        await user.selectOptions(within(dialog).getByLabelText('Selected component'), chosen.id);
        await user.selectOptions(within(dialog).getByLabelText('Functional block'), block);
        await user.selectOptions(
          within(dialog).getByLabelText('Implementation status'),
          'PARTIALLY_IMPLEMENTED',
        );
        await user.clear(
          within(dialog).getByLabelText('Capability and quantity/channel coverage rationale'),
        );
        await user.type(
          within(dialog).getByLabelText('Capability and quantity/channel coverage rationale'),
          'Partial functional intent; no unsupported channel or electrical claim',
        );
        await user.clear(within(dialog).getByLabelText('Engineering rationale'));
        await user.type(
          within(dialog).getByLabelText('Engineering rationale'),
          'Synthetic allocation for software validation with unresolved evidence',
        );
        await user.type(
          within(dialog).getByLabelText('Local engineer label'),
          'SYNTHETIC SOFTWARE TEST',
        );
        await user.click(within(dialog).getByRole('button', { name: 'Confirm engineer action' }));
        await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
        w = await api<SelectionWorkspace>(p.id, path);
        expect(w.validation.can_approve).toBe(false);
        for (const issue of w.validation.issues.filter((i) => i.blocking && !i.exception_id)) {
          expect(issue.waivable, issue.description).toBe(true);
          const current = await api<SelectionWorkspace>(p.id, path);
          await api(p.id, 'component-selection/records/exceptions', {
            expected_fingerprint: current.fingerprint,
            expected_revision: null,
            actor: 'SYNTHETIC SOFTWARE TEST',
            input: {
              issue_key: issue.key,
              exception_type: 'SYNTHETIC_WORKFLOW_ONLY',
              requirement_ids: issue.requirement_ids,
              selection_id: issue.selection_id,
              technical_justification:
                'Exercise approval of an explicitly incomplete synthetic architecture; no hardware suitability claim',
              known_risk: issue.description,
              corrective_action:
                'Complete manufacturer evidence, allocations, interfaces and power review before real implementation',
            },
          });
        }
        // Reload so the UI sees the explicitly recorded exceptions.
        rendered.unmount();
        rendered = render(view());
        await user.click(
          await screen.findByRole('button', { name: 'Validate Component Architecture' }),
        );
        await waitFor(() =>
          expect(
            screen.getByRole('button', { name: 'Approve Component Architecture' }),
          ).toBeEnabled(),
        );
        await user.click(screen.getByRole('button', { name: 'Approve Component Architecture' }));
        dialog = screen.getByRole('dialog');
        await user.type(
          within(dialog).getByLabelText('Approval rationale'),
          'Synthetic baseline approval with explicit retained exceptions; not a production BOM',
        );
        await user.type(
          within(dialog).getByLabelText('Approving local engineer'),
          'SYNTHETIC SOFTWARE TEST',
        );
        await user.click(within(dialog).getByRole('checkbox'));
        await user.click(
          within(dialog).getByRole('button', { name: 'Confirm component architecture approval' }),
        );
        await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
        w = await api<SelectionWorkspace>(p.id, path);
        const baseline = w.baselines.at(-1)!;
        expect(baseline.approval_status).toBe('APPROVED_WITH_EXCEPTIONS');
        expect(baseline.selections.find((s) => s.id === chosen.id)?.input.quantity).toBe(quantity);
        expect(baseline.exceptions.length).toBeGreaterThan(0);
        rendered.unmount();
        rendered = render(view());
        await screen.findByText(new RegExp(`${baseline.id} · Revision ${baseline.version}`));
        await user.click(screen.getByRole('button', { name: `Review ${chosen.id}` }));
        dialog = screen.getByRole('dialog');
        await user.clear(within(dialog).getByLabelText('Quantity'));
        await user.type(within(dialog).getByLabelText('Quantity'), String(quantity + 1));
        await user.type(
          within(dialog).getByLabelText('Local engineer label'),
          'SYNTHETIC SOFTWARE TEST',
        );
        await user.click(within(dialog).getByRole('button', { name: 'Confirm engineer action' }));
        await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
        w = await api<SelectionWorkspace>(p.id, path);
        expect(w.baselines.at(-1)?.approval_status).toBe('STALE');
        expect(w.baselines.at(-1)?.selections.find((s) => s.id === chosen.id)?.input.quantity).toBe(
          quantity,
        );
        expect(w.validation.can_approve).toBe(false);
        expect((await api<{ fingerprint: string }>(p.id, 'power-workspace')).fingerprint).toBe(
          powerBefore.fingerprint,
        );
        rendered.unmount();
      }, 60000);
    }
  },
);
