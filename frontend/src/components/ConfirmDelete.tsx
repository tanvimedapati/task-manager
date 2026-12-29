import { useState } from 'react';
import { messageFor, type Task } from '../api';
import { Modal } from './Modal';

interface Props {
  task: Task;
  busy: boolean;
  onConfirm: () => Promise<void>;
  onClose: () => void;
}

export function ConfirmDelete({ task, busy, onConfirm, onClose }: Props) {
  const [failure, setFailure] = useState('');

  async function confirm() {
    setFailure('');
    try {
      await onConfirm();
    } catch (error) {
      setFailure(messageFor(error));
    }
  }

  return (
    <Modal title="Delete task?" busy={busy} onClose={onClose}>
      {failure && (
        <p className="alert" role="alert">
          {failure}
        </p>
      )}
      <p className="confirm-text">
        “{task.title}” will be permanently deleted. This cannot be undone.
      </p>
      <div className="actions">
        <button type="button" className="button" onClick={onClose} disabled={busy}>
          Cancel
        </button>
        <button type="button" className="button danger" onClick={confirm} disabled={busy}>
          {busy ? 'Deleting…' : 'Delete task'}
        </button>
      </div>
    </Modal>
  );
}
