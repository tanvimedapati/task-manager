import { useState } from 'react';
import { ApiError, messageFor, type Task, type TaskChanges } from './api';
import { ConfirmDelete } from './components/ConfirmDelete';
import { TaskForm, type FormValues } from './components/TaskForm';
import { TaskItem } from './components/TaskItem';
import { useTasks } from './useTasks';

type Filter = 'all' | 'pending' | 'completed';

const FILTERS: { value: Filter; label: string; empty: string }[] = [
  { value: 'all', label: 'All', empty: 'No tasks yet.' },
  { value: 'pending', label: 'Pending', empty: 'Nothing pending. All tasks are completed.' },
  { value: 'completed', label: 'Completed', empty: 'No completed tasks yet.' },
];

type OpenDialog =
  | { kind: 'create' }
  | { kind: 'edit'; task: Task }
  | { kind: 'delete'; task: Task }
  | null;

interface Notice {
  kind: 'success' | 'error';
  text: string;
}

export default function App() {
  const { tasks, loadState, loadError, busy, reload, create, update, remove, fetchOne } = useTasks();
  const [filter, setFilter] = useState<Filter>('all');
  const [dialog, setDialog] = useState<OpenDialog>(null);
  const [notice, setNotice] = useState<Notice | null>(null);

  const ready = loadState === 'ready';
  const completed = tasks.filter((task) => task.completed).length;
  const counts: Record<Filter, number> = {
    all: tasks.length,
    pending: tasks.length - completed,
    completed,
  };
  const visible = tasks.filter(
    (task) => filter === 'all' || task.completed === (filter === 'completed'),
  );

  const succeed = (text: string) => setNotice({ kind: 'success', text });
  const fail = (error: unknown) => setNotice({ kind: 'error', text: messageFor(error) });

  function open(next: OpenDialog) {
    setNotice(null);
    setDialog(next);
  }

  /** A task that is gone leaves nothing to retry, so close the dialog and say so. */
  function handleGone(error: unknown) {
    if (!(error instanceof ApiError && error.kind === 'not-found')) throw error;
    setDialog(null);
    fail(error);
  }

  async function createFrom({ title, description }: FormValues) {
    const task = await create(description === '' ? { title } : { title, description });
    if (!task) return;
    setDialog(null);
    if (filter === 'completed') setFilter('all');
    succeed('Task created.');
  }

  async function saveEdit(before: Task, values: FormValues) {
    // Send only what the user changed.
    const changes: TaskChanges = {};
    if (values.title !== before.title) changes.title = values.title;
    if (values.description !== (before.description ?? '')) {
      changes.description = values.description === '' ? null : values.description;
    }
    if (values.completed !== before.completed) changes.completed = values.completed;
    if (Object.keys(changes).length === 0) {
      setDialog(null);
      return;
    }
    try {
      if (!(await update(before.id, changes))) return;
      setDialog(null);
      succeed('Changes saved.');
    } catch (error) {
      handleGone(error);
    }
  }

  async function confirmDelete(id: number) {
    try {
      if (!(await remove(id))) return;
      setDialog(null);
      succeed('Task deleted.');
    } catch (error) {
      handleGone(error);
    }
  }

  async function startEdit(id: number) {
    setNotice(null);
    try {
      const task = await fetchOne(id);
      if (task) setDialog({ kind: 'edit', task });
    } catch (error) {
      fail(error);
    }
  }

  async function toggle(task: Task) {
    setNotice(null);
    try {
      await update(task.id, { completed: !task.completed });
    } catch (error) {
      fail(error);
    }
  }

  return (
    <>
      <header className="app-header">
        <div className="container">
          <h1>Task Manager</h1>
          <button type="button" className="button primary" onClick={() => open({ kind: 'create' })} disabled={!ready}>
            New task
          </button>
        </div>
      </header>

      <main className="container">
        <dl className="stats">
          {(
            [
              ['Total tasks', counts.all],
              ['Completed', counts.completed],
              ['Pending', counts.pending],
            ] as const
          ).map(([label, value]) => (
            <div className="stat" key={label}>
              <dt>{label}</dt>
              <dd>{ready ? value : '–'}</dd>
            </div>
          ))}
        </dl>

        {/* Always present, so that screen readers announce new messages. */}
        <div role="status">
          {notice?.kind === 'success' && <p className="alert success">{notice.text}</p>}
        </div>
        {notice?.kind === 'error' && (
          <div className="alert" role="alert">
            <span>{notice.text}</span>
            <button type="button" className="link" onClick={() => setNotice(null)}>
              Dismiss
            </button>
          </div>
        )}

        <section className="panel" aria-labelledby="tasks-heading">
          <div className="panel-header">
            <h2 id="tasks-heading">Tasks</h2>
            <div className="filters" role="group" aria-label="Filter tasks">
              {FILTERS.map(({ value, label }) => (
                <button key={value} type="button" aria-pressed={filter === value} onClick={() => setFilter(value)}>
                  {label}
                  {ready && <span className="count">{counts[value]}</span>}
                </button>
              ))}
            </div>
          </div>

          {loadState === 'loading' && (
            <p className="state" role="status">
              <span className="spinner" aria-hidden="true" />
              Loading tasks…
            </p>
          )}

          {loadState === 'failed' && (
            <div className="state" role="alert">
              <p>
                <strong>Could not load your tasks.</strong>
              </p>
              <p>{loadError}</p>
              <button type="button" className="button primary" onClick={() => void reload()}>
                Try again
              </button>
            </div>
          )}

          {ready && visible.length === 0 && (
            <div className="state">
              <p>{FILTERS.find(({ value }) => value === filter)!.empty}</p>
              {tasks.length === 0 && (
                <button type="button" className="button primary" onClick={() => open({ kind: 'create' })}>
                  Create your first task
                </button>
              )}
            </div>
          )}

          {ready && visible.length > 0 && (
            <ul className="task-list">
              {visible.map((task) => (
                <TaskItem
                  key={task.id}
                  task={task}
                  busy={busy.has(task.id)}
                  onToggle={() => void toggle(task)}
                  onEdit={() => void startEdit(task.id)}
                  onDelete={() => open({ kind: 'delete', task })}
                />
              ))}
            </ul>
          )}
        </section>
      </main>

      {dialog?.kind === 'create' && (
        <TaskForm busy={busy.has('create')} onSubmit={createFrom} onClose={() => setDialog(null)} />
      )}
      {dialog?.kind === 'edit' && (
        <TaskForm
          key={dialog.task.id}
          task={dialog.task}
          busy={busy.has(dialog.task.id)}
          onSubmit={(values) => saveEdit(dialog.task, values)}
          onClose={() => setDialog(null)}
        />
      )}
      {dialog?.kind === 'delete' && (
        <ConfirmDelete
          task={dialog.task}
          busy={busy.has(dialog.task.id)}
          onConfirm={() => confirmDelete(dialog.task.id)}
          onClose={() => setDialog(null)}
        />
      )}
    </>
  );
}
