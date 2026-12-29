import { useCallback, useEffect, useRef, useState } from 'react';
import * as api from './api';
import type { NewTask, Task, TaskChanges } from './api';

export type LoadState = 'loading' | 'ready' | 'failed';

/** Identifies a running operation: creating, or working on one task. */
export type OperationKey = 'create' | number;

export function useTasks() {
  const [tasks, setTasks] = useState<Task[]>([]);
  const [loadState, setLoadState] = useState<LoadState>('loading');
  const [loadError, setLoadError] = useState('');
  const [busy, setBusy] = useState<ReadonlySet<OperationKey>>(new Set());

  // Refs, because they must be current immediately, before React renders again.
  const running = useRef(new Set<OperationKey>());
  const latestLoad = useRef(0);
  const writes = useRef(0);
  const loaded = useRef(false);

  const load = useCallback(async () => {
    const attempt = ++latestLoad.current;
    if (!loaded.current) setLoadState('loading');
    try {
      let list: Task[];
      let writesBefore: number;
      do {
        // A list read while a write finished may be out of date, so read it again.
        writesBefore = writes.current;
        list = await api.listTasks();
      } while (writesBefore !== writes.current);
      if (attempt !== latestLoad.current) return;
      loaded.current = true;
      setTasks(list);
      setLoadState('ready');
    } catch (error) {
      if (attempt !== latestLoad.current) return;
      // Keep showing a list that loaded earlier.
      if (loaded.current) return;
      setLoadError(api.messageFor(error));
      setLoadState('failed');
    }
  }, []);

  useEffect(() => {
    void load();
  }, [load]);

  /** Runs one operation per key at a time. Returns `undefined` if one was already running. */
  const run = useCallback(
    async <T,>(key: OperationKey, operation: () => Promise<T>): Promise<T | undefined> => {
      if (running.current.has(key)) return undefined;
      running.current.add(key);
      setBusy(new Set(running.current));
      try {
        return await operation();
      } finally {
        running.current.delete(key);
        setBusy(new Set(running.current));
      }
    },
    [],
  );

  /** After any failed write, re-read the list: the task may be gone, or the write may have happened. */
  const write = useCallback(
    async <T,>(operation: () => Promise<T>): Promise<T> => {
      try {
        const result = await operation();
        writes.current += 1;
        return result;
      } catch (error) {
        void load();
        throw error;
      }
    },
    [load],
  );

  const replace = (task: Task) =>
    setTasks((current) => current.map((each) => (each.id === task.id ? task : each)));

  const create = (input: NewTask) =>
    run('create', async () => {
      const task = await write(() => api.createTask(input));
      setTasks((current) => [...current.filter((each) => each.id !== task.id), task]);
      return task;
    });

  const update = (id: number, changes: TaskChanges) =>
    run(id, async () => {
      const task = await write(() => api.updateTask(id, changes));
      replace(task);
      return task;
    });

  const remove = (id: number) =>
    run(id, async () => {
      await write(() => api.deleteTask(id));
      setTasks((current) => current.filter((each) => each.id !== id));
      return true;
    });

  /** Reads one task's current values, for editing. */
  const fetchOne = (id: number) =>
    run(id, async () => {
      try {
        const task = await api.getTask(id);
        replace(task);
        return task;
      } catch (error) {
        void load();
        throw error;
      }
    });

  return { tasks, loadState, loadError, busy, reload: load, create, update, remove, fetchOne };
}
