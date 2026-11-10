import { version } from '../../../package.json';
import { useState } from 'react';
import { Button } from '../common/Button';
import { DetailPanel } from '../common/DetailPanel';

export function AboutAcknowledgements() {
  const [open, setOpen] = useState(false);
  return (
    <>
      <Button variant="ghost" size="small" onClick={() => setOpen(true)}>
        About &amp; Acknowledgements
      </Button>
      <DetailPanel
        open={open}
        onOpenChange={setOpen}
        title="About PCB Architect AI"
        description="A Note from the Creator"
        modal
      >
        <div className="about-acknowledgements">
          <p>Version {version}</p>
          <p>
            PCB Architect AI was developed entirely with the assistance of artificial intelligence.
            My contribution was the original concept, ideas, and engineering direction, while AI
            tools were used to implement the software.
          </p>
          <p>
            Please note that this tool may not always produce complete or accurate results. Its
            component database, manufacturer references, and engineering recommendations may not
            cover every electronic component or technology developed worldwide, including those from
            Japan, China, Russia, Europe, Taiwan, and other regions.
          </p>
          <p>
            All AI-generated engineering results should be independently reviewed and verified
            before being used in real hardware designs.
          </p>
          <p>
            The codebase is intended to be open-source. You are welcome to clone, modify, improve,
            and use the project in accordance with its published license.
          </p>
          <h3>Acknowledgements</h3>
          <p>
            I would like to express my sincere gratitude to my colleagues at Protonest, especially
            Mr. U. Kumarasena, Mr. Chathushka, Mr. Binura, Mr. Pasindu, Mr. Bhanuka, Mr. Abinayan,
            and everyone else who contributed valuable feedback, suggestions, and encouragement
            throughout this project.
          </p>
          <p>Thank you for your support and contributions.</p>
          <p>
            <strong>M. L. Ruberu</strong>
          </p>
          <p>Creator — PCB Architect AI</p>
          <p>
            GitHub:{' '}
            <a href="https://github.com/Ruberu007" target="_blank" rel="noopener noreferrer">
              https://github.com/Ruberu007
            </a>
          </p>
          <p>
            Protonest:{' '}
            <a href="https://protonest.co" target="_blank" rel="noopener noreferrer">
              https://protonest.co
            </a>
          </p>
        </div>
      </DetailPanel>
    </>
  );
}
