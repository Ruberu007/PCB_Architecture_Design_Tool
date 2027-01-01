import { render, screen, within, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, it, expect } from 'vitest';
import { AboutAcknowledgements } from '../components/layout/AboutAcknowledgements';

describe('About & Acknowledgements', () => {
  it('opens from the keyboard, renders attribution and safe links, and restores focus on Escape', async () => {
    const user = userEvent.setup();
    render(<AboutAcknowledgements />);
    const trigger = screen.getByRole('button', { name: 'About & Acknowledgements' });
    await user.tab();
    expect(trigger).toHaveFocus();
    await user.keyboard('{Enter}');
    const dialog = screen.getByRole('dialog', { name: 'About PCB Architect AI' });
    expect(dialog).toHaveAccessibleDescription('A Note from the Creator');
    for (const text of [
      'Mr. U. Kumarasena',
      'Mr. Chathushka',
      'Mr. Binura',
      'Mr. Pasindu',
      'Mr. Bhanuka',
      'Mr. Abinayan',
      'Japan, China, Russia, Europe, Taiwan',
    ]) {
      expect(within(dialog).getByText(new RegExp(text))).toBeVisible();
    }
    expect(within(dialog).getByText(/independently reviewed and verified/)).toBeVisible();
    expect(within(dialog).getByText(/published license/)).toBeVisible();
    expect(within(dialog).getByText('M. L. Ruberu')).toBeVisible();
    for (const url of ['https://github.com/Ruberu007', 'https://protonest.co']) {
      const link = within(dialog).getByRole('link', { name: url });
      expect(link).toHaveAttribute('href', url);
      expect(link).toHaveAttribute('target', '_blank');
      expect(link).toHaveAttribute('rel', 'noopener noreferrer');
    }
    expect(dialog.contains(document.activeElement)).toBe(true);
    await user.keyboard('{Escape}');
    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(trigger).toHaveFocus();
  });
  it('closes using the existing accessible close button', async () => {
    const user = userEvent.setup();
    render(<AboutAcknowledgements />);
    await user.click(screen.getByRole('button', { name: 'About & Acknowledgements' }));
    await user.click(screen.getByRole('button', { name: 'Close details' }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });
});
