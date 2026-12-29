# Completion Report: Task Manager Frontend

**Date**: 2026-12-29 | **Branch**: `feature/002-task-manager-frontend` | **Spec**: [spec.md](./spec.md)

14 of 15 tasks are complete. **T014, the check in a real browser, has not been done**: the
development machine has no browser. Layout, colours, spacing, the 360 px width (SC-004) and
real dialog and focus behaviour are unverified.

## Implemented

Dashboard with total, completed and pending counts; All, Pending and Completed filters; create,
edit, complete and delete (with confirmation); loading, empty and error states; browser
validation matching the API; duplicate-submission protection; responsive styles; a `/api`
development proxy.

## Files

- Added: `frontend/`, `specs/002-task-manager-frontend/`
- Changed: `README.md`; `.specify/feature.json` (ignored by Git) now points to this feature
- Feature 001: no source, test, contract or dependency file changed

## Verification

| Check | Result |
|-------|--------|
| `npm run typecheck` | Passed |
| `npm test` | 40 passed, 0 failed (jsdom, fake server) |
| `npm run build` | Passed; 229.55 kB JavaScript (71.94 kB gzip), 5.33 kB CSS |
| `npm audit` | 0 vulnerabilities |
| Lint | No linter configured |
| `cargo test` | 76 passed, 0 failed |
| Live, through the Vite proxy, with curl | List, create, read, update, clear description, rejected blank title, delete, 404 and backend-down 502 behaved as expected |

The live check used a separate backend on port 3001 with a throwaway database. It exercised the
proxy and API, not the user interface. `tasks.db` was not changed.

A self-review after the first passing test run led to four fixes: a saving dialog could be
closed by a second Escape; busy row controls dropped keyboard focus; dialogs did not return
focus; a 404 from something other than the API was reported as a deleted task.

## Tools and dependencies

Node 24.24.0 was installed in `~/.local/node-24` with the maintainer's approval (checksum
verified, system Node unchanged). Versions are locked in `frontend/package-lock.json`.

## Constitution review

The constitution names a Rust stack and an API-only scope. This frontend deviates from both at
the maintainer's request; see [plan.md](./plan.md#constitution-check). An amendment is
recommended.

## Known limitations

- Development proxy only; no production hosting.
- The dev server listens on all interfaces and there is no authentication.
- Changes made elsewhere appear only after reload or after a failed operation.
- Concurrent edits: the last save wins.
- If creating times out after the server saved, the list is re-read, but submitting the form
  again would create a second task.
- Deleting a task leaves keyboard focus at the top of the page.

## For human review

- The visual check (quickstart steps 1 to 7).
- The defaults in the specification and the constitution deviation.
- Committed locally on this branch; nothing has been pushed.
