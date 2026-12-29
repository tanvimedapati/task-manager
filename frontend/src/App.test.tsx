import { fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { StrictMode } from 'react';
import { describe, expect, it } from 'vitest';
import App from './App';
import type { Task } from './api';
import { fakeApi, json } from './test/fakeApi';

const sample: Partial<Task>[] = [
  { title: 'Write report', description: 'First draft' },
  { title: 'Book room', completed: true },
  { title: 'Call Sam' },
];

async function start(seed: Partial<Task>[] = sample) {
  const server = fakeApi(seed);
  const user = userEvent.setup();
  render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
  await waitFor(() => expect(screen.queryByText('Loading tasks…')).toBeNull());
  return { server, user };
}

const button = (name: string | RegExp) => screen.getByRole<HTMLButtonElement>('button', { name });
const titles = () => screen.queryAllByRole('heading', { level: 3 }).map((each) => each.textContent);
const stats = () => screen.getAllByRole('definition').map((each) => each.textContent);
const titleBox = () => screen.getByRole('textbox', { name: 'Title' });
const descriptionBox = () => screen.getByRole('textbox', { name: /Description/ });

/** A response that the test releases when it chooses. */
function held() {
  let release!: (response: Response) => void;
  const promise = new Promise<Response>((resolve) => (release = resolve));
  return { respond: () => promise, release };
}

describe('dashboard', () => {
  it('lists tasks with details and counts taken from the API', async () => {
    await start();

    expect(screen.getByRole('heading', { level: 1 }).textContent).toBe('Task Manager');
    expect(titles()).toEqual(['Write report', 'Book room', 'Call Sam']);
    expect(screen.getByText('First draft')).toBeTruthy();
    expect(stats()).toEqual(['3', '1', '2']);
    expect(screen.getByRole<HTMLInputElement>('checkbox', { name: 'Completed: Book room' }).checked).toBe(true);
    expect(screen.getAllByText(/^Created/)).toHaveLength(3);
    expect(screen.queryByText(/^Updated/)).toBeNull();
  });

  it('shows a loading state and no invented counts', async () => {
    const server = fakeApi();
    const response = held();
    server.next(response.respond);
    render(<App />);

    expect(screen.getByText('Loading tasks…')).toBeTruthy();
    expect(stats()).toEqual(['–', '–', '–']);
    expect(button('New task').disabled).toBe(true);

    response.release(json(200, []));
    expect(await screen.findByText('No tasks yet.')).toBeTruthy();
    expect(stats()).toEqual(['0', '0', '0']);
    expect(button('Create your first task')).toBeTruthy();
  });

  it('filters by status and explains an empty result', async () => {
    const { user } = await start([{ title: 'Open' }]);

    await user.click(button(/^Completed/));
    expect(screen.getByText('No completed tasks yet.')).toBeTruthy();
    await user.click(button(/^Pending/));
    expect(titles()).toEqual(['Open']);
    await user.click(button(/^All/));
    expect(titles()).toEqual(['Open']);
  });

  it('shows a load error and recovers on retry', async () => {
    const server = fakeApi(sample);
    // StrictMode is not used here, so there is exactly one first request.
    server.next(async () => new Response('', { status: 502 }));
    render(<App />);

    expect((await screen.findByRole('alert')).textContent).toMatch(/server is unavailable/);
    await userEvent.click(button('Try again'));
    expect(await screen.findByText('Write report')).toBeTruthy();
  });

  it('reports an unexpected response instead of rendering it', async () => {
    const server = fakeApi();
    server.next(async () => json(200, [{ id: 1 }]));
    render(<App />);

    expect((await screen.findByRole('alert')).textContent).toMatch(/unexpected response/);
  });
});

describe('creating', () => {
  it('creates a task and updates the counts', async () => {
    const { server, user } = await start();

    await user.click(button('New task'));
    await user.type(titleBox(), 'New one');
    await user.type(descriptionBox(), 'Details');
    await user.click(button('Create task'));

    expect(await screen.findByText('Task created.')).toBeTruthy();
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(titles()).toContain('New one');
    expect(stats()).toEqual(['4', '1', '3']);
    expect(server.writes()).toEqual([
      { method: 'POST', path: '/api/tasks', body: { title: 'New one', description: 'Details' } },
    ]);
  });

  it('omits an empty description', async () => {
    const { server, user } = await start([]);

    await user.click(button('New task'));
    await user.type(titleBox(), 'Only a title{Enter}');

    await screen.findByText('Task created.');
    expect(server.writes()[0]?.body).toEqual({ title: 'Only a title' });
  });

  it('validates before sending', async () => {
    const { server, user } = await start();
    await user.click(button('New task'));

    await user.type(titleBox(), '   ');
    await user.click(button('Create task'));
    expect(screen.getByText('Enter a title.')).toBeTruthy();

    fireEvent.change(titleBox(), { target: { value: 'a'.repeat(201) } });
    fireEvent.change(descriptionBox(), { target: { value: 'b'.repeat(2001) } });
    await user.click(button('Create task'));
    expect(screen.getByText('Use at most 200 characters.')).toBeTruthy();
    expect(screen.getByText('Use at most 2000 characters.')).toBeTruthy();
    expect(server.writes()).toEqual([]);
  });

  it('cannot be submitted twice while saving', async () => {
    const { server, user } = await start([]);
    await user.click(button('New task'));
    await user.type(titleBox(), 'Once');
    const response = held();
    server.next(response.respond);
    const form = titleBox().closest('form')!;

    fireEvent.submit(form);
    fireEvent.submit(form);

    expect(button('Saving…').disabled).toBe(true);
    expect(server.writes()).toHaveLength(1);
    response.release(json(500, { error: 'internal server error' }));
    expect(await screen.findByText(/server had a problem/)).toBeTruthy();
  });

  it('shows a server rejection and keeps the input', async () => {
    const { server, user } = await start();
    await user.click(button('New task'));
    await user.type(titleBox(), 'Keep me');
    server.next(async () => json(400, { error: 'title must not be blank' }));

    await user.click(button('Create task'));

    expect((await screen.findByRole('alert')).textContent).toMatch(/title must not be blank/);
    expect((titleBox() as HTMLInputElement).value).toBe('Keep me');
  });
});

describe('completing', () => {
  it('sends only the new status and updates the counts', async () => {
    const { server, user } = await start();

    await user.click(screen.getByRole('checkbox', { name: 'Completed: Call Sam' }));

    await waitFor(() => expect(stats()).toEqual(['3', '2', '1']));
    expect(server.writes()).toEqual([
      { method: 'PUT', path: '/api/tasks/3', body: { completed: true } },
    ]);
  });

  it('keeps the old status and explains a network failure', async () => {
    const { server, user } = await start();
    server.next(async () => {
      throw new TypeError('offline');
    });

    await user.click(screen.getByRole('checkbox', { name: 'Completed: Call Sam' }));

    expect((await screen.findByRole('alert')).textContent).toMatch(/Cannot reach the server/);
    expect(stats()).toEqual(['3', '1', '2']);
    await user.click(button('Dismiss'));
    expect(screen.queryByRole('alert')).toBeNull();
  });
});

describe('while a request is running', () => {
  it('ignores repeated use of a task control and keeps focus on it', async () => {
    const { server, user } = await start();
    const response = held();
    server.next(response.respond);
    const toggle = screen.getByRole('checkbox', { name: 'Completed: Call Sam' });

    await user.click(toggle);
    await user.click(toggle);
    await user.click(button('Delete: Call Sam'));

    expect(server.writes()).toHaveLength(1);
    expect(screen.queryByRole('dialog')).toBeNull();
    expect(toggle.getAttribute('aria-disabled')).toBe('true');
    response.release(json(500, { error: 'internal server error' }));
    await screen.findByRole('alert');
    expect(toggle.getAttribute('aria-disabled')).toBe('false');
  });

  it('keeps a saving dialog open even if the browser closes it', async () => {
    const { server, user } = await start();
    await user.click(button('Delete: Call Sam'));
    const response = held();
    server.next(response.respond);
    await user.click(button('Delete task'));
    const dialog = screen.getByRole<HTMLDialogElement>('dialog');

    dialog.close();
    fireEvent(dialog, new Event('close'));

    expect(dialog.open).toBe(true);
    response.release(json(500, { error: 'internal server error' }));
    expect(await screen.findByText(/server had a problem/)).toBeTruthy();
  });
});

describe('editing', () => {
  it('reads the current task and sends only changed fields', async () => {
    const { server, user } = await start();

    await user.click(button('Edit: Write report'));
    await screen.findByRole('dialog');
    expect(server.calls.at(-1)).toMatchObject({ method: 'GET', path: '/api/tasks/1' });
    await user.clear(titleBox());
    await user.type(titleBox(), 'Final report');
    await user.click(button('Save changes'));

    expect(await screen.findByText('Changes saved.')).toBeTruthy();
    expect(server.writes()[0]?.body).toEqual({ title: 'Final report' });
    expect(titles()[0]).toBe('Final report');
    expect(screen.getByText('First draft')).toBeTruthy();
    expect(screen.getByText(/^Updated/)).toBeTruthy();
  });

  it('clears an emptied description with null and can change the status', async () => {
    const { server, user } = await start();

    await user.click(button('Edit: Write report'));
    await screen.findByRole('dialog');
    await user.clear(descriptionBox());
    await user.click(screen.getByRole('checkbox', { name: 'Completed' }));
    await user.click(button('Save changes'));

    await screen.findByText('Changes saved.');
    expect(server.writes()[0]?.body).toEqual({ description: null, completed: true });
    expect(screen.queryByText('First draft')).toBeNull();
  });

  it('sends nothing when nothing changed', async () => {
    const { server, user } = await start();

    await user.click(button('Edit: Write report'));
    await screen.findByRole('dialog');
    await user.click(button('Save changes'));

    expect(screen.queryByRole('dialog')).toBeNull();
    expect(server.writes()).toEqual([]);
  });

  it('reports a task deleted elsewhere and refreshes the list', async () => {
    const { server, user } = await start();
    await user.click(button('Edit: Write report'));
    await screen.findByRole('dialog');
    await user.type(titleBox(), '!');
    server.removeElsewhere(1);

    await user.click(button('Save changes'));

    expect((await screen.findByRole('alert')).textContent).toMatch(/no longer exists/);
    expect(screen.queryByRole('dialog')).toBeNull();
    await waitFor(() => expect(titles()).toEqual(['Book room', 'Call Sam']));
  });

  it('does not open a form for a task that is already gone', async () => {
    const { server, user } = await start();
    server.removeElsewhere(1);

    await user.click(button('Edit: Write report'));

    expect((await screen.findByRole('alert')).textContent).toMatch(/no longer exists/);
    expect(screen.queryByRole('dialog')).toBeNull();
    await waitFor(() => expect(titles()).toEqual(['Book room', 'Call Sam']));
  });
});

describe('deleting', () => {
  it('asks first and does nothing when cancelled', async () => {
    const { server, user } = await start();

    await user.click(button('Delete: Book room'));
    expect(within(screen.getByRole('dialog')).getByText(/permanently deleted/)).toBeTruthy();
    await user.click(button('Cancel'));

    expect(screen.queryByRole('dialog')).toBeNull();
    expect(server.writes()).toEqual([]);
    expect(titles()).toHaveLength(3);
  });

  it('removes the task after confirmation', async () => {
    const { server, user } = await start();

    await user.click(button('Delete: Book room'));
    await user.click(button('Delete task'));

    expect(await screen.findByText('Task deleted.')).toBeTruthy();
    expect(titles()).toEqual(['Write report', 'Call Sam']);
    expect(stats()).toEqual(['2', '0', '2']);
    expect(server.writes()).toEqual([{ method: 'DELETE', path: '/api/tasks/2', body: undefined }]);
  });

  it('keeps the dialog open to retry after a server error', async () => {
    const { server, user } = await start();
    await user.click(button('Delete: Book room'));
    server.next(async () => json(500, { error: 'internal server error' }));

    await user.click(button('Delete task'));

    expect((await screen.findByRole('alert')).textContent).toMatch(/server had a problem/);
    await user.click(button('Delete task'));
    expect(await screen.findByText('Task deleted.')).toBeTruthy();
  });

  it('reports a task that was already deleted', async () => {
    const { server, user } = await start();
    await user.click(button('Delete: Book room'));
    server.removeElsewhere(2);

    await user.click(button('Delete task'));

    expect((await screen.findByRole('alert')).textContent).toMatch(/no longer exists/);
    await waitFor(() => expect(titles()).toEqual(['Write report', 'Call Sam']));
  });
});
