// Opt-in disposable fixture only. Never run against a user project/database.
import { transferableAbortController } from 'node:util';
import { configure, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { describe, it, expect, vi } from 'vitest';
import { TraceabilityWorkbench } from '../components/traceability/TraceabilityWorkbench';
import type { TraceWorkspace } from '../types/traceability';
vi.mock('../config', () => ({
  runtime: { demoMode: false, apiBaseUrl: process.env.PCB_TRACEABILITY_TEST_API_BASE_URL || '' },
}));
configure({ asyncUtilTimeout: 15000 });
const base = process.env.PCB_TRACEABILITY_TEST_API_BASE_URL,
  project = process.env.PCB_TRACEABILITY_TEST_PROJECT_ID;
const headers = { 'Content-Type': 'application/json', 'X-PCB-Client': 'desktop-v1' };
async function workspace() {
  const r = await fetch(`${base}/api/projects/${project}/traceability/workspace`, { headers });
  expect(r.ok).toBe(true);
  return (await r.json()) as TraceWorkspace;
}
describe.skipIf(!base || !project)('Traceability React workspace against actual Rust API', () => {
  it('traces, reviews links, previews impact, approves, exports, reloads and detects component changes', async () => {
    vi.stubGlobal('AbortSignal', transferableAbortController().signal.constructor);
    vi.stubGlobal('AbortController', transferableAbortController().constructor);
    const before = await workspace();
    expect(before.prerequisite_met).toBe(true);
    expect(before.relationships).toHaveLength(0);
    expect(before.baselines).toHaveLength(0);
    const selection = before.assessment.graph.nodes.find(
      (n) => n.artifact_type === 'COMPONENT_SELECTION' && n.lifecycle_status === 'CURRENT',
    )!;
    const block = before.assessment.graph.nodes.find(
      (n) => n.artifact_type === 'FUNCTIONAL_BLOCK' && n.lifecycle_status === 'CURRENT',
    )!;
    const view = () => (
      <MemoryRouter>
        <TraceabilityWorkbench projectId={project!} />
      </MemoryRouter>
    );
    let rendered = render(view());
    const user = userEvent.setup();
    await user.type(
      await screen.findByLabelText('Engineer name'),
      'Synthetic traceability integration reviewer',
    );
    await user.click(screen.getByRole('button', { name: 'Matrix' }));
    await user.click(screen.getByRole('button', { name: /^REQ-001 ·/ }));
    expect(screen.getByText('Selected Requirement: REQ-001')).toBeInTheDocument();
    await user.click(screen.getByRole('button', { name: 'View Forward Traceability' }));
    await screen.findByText('FORWARD Traceability Paths');
    expect(screen.getAllByText(/REQ-001 →/).length).toBeGreaterThan(0);
    await user.click(screen.getByRole('button', { name: 'Graph' }));
    await user.click(screen.getByText('Accessible graph artifact and relationship list'));
    expect(
      screen.getAllByRole('button', { name: new RegExp(selection.artifact_id) }).length,
    ).toBeGreaterThan(0);
    await user.click(screen.getByRole('button', { name: 'Review' }));
    await user.type(
      screen.getByLabelText('Review rationale'),
      'Review synthetic association only; no verification outcome changes',
    );
    await user.click(screen.getByRole('button', { name: 'Create Manual Relationship' }));
    await user.selectOptions(screen.getByLabelText('Target artifact'), selection.id);
    await user.type(
      screen.getByLabelText('Relationship rationale'),
      'Requirement and synthetic selected implementation are related for investigation',
    );
    await user.click(screen.getByRole('button', { name: 'Create Relationship' }));
    await screen.findByText(/TRACE-001 · Revision 1/);
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Approve Link TRACE-001' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Approve Link TRACE-001' }));
    await waitFor(async () =>
      expect(
        (await workspace()).assessment.graph.edges.find((e) => e.id === 'TRACE-001')?.review_status,
      ).toBe('APPROVED'),
    );
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Approve Link TRACE-001' })).toBeEnabled(),
    );
    await user.selectOptions(screen.getByLabelText('Source artifact'), selection.id);
    await user.selectOptions(screen.getByLabelText('Target artifact'), block.id);
    await user.type(
      screen.getByLabelText('Relationship rationale'),
      'Synthetic redundant reciprocal association to reject after review',
    );
    await user.click(screen.getByRole('button', { name: 'Create Relationship' }));
    await screen.findByText(/TRACE-002 · Revision 1/);
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Reject Link TRACE-002' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Reject Link TRACE-002' }));
    await waitFor(async () =>
      expect(
        (await workspace()).assessment.graph.edges.find((e) => e.id === 'TRACE-002')?.review_status,
      ).toBe('REJECTED'),
    );
    await user.click(screen.getByRole('button', { name: 'Change Impact' }));
    await user.selectOptions(screen.getByLabelText('Select artifact'), selection.id);
    await user.type(
      screen.getByLabelText('Proposed change description'),
      'Replace the selected synthetic device; dry-run only',
    );
    await user.click(screen.getByRole('button', { name: 'Run Change Impact Analysis' }));
    await screen.findByText(/IMPACT-001 · DRY_RUN_REVIEW_REQUIRED/);
    let w = await workspace();
    expect(w.impacts[0].affected_requirements).toContain('REQ-001');
    expect(w.assessment.matrix[0].verification_outcomes).toEqual(
      before.assessment.matrix[0].verification_outcomes,
    );
    await user.click(screen.getByRole('button', { name: 'Issues' }));
    await user.clear(screen.getByLabelText('Review rationale'));
    await user.type(
      screen.getByLabelText('Review rationale'),
      'Reviewed synthetic traceability exception; retain uncertainty',
    );
    await user.type(
      screen.getByLabelText('Known risk'),
      'Incomplete traceability can conceal unverified implementation',
    );
    await user.type(
      screen.getByLabelText('Corrective action'),
      'Review actual manufacturer, implementation and verification records before product use',
    );
    w = await workspace();
    for (const issue of w.assessment.issues) {
      await waitFor(() =>
        expect(screen.getByRole('button', { name: `Accept Risk ${issue.id}` })).toBeEnabled(),
      );
      await user.click(screen.getByRole('button', { name: `Accept Risk ${issue.id}` }));
      await waitFor(async () =>
        expect((await workspace()).assessment.issues.find((i) => i.id === issue.id)?.status).toBe(
          'ACCEPTED_RISK',
        ),
      );
    }
    await user.click(screen.getByRole('button', { name: 'Review' }));
    await user.click(
      screen.getByRole('checkbox', { name: /I reviewed this traceability assessment/ }),
    );
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Approve Traceability Baseline' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Approve Traceability Baseline' }));
    await waitFor(async () => expect((await workspace()).baselines).toHaveLength(1));
    await user.click(screen.getByRole('button', { name: 'Export' }));
    await screen.findByRole('option', { name: /TRACEBASE-001@1/ });
    await user.selectOptions(screen.getByLabelText('Export source'), '1');
    await user.click(screen.getByRole('button', { name: 'Export Traceability Report' }));
    await screen.findByRole('status');
    expect(screen.getByText(/"export_scope": "IMMUTABLE_BASELINE_SNAPSHOT"/)).toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText('Export format'), 'csv');
    await waitFor(() =>
      expect(screen.getByRole('button', { name: 'Export Traceability Report' })).toBeEnabled(),
    );
    await user.click(screen.getByRole('button', { name: 'Export Traceability Report' }));
    await waitFor(() => expect(screen.getByRole('status')).toHaveTextContent('.csv'));
    rendered.unmount();
    rendered = render(view());
    await screen.findByLabelText('Engineer name');
    await user.click(screen.getByRole('button', { name: 'History' }));
    expect(await screen.findByText(/TRACEBASE-001@1/)).toBeInTheDocument();
    const frozen = (await workspace()).baselines[0].assessment;
    const sr = await fetch(`${base}/api/projects/${project}/component-selection/workspace`, {
      headers,
    });
    const sw = await sr.json();
    const selected = sw.selections.find((s: { id: string }) => s.id === selection.artifact_id);
    const input = { ...selected.input, quantity: selected.input.quantity + 1 };
    const changed = await fetch(
      `${base}/api/projects/${project}/component-selection/records/selections/${selected.id}`,
      {
        method: 'PATCH',
        headers,
        body: JSON.stringify({
          input,
          expected_revision: selected.revision,
          expected_fingerprint: sw.fingerprint,
          actor: 'Synthetic integration reviewer',
        }),
      },
    );
    expect(changed.ok).toBe(true);
    await user.click(screen.getByRole('button', { name: 'Refresh' }));
    await waitFor(async () => expect((await workspace()).assessment.graph.status).toBe('STALE'));
    w = await workspace();
    expect(w.baselines[0].approval_status).toBe('STALE');
    expect(w.baselines[0].assessment).toEqual(frozen);
    expect(
      w.assessment.graph.nodes
        .filter((n) => n.artifact_type === 'VERIFICATION_RESULT')
        .every((n) => n.data.outcome !== 'PASS'),
    ).toBe(true);
    rendered.unmount();
  }, 120000);
});
