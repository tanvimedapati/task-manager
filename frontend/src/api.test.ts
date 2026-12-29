import { describe, expect, it, vi } from 'vitest';
import { createTask, deleteTask, getTask, listTasks, updateTask } from './api';
import { fakeApi, json } from './test/fakeApi';
import { descriptionError, titleError } from './validation';

const reply = (response: Response) => vi.stubGlobal('fetch', async () => response);

describe('api client', () => {
  it('uses the documented method, path and body for each operation', async () => {
    const server = fakeApi();
    const task = await createTask({ title: 'a' });
    await listTasks();
    await getTask(task.id);
    await updateTask(task.id, { description: null });
    await deleteTask(task.id);

    expect(server.calls).toEqual([
      { method: 'POST', path: '/api/tasks', body: { title: 'a' } },
      { method: 'GET', path: '/api/tasks', body: undefined },
      { method: 'GET', path: '/api/tasks/1', body: undefined },
      { method: 'PUT', path: '/api/tasks/1', body: { description: null } },
      { method: 'DELETE', path: '/api/tasks/1', body: undefined },
    ]);
  });

  it.each([
    [400, { error: 'title must not be blank' }, 'invalid', /title must not be blank/],
    [404, { error: 'not found' }, 'not-found', /no longer exists/],
    [413, { error: 'request body too large' }, 'too-large', /too large/],
    [500, { error: 'internal server error' }, 'server', /had a problem/],
    [418, { error: 'teapot' }, 'format', /unexpected/],
  ])('explains a %i response', async (status, body, kind, message) => {
    reply(json(status, body));
    await expect(listTasks()).rejects.toMatchObject({ kind, message: expect.stringMatching(message) });
  });

  it.each([500, 502, 504])('treats a %i without a JSON error as unavailable', async (status) => {
    reply(new Response('', { status }));
    await expect(listTasks()).rejects.toMatchObject({ kind: 'unavailable' });
  });

  it('does not mistake a 404 from something else for a deleted task', async () => {
    reply(new Response('<html>', { status: 404 }));
    await expect(getTask(1)).rejects.toMatchObject({ kind: 'format' });
  });

  it('explains a network failure', async () => {
    vi.stubGlobal('fetch', async () => {
      throw new TypeError('Failed to fetch');
    });
    await expect(listTasks()).rejects.toMatchObject({ kind: 'network' });
  });

  it.each([
    ['not JSON', new Response('<html>', { status: 200 })],
    ['not an array', json(200, { tasks: [] })],
    ['not tasks', json(200, [{ id: '1', title: 'a' }])],
    ['the wrong success status', json(202, [])],
  ])('rejects a response that is %s', async (_name, response) => {
    reply(response);
    await expect(listTasks()).rejects.toMatchObject({ kind: 'format' });
  });
});

describe('input rules', () => {
  it('rejects blank titles by the Unicode White_Space rule', () => {
    for (const blank of ['', '   ', '\u3000\u0085\n']) expect(titleError(blank)).toBeDefined();
    // Not White_Space, so the server accepts it.
    expect(titleError('\uFEFF')).toBeUndefined();
  });

  it('counts characters rather than UTF-16 units', () => {
    expect(titleError('😀'.repeat(200))).toBeUndefined();
    expect(titleError('😀'.repeat(201))).toBeDefined();
    expect(descriptionError('😀'.repeat(2000))).toBeUndefined();
    expect(descriptionError('a'.repeat(2001))).toBeDefined();
  });
});
