import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { DetailPanel } from '../common/DetailPanel';
import { Button } from '../common/Button';

/** Desktop-only onboarding. Reuses settings, never sends an AI request. */
export function FirstRunSetup() {
  const [open, setOpen] = useState(Boolean(window.__PCB_DESKTOP__?.firstRun));
  const [error, setError] = useState('');
  const navigate = useNavigate();
  async function finish(path?: string) {
    try {
      await window.__TAURI__?.core.invoke('finish_onboarding');
      setOpen(false);
      if (path) navigate(path);
    } catch {
      setError('Setup preference could not be saved. You can close this dialog and continue.');
    }
  }
  return (
    <DetailPanel
      open={open}
      onOpenChange={setOpen}
      title="Welcome to PCB Architect AI"
      description="Your projects stay on this computer."
      modal
    >
      <p>
        The AI prepares every stage of your PCB plan. You check each result and approve it. Connect
        your AI model first.
      </p>
      <p>
        Your API key is saved in the password store of this computer. AI requests send your project
        text to the provider you choose, and your provider may charge you. The connection test is
        also a small request.
      </p>
      <p>Check all AI results yourself before you use them in hardware.</p>
      {error && <p role="alert">{error}</p>}
      <Button variant="primary" onClick={() => void finish('/ai-settings')}>
        Connect AI
      </Button>
      <Button onClick={() => void finish('/requirements')}>Describe your product</Button>
      <Button variant="ghost" onClick={() => void finish()}>
        Not now
      </Button>
    </DetailPanel>
  );
}
