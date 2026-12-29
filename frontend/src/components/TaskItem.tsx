import type { Task } from '../api';

const dateFormat = new Intl.DateTimeFormat(undefined, {
  dateStyle: 'medium',
  timeStyle: 'short',
});

interface Props {
  task: Task;
  busy: boolean;
  onToggle: () => void;
  onEdit: () => void;
  onDelete: () => void;
}

export function TaskItem({ task, busy, onToggle, onEdit, onDelete }: Props) {
  const updated = task.updated_at !== task.created_at;
  // `aria-disabled` rather than `disabled`, which would drop keyboard focus.
  const whenIdle = (action: () => void) => () => {
    if (!busy) action();
  };
  return (
    <li className={task.completed ? 'task done' : 'task'} aria-busy={busy}>
      <input
        type="checkbox"
        className="toggle"
        checked={task.completed}
        onChange={whenIdle(onToggle)}
        aria-disabled={busy}
        aria-label={`Completed: ${task.title}`}
      />
      <div className="task-body">
        <h3>{task.title}</h3>
        {task.description && <p className="description">{task.description}</p>}
        <p className="meta">
          <span className="status">{task.completed ? 'Completed' : 'Pending'}</span>
          <span>
            Created <time dateTime={task.created_at}>{dateFormat.format(new Date(task.created_at))}</time>
          </span>
          {updated && (
            <span>
              Updated <time dateTime={task.updated_at}>{dateFormat.format(new Date(task.updated_at))}</time>
            </span>
          )}
        </p>
      </div>
      <div className="task-actions">
        <button type="button" className="button" onClick={whenIdle(onEdit)} aria-disabled={busy} aria-label={`Edit: ${task.title}`}>
          Edit
        </button>
        <button type="button" className="button subtle-danger" onClick={whenIdle(onDelete)} aria-disabled={busy} aria-label={`Delete: ${task.title}`}>
          Delete
        </button>
      </div>
    </li>
  );
}
