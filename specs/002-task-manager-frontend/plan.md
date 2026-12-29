# Implementation Plan: Task Manager Frontend

**Branch**: `feature/002-task-manager-frontend` | **Date**: 2026-12-29 |
**Spec**: [spec.md](./spec.md)

## Summary

A single-page React and TypeScript dashboard in `frontend/`, using the Feature 001 API through the
Vite development proxy. No backend change.

## Technical Context

- **Language**: TypeScript (strict). **Runtime for tools**: Node 22.22+ or 24.15+.
- **Runtime dependencies**: `react`, `react-dom`.
- **Development dependencies**: `vite`, `@vitejs/plugin-react`, `typescript`, `vitest`, `jsdom`,
  `@testing-library/react`, `@testing-library/dom`, `@testing-library/user-event`, and type
  packages for Node, React and React DOM.
- **Storage**: none in the browser; the API is the source of truth.

## Constitution Check

| Principle or rule | Assessment |
|-------------------|------------|
| Stack and scope: "Rust, Axum, ..."; "an API to create, retrieve, update, and delete tasks" | **Deviation.** A React frontend is outside both lines. Justification: the maintainer requested Feature 002 with this stack and said not to rewrite the constitution. A later amendment would remove the gap |
| I. Requirements first | Spec written first; defaults listed |
| II. Simplicity | Two runtime dependencies; no router, state or UI library |
| III. Safe Rust | No Rust change |
| IV. REST contract | Client follows the HTTP contract; validation in the browser adds to, and never replaces, the server's |
| V. Verified behaviour | Component and client tests, type check, build, backend tests, live check through the proxy |
| Approval: dependencies, installs | Frontend packages follow from the requested stack; the Node install was approved separately |

## Project Structure

```text
frontend/
├── index.html
├── vite.config.ts          # dev server, /api proxy, test settings
├── src/
│   ├── main.tsx
│   ├── App.tsx             # page layout, filters, which dialog is open
│   ├── api.ts              # fetch client, response checks, error messages
│   ├── useTasks.ts         # task list state and operations
│   ├── validation.ts       # the API's input rules
│   ├── components/         # TaskItem, TaskForm, ConfirmDelete, Modal
│   ├── styles.css
│   └── test/               # fake API and setup, used only by tests
└── README.md
```

## Design

- **Data flow**: `api.ts` is the only code that calls `fetch`. It returns checked `Task` values or
  throws an `ApiError` with a user-facing message. `useTasks` applies results to the list.
- **Failed writes**: the list is re-read after any failed write, covering a task deleted elsewhere
  and a write whose outcome is unknown.
- **Stale reads**: a list response is discarded and re-requested if a write finished while it was
  in flight.
- **Duplicates**: each operation is keyed (`create`, or the task ID) and ignored while one with
  the same key is running; its controls are disabled.
- **Proxy**: `/api/tasks` becomes `/tasks` on `http://127.0.0.1:3000`. Development only.

See [contracts/api-usage.md](./contracts/api-usage.md) and [data-model.md](./data-model.md).
