import * as Dialog from '@radix-ui/react-dialog';
import { X } from 'lucide-react';
import { useRef, type ReactNode } from 'react';
import { Button } from './Button';

export function DetailPanel({
  open,
  onOpenChange,
  title,
  description,
  children,
  footer,
  modal = false,
  error,
}: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  title: string;
  description: string;
  children: ReactNode;
  footer?: ReactNode;
  modal?: boolean;
  /** Shown inside the dialog, because the page behind it is covered. */
  error?: string;
}) {
  const previousFocus = useRef<HTMLElement | null>(null);
  return (
    <Dialog.Root open={open} onOpenChange={onOpenChange}>
      <Dialog.Portal>
        <Dialog.Overlay className="dialog-overlay" />
        <Dialog.Content
          className={modal ? 'dialog-content' : 'detail-panel'}
          onOpenAutoFocus={() => {
            previousFocus.current = document.activeElement as HTMLElement | null;
          }}
          onCloseAutoFocus={(event) => {
            event.preventDefault();
            const target = previousFocus.current;
            if (target?.isConnected && !(target instanceof HTMLButtonElement && target.disabled))
              target.focus();
            else document.getElementById('workspace-main')?.focus();
          }}
        >
          <div className="detail-heading">
            <div>
              <Dialog.Title>{title}</Dialog.Title>
              <Dialog.Description>{description}</Dialog.Description>
            </div>
            <Dialog.Close asChild>
              <Button variant="ghost" size="icon" aria-label="Close details">
                <X size={18} />
              </Button>
            </Dialog.Close>
          </div>
          <div className="detail-body">
            {error && (
              <p role="alert" className="error-banner">
                {error}
              </p>
            )}
            {children}
          </div>
          {footer && <div className="detail-footer">{footer}</div>}
        </Dialog.Content>
      </Dialog.Portal>
    </Dialog.Root>
  );
}
