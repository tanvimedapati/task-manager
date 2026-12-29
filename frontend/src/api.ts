// The only code that talks to the server. See specs/002-task-manager-frontend/contracts/api-usage.md.

export interface Task {
  id: number;
  title: string;
  description: string | null;
  completed: boolean;
  created_at: string;
  updated_at: string;
}

export interface NewTask {
  title: string;
  description?: string;
}

/** A partial update. Omitted fields are kept; a `null` description clears it. */
export interface TaskChanges {
  title?: string;
  description?: string | null;
  completed?: boolean;
}

export type ApiErrorKind =
  | 'network'
  | 'unavailable'
  | 'invalid'
  | 'not-found'
  | 'too-large'
  | 'server'
  | 'format';

export class ApiError extends Error {
  constructor(
    readonly kind: ApiErrorKind,
    message: string,
  ) {
    super(message);
    this.name = 'ApiError';
  }
}

const TIMEOUT_MS = 15_000;

const UNEXPECTED = 'The server sent an unexpected response.';

export async function listTasks(): Promise<Task[]> {
  const body = await request('GET', '/tasks', 200);
  if (!Array.isArray(body) || !body.every(isTask)) throw new ApiError('format', UNEXPECTED);
  return body;
}

export async function getTask(id: number): Promise<Task> {
  return asTask(await request('GET', `/tasks/${id}`, 200));
}

export async function createTask(task: NewTask): Promise<Task> {
  return asTask(await request('POST', '/tasks', 201, task));
}

export async function updateTask(id: number, changes: TaskChanges): Promise<Task> {
  return asTask(await request('PUT', `/tasks/${id}`, 200, changes));
}

export async function deleteTask(id: number): Promise<void> {
  await request('DELETE', `/tasks/${id}`, 204);
}

async function request(
  method: string,
  path: string,
  expected: number,
  body?: NewTask | TaskChanges,
): Promise<unknown> {
  let response: Response;
  let text: string;
  try {
    response = await fetch(`/api${path}`, {
      method,
      headers: body ? { 'Content-Type': 'application/json' } : undefined,
      body: body ? JSON.stringify(body) : undefined,
      signal: AbortSignal.timeout(TIMEOUT_MS),
    });
    text = await response.text();
  } catch {
    throw new ApiError(
      'network',
      'Cannot reach the server. Check your connection and that the backend is running.',
    );
  }

  if (!response.ok) throw errorFor(response.status, text);
  if (response.status !== expected) throw new ApiError('format', UNEXPECTED);
  if (expected === 204) return undefined;
  const parsed = parseJson(text);
  if (parsed === undefined) throw new ApiError('format', UNEXPECTED);
  return parsed;
}

function errorFor(status: number, text: string): ApiError {
  const body = parseJson(text);
  const detail = isRecord(body) && typeof body.error === 'string' ? body.error : undefined;

  // The backend always sends JSON errors, so a bare 5xx comes from the proxy in front of it.
  if (status >= 500 && detail === undefined) {
    return new ApiError('unavailable', 'The server is unavailable. Check that the backend is running.');
  }
  if (status >= 500) return new ApiError('server', 'The server had a problem. Please try again.');
  if (status === 404 && detail !== undefined) return new ApiError('not-found', 'This task no longer exists.');
  if (status === 413) return new ApiError('too-large', 'The task is too large to save.');
  if (status === 400 && detail !== undefined) {
    return new ApiError('invalid', `The server rejected the request: ${detail}`);
  }
  return new ApiError('format', UNEXPECTED);
}

function parseJson(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

function isTask(value: unknown): value is Task {
  const isTime = (time: unknown) => typeof time === 'string' && !Number.isNaN(Date.parse(time));
  return (
    isRecord(value) &&
    Number.isSafeInteger(value.id) &&
    typeof value.title === 'string' &&
    (value.description === null || typeof value.description === 'string') &&
    typeof value.completed === 'boolean' &&
    isTime(value.created_at) &&
    isTime(value.updated_at)
  );
}

function asTask(value: unknown): Task {
  if (!isTask(value)) throw new ApiError('format', UNEXPECTED);
  return value;
}

/** A message that is safe to show for anything thrown by the functions above. */
export function messageFor(error: unknown): string {
  return error instanceof ApiError ? error.message : 'Something went wrong. Please try again.';
}
