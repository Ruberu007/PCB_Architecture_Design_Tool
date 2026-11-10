import { render, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, useLocation } from 'react-router-dom';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { FirstRunSetup } from '../components/layout/FirstRunSetup';
import { desktopHeaders } from '../api/desktop-session';
function Location() {
  return <p data-testid="location">{useLocation().pathname}</p>;
}
afterEach(() => {
  delete window.__PCB_DESKTOP__;
  delete window.__TAURI__;
});
describe('desktop release integration', () => {
  it('adds a session header only in the desktop host', () => {
    expect(desktopHeaders()).toEqual({});
    window.__PCB_DESKTOP__ = {
      apiBaseUrl: 'http://127.0.0.1:1234',
      sessionToken: 'test-session',
      version: '0.1.0',
      firstRun: false,
    };
    expect(desktopHeaders()).toEqual({ Authorization: 'Bearer test-session' });
  });
  it('shows no desktop onboarding in the web workspace', () => {
    render(
      <MemoryRouter>
        <FirstRunSetup />
      </MemoryRouter>,
    );
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });
  it('reuses AI settings after explicitly completing first-run setup', async () => {
    window.__PCB_DESKTOP__ = {
      apiBaseUrl: 'http://127.0.0.1:1234',
      sessionToken: 'test-session',
      version: '0.1.0',
      firstRun: true,
    };
    const invoke = vi.fn().mockResolvedValue(undefined);
    window.__TAURI__ = { core: { invoke } };
    const user = userEvent.setup();
    render(
      <MemoryRouter>
        <FirstRunSetup />
        <Location />
      </MemoryRouter>,
    );
    expect(screen.getByRole('dialog', { name: 'Welcome to PCB Architect AI' })).toBeVisible();
    expect(screen.getByText(/may incur charges/)).toBeVisible();
    await user.click(screen.getByRole('button', { name: 'Configure AI provider' }));
    expect(invoke).toHaveBeenCalledWith('finish_onboarding');
    await waitFor(() => expect(screen.getByTestId('location')).toHaveTextContent('/ai-settings'));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });
});
