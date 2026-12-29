import { useState, type FormEvent } from 'react';
import { messageFor, type Task } from '../api';
import {
  MAX_DESCRIPTION_CHARS,
  MAX_TITLE_CHARS,
  countChars,
  descriptionError,
  titleError,
} from '../validation';
import { Modal } from './Modal';

export interface FormValues {
  title: string;
  description: string;
  completed: boolean;
}

interface Props {
  /** The task being edited, or nothing when creating one. */
  task?: Task;
  busy: boolean;
  onSubmit: (values: FormValues) => Promise<void>;
  onClose: () => void;
}

export function TaskForm({ task, busy, onSubmit, onClose }: Props) {
  const [title, setTitle] = useState(task?.title ?? '');
  const [description, setDescription] = useState(task?.description ?? '');
  const [completed, setCompleted] = useState(task?.completed ?? false);
  const [submitted, setSubmitted] = useState(false);
  const [failure, setFailure] = useState('');

  const titleProblem = submitted ? titleError(title) : undefined;
  const descriptionProblem = descriptionError(description);

  async function submit(event: FormEvent) {
    event.preventDefault();
    setSubmitted(true);
    setFailure('');
    if (titleError(title) || descriptionError(description)) return;
    try {
      await onSubmit({ title, description, completed });
    } catch (error) {
      setFailure(messageFor(error));
    }
  }

  return (
    <Modal title={task ? 'Edit task' : 'New task'} busy={busy} onClose={onClose}>
      <form onSubmit={submit} noValidate>
        {failure && (
          <p className="alert" role="alert">
            {failure}
          </p>
        )}

        <label htmlFor="task-title">Title</label>
        <input
          id="task-title"
          value={title}
          onChange={(event) => setTitle(event.target.value)}
          required
          aria-invalid={titleProblem !== undefined}
          aria-describedby="task-title-help"
        />
        <p id="task-title-help" className={titleProblem ? 'help error' : 'help'}>
          {titleProblem ?? `${countChars(title)} / ${MAX_TITLE_CHARS}`}
        </p>

        <label htmlFor="task-description">
          Description <span className="optional">(optional)</span>
        </label>
        <textarea
          id="task-description"
          rows={5}
          value={description}
          onChange={(event) => setDescription(event.target.value)}
          aria-invalid={descriptionProblem !== undefined}
          aria-describedby="task-description-help"
        />
        <p id="task-description-help" className={descriptionProblem ? 'help error' : 'help'}>
          {descriptionProblem ?? `${countChars(description)} / ${MAX_DESCRIPTION_CHARS}`}
        </p>

        {task && (
          <label className="check">
            <input
              type="checkbox"
              checked={completed}
              onChange={(event) => setCompleted(event.target.checked)}
            />
            Completed
          </label>
        )}

        <div className="actions">
          <button type="button" className="button" onClick={onClose} disabled={busy}>
            Cancel
          </button>
          <button type="submit" className="button primary" disabled={busy}>
            {busy ? 'Saving…' : task ? 'Save changes' : 'Create task'}
          </button>
        </div>
      </form>
    </Modal>
  );
}
