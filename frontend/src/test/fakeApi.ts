// A stand-in for the server, used only by tests. It follows the HTTP contract.
import { vi } from 'vitest';
import type { Task } from '../api';

export interface Call {
  method: string;
  path: string;
  body: unknown;
}

const time = (n: number) => `2026-12-29T08:00:${String(n).padStart(2, '0')}.000000Z`;

export function json(status: number, body: unknown): Response {
  return new Response(JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json' },
  });
}

export function fakeApi(seed: Partial<Task>[] = []) {
  let clock = 0;
  let nextId = 1;
  const make = (fields: Partial<Task>): Task => {
    const now = time(clock++);
    return {
      id: nextId++,
      title: 'Task',
      description: null,
      completed: false,
      created_at: now,
      updated_at: now,
      ...fields,
    };
  };
  let tasks = seed.map(make);
  const calls: Call[] = [];
  const overrides: (() => Promise<Response>)[] = [];

  async function handle({ method, path, body }: Call): Promise<Response> {
    const notFound = json(404, { error: 'not found' });
    if (path === '/api/tasks') {
      if (method === 'GET') return json(200, tasks);
      const task = make(body as Partial<Task>);
      tasks.push(task);
      return json(201, task);
    }
    const id = Number(path.split('/').pop());
    const task = tasks.find((each) => each.id === id);
    if (!task) return notFound;
    if (method === 'DELETE') {
      tasks = tasks.filter((each) => each.id !== id);
      return new Response(null, { status: 204 });
    }
    if (method === 'PUT') Object.assign(task, body, { updated_at: time(clock++) });
    return json(200, task);
  }

  vi.stubGlobal('fetch', (path: string, init: RequestInit) => {
    const call: Call = {
      method: init.method ?? 'GET',
      path,
      body: init.body ? JSON.parse(init.body as string) : undefined,
    };
    calls.push(call);
    const override = overrides.shift();
    return override ? override() : handle(call);
  });

  return {
    calls,
    /** The calls that change data. */
    writes: () => calls.filter((call) => call.method !== 'GET'),
    /** Answers the next request with this instead. */
    next(response: () => Promise<Response>) {
      overrides.push(response);
    },
    /** Changes the data without a request, as another client would. */
    removeElsewhere(id: number) {
      tasks = tasks.filter((each) => each.id !== id);
    },
  };
}
