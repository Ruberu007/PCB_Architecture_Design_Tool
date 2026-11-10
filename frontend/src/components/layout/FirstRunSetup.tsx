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
      description="Your projects stay on this computer. You control every engineering approval."
      modal
    >
      <p>Create or open a project to begin. Manual engineering work does not require an API key.</p>
      <p>
        For AI assistance, open AI Provider Settings, choose your provider and exact model, enter
        your key, save settings, then test the connection. The test sends a small request and may
        incur charges. Installation never sends paid AI requests.
      </p>
      <p>
        Desktop credentials are stored in your OS credential store. Independently review all
        AI-generated results before using them in hardware.
      </p>
      {error && <p role="alert">{error}</p>}
      <Button variant="primary" onClick={() => void finish('/ai-settings')}>
        Configure AI provider
      </Button>
      <Button onClick={() => void finish('/requirements')}>Create first project</Button>
      <Button variant="ghost" onClick={() => void finish()}>
        Skip setup for now
      </Button>
    </DetailPanel>
  );
}
