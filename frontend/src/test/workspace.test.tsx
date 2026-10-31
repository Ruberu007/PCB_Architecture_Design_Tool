import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';
import { App } from '../App';
import { navigation } from '../routes/navigation';
import { demoComponents, demoEvidence } from '../data/demo/workspace';
vi.mock('../config', () => ({ runtime: { demoMode: true, apiBaseUrl: '' } }));

beforeEach(() => {
  vi.stubGlobal('fetch', vi.fn());
});
describe('Engineering demo workspace', () => {
  it('restores the complete requirement draft from session history', async () => {
    window.location.hash = '#/requirements';
    render(<App />);
    const user = userEvent.setup();
    const description = screen.getByLabelText('Project description');
    await user.clear(description);
    await user.type(description, 'Saved product context');
    await user.click(screen.getByRole('button', { name: 'Save draft' }));
    await user.clear(description);
    await user.type(description, 'Unsaved replacement context');
    await user.click(screen.getByText('v1'));
    await user.click(screen.getByRole('button', { name: 'Load into editor' }));
    expect(description).toHaveValue('Saved product context');
    expect(fetch).not.toHaveBeenCalled();
  });
  it.each(navigation)(
    'renders the $title route without a backend call',
    async ({ path, title }) => {
      window.location.hash = `#${path}`;
      render(<App />);
      expect(await screen.findByRole('heading', { level: 1, name: title })).toBeInTheDocument();
      expect(fetch).not.toHaveBeenCalled();
    },
  );
  it('navigates between the sidebar routes', async () => {
    render(<App />);
    const user = userEvent.setup();
    const nav = screen.getByRole('navigation', { name: 'Engineering navigation' });
    await user.click(within(nav).getByText('01. Requirements'));
    await user.click(
      within(nav).getByRole('link', {
        name: /Structured Requirements/,
      }),
    );
    expect(
      await screen.findByRole('heading', { level: 1, name: 'Engineering requirements' }),
    ).toBeInTheDocument();
    expect(window.location.hash).toBe('#/engineering-requirements');
  });
  it('keeps approval separate from verification and filters the register', async () => {
    window.location.hash = '#/engineering-requirements';
    render(<App />);
    const user = userEvent.setup();
    await user.click(screen.getByRole('button', { name: 'Approve REQ-001' }));
    const row = screen.getByText('REQ-001').closest('tr')!;
    expect(within(row).getByText('Engineer reviewed · demo')).toBeInTheDocument();
    expect(within(row).getByText('Defined')).toBeInTheDocument();
    await user.selectOptions(screen.getByLabelText('Filter by Category'), 'GNSS');
    expect(screen.getByText('REQ-003')).toBeInTheDocument();
    expect(screen.queryByText('REQ-001')).not.toBeInTheDocument();
  });
  it('records explicit selection, retains evidence state, and permits only one choice per block', async () => {
    window.location.hash = '#/component-selection';
    render(<App />);
    const user = userEvent.setup();
    const gnss = screen.getByRole('heading', { name: 'GNSS', level: 2 }).closest('section')!;
    const first = within(gnss).getAllByRole('button', { name: 'Select component' })[0];
    await user.click(first);
    await user.click(screen.getByRole('button', { name: 'Confirm selection' }));
    expect(within(gnss).getAllByText('Selected by engineer').length).toBeGreaterThan(0);
    expect(within(gnss).getByText('AI recommended')).toBeInTheDocument();
    expect(within(gnss).getByText('Unverified')).toBeInTheDocument();
    await user.click(within(gnss).getAllByRole('button', { name: 'Select component' })[0]);
    await user.click(screen.getByRole('button', { name: 'Confirm selection' }));
    expect(within(gnss).getAllByRole('button', { name: 'Selected by engineer' })).toHaveLength(1);
    expect(within(gnss).getByText('Conflicting')).toBeInTheDocument();
    expect(fetch).not.toHaveBeenCalled();
  });
  it('opens traceability details using the keyboard', async () => {
    window.location.hash = '#/traceability';
    render(<App />);
    const user = userEvent.setup();
    const row = screen.getByLabelText('Open details for TRACE-001');
    row.focus();
    await user.keyboard('{Enter}');
    expect(await screen.findByRole('dialog')).toBeInTheDocument();
    expect(screen.getByRole('heading', { name: 'Traceability · REQ-001' })).toBeInTheDocument();
    await user.keyboard('{Escape}');
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(row).toHaveFocus();
  });
  it('disables AI network actions and never exposes a fake connected state in preview', async () => {
    window.location.hash = '#/ai-settings';
    render(<App />);
    expect(await screen.findByRole('button', { name: 'Save configuration' })).toBeDisabled();
    expect(screen.getByRole('button', { name: 'Test connection' })).toBeDisabled();
    expect(fetch).not.toHaveBeenCalled();
    expect(screen.queryByText('Connection test passed · this session')).not.toBeInTheDocument();
  });
  it('does not represent demo candidate or evidence specifications as verified', () => {
    expect(
      demoComponents.every(
        (candidate) =>
          candidate.verificationState !== 'VERIFIED' &&
          candidate.partNumber === null &&
          candidate.manufacturer === null,
      ),
    ).toBe(true);
    expect(demoEvidence.every((evidence) => evidence.state !== 'VERIFIED')).toBe(true);
  });
});
