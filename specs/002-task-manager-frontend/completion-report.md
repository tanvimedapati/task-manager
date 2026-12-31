# Completion Report: Task Manager Frontend

**Date**: 2026-12-29 | **Branch**: `feature/002-task-manager-frontend` | **Spec**: [spec.md](./spec.md)

All 15 tasks are complete. The maintainer checked the dashboard in a browser (T014).
**SC-004, no horizontal scrolling at 360 px, is still unverified**, as are the items listed as
not manually tested under [Browser verification](#browser-verification).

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
| `npm test` | 40 passed, 0 failed (jsdom, fake server); rerun after the browser check |
| `npm run build` | Passed; 229.55 kB JavaScript (71.94 kB gzip), 5.33 kB CSS |
| `npm audit` | 0 vulnerabilities |
| Lint | No linter configured |
| Manual browser check | Passed for the items under Browser verification |
| `cargo test` | 76 passed, 0 failed |
| Live, through the Vite proxy, with curl | List, create, read, update, clear description, rejected blank title, delete, 404 and backend-down 502 behaved as expected |

The live check used a separate backend on port 3001 with a throwaway database. It exercised the
proxy and API, not the user interface. `tasks.db` was not changed.

A self-review after the first passing test run led to four fixes: a saving dialog could be
closed by a second Escape; busy row controls dropped keyboard focus; dialogs did not return
focus; a 404 from something other than the API was reported as a deleted task.

## Browser verification

Performed manually by the maintainer on 2026-12-29 and recorded here from their report; the
browser and version were not stated. Widths: desktop, and an emulated iPhone 16 Pro Max viewport
(440 px wide), not a physical phone.

Confirmed: the dashboard loads and shows persisted backend data; creating, editing, completion
toggling (with statistics updating), deleting and filtering work; desktop and mobile layouts
render correctly.

### Quickstart steps: manual and automated coverage

Automated tests run in jsdom against a fake server. They check behaviour, not appearance or
layout.

| [Quickstart](./quickstart.md) step | Manually verified | Not reported as manually tested | Automated tests |
|------|------------------|---------------------------------|-----------------|
| 1. Counts and list | Persisted data is shown | Comparison with `curl` output | Counts and list from the fake server |
| 2. Create | Creating works | Blank-title message | Creating, counts, validation |
| 3. Complete and filter | Toggling, statistics and filters work | Reopening was not reported separately | Completing and counts. **Not covered:** reopening, or listing completed tasks under the Completed filter |
| 4. Edit | Editing works | Clearing the description | Changed fields only, clearing with `null` |
| 5. Delete | Deleting removes the task | Cancelling the confirmation | Cancel, confirm, failures |
| 6. Backend stopped | No | Error state and **Try again** | Simulated 502, then retry |
| 7. 360 px width | No (440 px was checked) | Sideways scrolling at 360 px | None |

Also not reported as manually tested: the loading and empty states, other error messages,
keyboard use, and dialog focus and Escape behaviour. Loading, empty and error handling and
repeated or forced-close actions have automated tests; real browser focus and Escape behaviour do
not.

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

- The 360 px check (SC-004), and the error and empty states in a browser.
- The defaults in the specification and the constitution deviation.
- The implementation is committed locally; nothing has been pushed.
