import { useId, useLayoutEffect, useRef, type ReactNode } from 'react';

interface Props {
  title: string;
  /** While true, Escape does not close the dialog. */
  busy: boolean;
  onClose: () => void;
  children: ReactNode;
}

/** A native modal dialog: the browser traps focus and restores it on close. */
export function Modal({ title, busy, onClose, children }: Props) {
  const ref = useRef<HTMLDialogElement>(null);
  const titleId = useId();

  // A layout effect, so that closing happens while the dialog is still in the page and the
  // browser can return focus to where it was.
  useLayoutEffect(() => {
    const dialog = ref.current!;
    if (!dialog.open) dialog.showModal();
    return () => dialog.close();
  }, []);

  return (
    <dialog
      ref={ref}
      aria-labelledby={titleId}
      onCancel={(event) => {
        event.preventDefault();
        if (!busy) onClose();
      }}
      // The close event arrives late. Ignore it if the dialog has been opened again.
      onClose={() => {
        const dialog = ref.current;
        if (!dialog || dialog.open) return;
        // Some browsers close on a second Escape even when `cancel` was prevented.
        if (busy) dialog.showModal();
        else onClose();
      }}
    >
      <h2 id={titleId}>{title}</h2>
      {children}
    </dialog>
  );
}
