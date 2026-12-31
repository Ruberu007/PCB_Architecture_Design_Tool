import { act, render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router-dom';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { assistantApi } from '../api/assistant';
import { AssistantProvider } from '../assistant/AssistantProvider';
import { AssistantBar, AssistantPanel } from '../assistant/AssistantPanel';
import { DraftReview } from '../assistant/DraftReview';
import { powerValues } from '../assistant/design';
import { draftNotes, easy, noteOf, ready } from '../assistant/open-points';
import type { Draft, Outcome } from '../assistant/types';
import { ProgressContext } from '../progress/progress-context';
import type { PowerRecord } from '../types/power';

const first = vi.hoisted(() => vi.fn());
const second = vi.hoisted(() => vi.fn());
const project = vi.hoisted(() => ({ id: 'p1' }));
const ai = vi.hoisted(() => ({ configured: true }));
vi.mock('../assistant/design', async (original) => ({
  ...(await original<typeof import('../assistant/design')>()),
  designRunners: [{ path: '/engineering-requirements', prepare: first }],
}));
vi.mock('../assistant/parts', () => ({ partRunners: [{ path: '/components', prepare: second }] }));
vi.mock('../assistant/checks', () => ({ checkRunners: [] }));
vi.mock('../hooks/workspace-context', () => ({
  useWorkspace: () => ({ project: { id: project.id } }),
}));
vi.mock('../hooks/ai-context', () => ({
  useAi: () => ({
    loading: false,
    config: { config: ai.configured ? { provider: 'OPENAI', model: 'm' } : null },
  }),
}));

const sample = (over: Partial<Draft> = {}): Draft => ({
  title: 'Check 2 requirements',
  intro: 'From your text.',
  mode: 'check',
  items: [
    { id: 'a', title: 'Bluetooth' },
    { id: 'b', title: 'Battery' },
  ],
  preset: ['a', 'b'],
  confirm: 'Approve requirements',
  save: vi.fn(async () => {}),
  ...over,
});
const asDraft = (draft: Draft): Outcome => ({ kind: 'draft', draft });
const next = {
  path: '/engineering-requirements',
  action: 'Review and approve requirements',
  why: '',
  detail: 'Approve them.',
};
const tree = (path = '/') => (
  <MemoryRouter initialEntries={[path]}>
    <ProgressContext.Provider
      value={{
        statuses: [{ path: '/components', state: 'current', hasRecords: false }],
        next: next as never,
        loading: false,
      }}
    >
      <AssistantProvider>
        <AssistantPanel />
        <AssistantBar />
      </AssistantProvider>
    </ProgressContext.Provider>
  </MemoryRouter>
);
const press = (name: RegExp | string) => userEvent.click(screen.getByRole('button', { name }));

describe('AI assistant', () => {
  beforeEach(() => {
    first.mockReset().mockResolvedValue({ kind: 'done' });
    second.mockReset().mockResolvedValue({ kind: 'done' });
    ai.configured = true;
    project.id = 'p1';
  });
  it('asks for an AI model first', () => {
    ai.configured = false;
    render(tree());
    expect(screen.getByRole('link', { name: 'Connect AI' })).toHaveAttribute(
      'href',
      '/ai-settings',
    );
    expect(screen.queryByRole('button', { name: 'Let the AI do it' })).not.toBeInTheDocument();
  });
  it('prepares a stage, saves only after approval, then goes to the next stage by itself', async () => {
    const draft = sample();
    first.mockResolvedValueOnce(asDraft(draft));
    second.mockResolvedValue({ kind: 'stop', message: 'No part was confirmed.' });
    render(tree());
    await press('Let the AI do it');
    await screen.findByText('Check 2 requirements');
    expect(draft.save).not.toHaveBeenCalled();
    expect(second).not.toHaveBeenCalled();
    await userEvent.click(screen.getByLabelText(/Battery/));
    // Without a name nothing is approved.
    await press('Approve requirements');
    expect(draft.save).not.toHaveBeenCalled();
    await userEvent.type(screen.getByLabelText('Your name'), 'Milinda');
    await press('Approve requirements');
    expect(await screen.findByText('No part was confirmed.')).toBeInTheDocument();
    expect(draft.save).toHaveBeenCalledWith(new Set(['a']), 'Milinda', expect.any(Function));
    expect(screen.getByRole('link', { name: 'Open this stage' })).toHaveAttribute(
      'href',
      '/components',
    );
  });
  it('shows a failed step and can try again', async () => {
    first.mockRejectedValueOnce(new Error('The AI did not answer in time.'));
    render(tree());
    await press('Let the AI do it');
    expect(await screen.findByRole('alert')).toHaveTextContent('The AI did not answer in time.');
    await press('Try again');
    expect(await screen.findByText('All stages are finished')).toBeInTheDocument();
  });
  it('stops on request and ignores the late answer', async () => {
    let finish: (value: Outcome) => void = () => {};
    first.mockReturnValueOnce(new Promise((resolve) => (finish = resolve)));
    render(tree());
    await press('Let the AI do it');
    await press('Stop');
    await act(async () => finish(asDraft(sample())));
    expect(screen.getByRole('button', { name: 'Let the AI do it' })).toBeInTheDocument();
    expect(second).not.toHaveBeenCalled();
  });
  it('never shows the draft of one project inside another project', async () => {
    first.mockResolvedValue(asDraft(sample()));
    const view = render(tree());
    await press('Let the AI do it');
    await screen.findByText('Check 2 requirements');
    project.id = 'p2';
    view.rerender(tree());
    await waitFor(() => expect(screen.queryByText('Check 2 requirements')).not.toBeInTheDocument());
  });
  it('offers the AI on the page of the current stage only', () => {
    const view = render(tree('/components'));
    expect(screen.getByLabelText('AI assistant')).toHaveTextContent('The AI can do this stage');
    view.unmount();
    render(tree('/traceability'));
    expect(screen.queryByLabelText('AI assistant')).not.toBeInTheDocument();
  });
});

describe('approval form', () => {
  const show = (draft: Draft, onApprove = vi.fn()) => {
    render(
      <MemoryRouter>
        <DraftReview draft={draft} path="/x" onApprove={onApprove} />
      </MemoryRouter>,
    );
    return onApprove;
  };
  it('needs every open point, and a warning is never ticked for the person', async () => {
    const approve = show(
      sample({
        allNeeded: true,
        items: [
          { id: 'a', title: 'Failed check', careful: true },
          { id: 'b', title: 'Unknown value' },
        ],
        preset: ['b'],
      }),
    );
    await userEvent.type(screen.getByLabelText('Your name'), 'M');
    await press('Tick all without a warning');
    expect(screen.getByLabelText('Failed check')).not.toBeChecked();
    expect(screen.getByRole('button', { name: 'Approve requirements' })).toBeDisabled();
    await userEvent.click(screen.getByLabelText('Failed check'));
    await press('Approve requirements');
    expect(approve).toHaveBeenCalledWith(new Set(['a', 'b']), 'M');
  });
  it('cannot accept a part that was not found in an official document', async () => {
    const approve = show(
      sample({
        items: [
          { id: 'a', title: 'Real' },
          { id: 'b', title: 'Invented', blocked: 'Not found' },
        ],
        preset: ['a'],
      }),
    );
    expect(screen.getByLabelText(/Invented/)).toBeDisabled();
    await userEvent.type(screen.getByLabelText('Your name'), 'M');
    await press('Approve requirements');
    expect(approve).toHaveBeenCalledWith(new Set(['a']), 'M');
  });
  it('keeps one choice for each block', async () => {
    const approve = show(
      sample({
        mode: 'choice',
        items: [
          { id: '1', group: 'Radio', title: 'Part A' },
          { id: '2', group: 'Radio', title: 'Part B' },
          { id: '3', group: 'Sensor', title: 'Part C' },
        ],
        preset: ['1', '3'],
      }),
    );
    await userEvent.type(screen.getByLabelText('Your name'), 'M');
    await userEvent.click(screen.getByLabelText('Part B'));
    await press('Approve requirements');
    expect(approve).toHaveBeenCalledWith(new Set(['3', '2']), 'M');
  });
});

describe('open points', () => {
  it('asks in small groups and puts warnings first without ticking them', async () => {
    const notes = vi.spyOn(assistantApi, 'notes').mockImplementation(async (_, __, items) => ({
      notes: items.map((i) => ({
        key: i.key,
        justification: i.key === 'k3' ? 'Not recommended: solve this first.' : 'Fine for now',
        known_risk: 'Risk',
        corrective_action: 'Action',
      })),
    }));
    const points = Array.from({ length: 25 }, (_, i) => ({
      key: `k${i}`,
      title: `Point ${i}`,
      detail: '',
      careful: i === 7,
    }));
    const items = await draftNotes('p', 'Stage', points, () => {});
    expect(notes).toHaveBeenCalledTimes(2);
    expect(items.slice(0, 2).map((i) => i.id)).toEqual(['k3', 'k7']);
    expect(ready(items)).toHaveLength(23);
    expect(noteOf(items, 'k3').known_risk).toBe('Risk');
    expect(() => noteOf(items, 'unknown')).toThrow();
  });
  it('writes rule codes in plain words', () => {
    expect(easy('CURRENT_PEAK: NotVerified')).toBe('Current peak: not verified');
    expect(easy('REQUIREMENT:REQ-001: NotVerified')).toBe('REQ-001: not verified');
  });
  it('lists only the known power values', () => {
    const quantity = (value: number | null) => ({
      value,
      unit: 'mA',
      origin: 'AI_SUGGESTED',
      evidence_ids: [],
      rationale: '',
    });
    const record = {
      entity: { kind: 'PROFILE', input: { typical: quantity(5), peak: quantity(null) } },
    } as unknown as PowerRecord;
    expect(powerValues(record)).toBe('typical 5 mA');
  });
});
