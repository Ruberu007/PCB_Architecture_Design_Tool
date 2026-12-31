import { useState } from 'react';
import { CircleHelp } from 'lucide-react';
import { pageHelp } from '../../data/page-help';
import { Button } from '../common/Button';
import { DetailPanel } from '../common/DetailPanel';
/** The “?” button: what to do on this page and what its technical words mean. */
export function PageHelp({ path, title }: { path: string; title: string }) {
  const [open, setOpen] = useState(false);
  const help = pageHelp[path];
  if (!help) return null;
  return (
    <>
      <Button onClick={() => setOpen(true)}>
        <CircleHelp size={16} aria-hidden="true" />
        Help
      </Button>
      <DetailPanel
        open={open}
        onOpenChange={setOpen}
        title={title}
        description="Help for this page"
      >
        <section>
          <h3>What to do</h3>
          <ol className="help-steps">
            {help.steps.map((step) => (
              <li key={step}>{step}</li>
            ))}
          </ol>
        </section>
        <section>
          <h3>Words on this page</h3>
          <dl className="help-words">
            {help.words.map(([term, meaning]) => (
              <div key={term}>
                <dt>{term}</dt>
                <dd>{meaning}</dd>
              </div>
            ))}
          </dl>
        </section>
      </DetailPanel>
    </>
  );
}
