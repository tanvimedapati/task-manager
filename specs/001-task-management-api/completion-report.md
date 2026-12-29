# Completion Report: Task Management API (T033)

**Date**: 2026-12-29
**Branch**: `feature/001-task-management-api`
**Result**: all five operations are implemented, and the checks and restart verification below
passed, as did the follow-up Rust 1.94 and dependency audit checks. The audit reported no known
vulnerabilities and one unmaintained-dependency warning (`chrono`). The limitations and review
items at the end still apply.

## Implemented

- `POST /tasks`, `GET /tasks`, `GET /tasks/{id}`, `PUT /tasks/{id}` (partial update) and
  `DELETE /tasks/{id}`.
- Request validation, one JSON error structure, and 400, 404, 405, 413 and 500 responses.
- SQLite storage with migrations applied at startup.
- `README.md`.

## Files

| Commit | Content |
|--------|---------|
| `b6c2dd0` | Build files, migration, source, API tests and spec documents (create, list, retrieve, update) |
| `903d0af` | Delete operation and its tests |
| `cd7b5c6` | Persistence tests, T033 restart requirement |

Added or changed after `cd7b5c6`: `README.md`, this report, `tasks.md` (T031 to T033) and
`spec.md` (its approval record now includes the `HEAD` behaviour; no requirement changed). The
HTTP contract, `Cargo.toml` and `Cargo.lock` have not changed since `b6c2dd0`.

## Checks (T032)

Toolchain: rustc and cargo 1.101.0.

| Command | Result |
|---------|--------|
| `cargo fmt --check` | clean |
| `cargo clippy --all-targets -- -D warnings` | clean |
| `cargo check` | passed |
| `cargo build` | passed |
| `cargo test` | 76 passed, 0 failed, none ignored |

The 76 tests are 29 library, 3 program, 41 API and 3 persistence tests.

## Follow-up verification

Run on 2026-12-29 against commit `0528592`, after the checks above. No source file, `Cargo.toml`
or `Cargo.lock` was changed.

### Rust 1.94 compatibility

`Cargo.toml` declares `rust-version = "1.94"`. Verified on x86_64 Linux
(`x86_64-unknown-linux-gnu`) with a toolchain installed in its own temporary rustup home, using a
separate build directory. The default toolchain was not changed.

- `rustc 1.94.0 (4a4ef493e 2026-03-02)`
- `cargo 1.94.0 (85eff7c80 2026-01-15)`

| Command | Result |
|---------|--------|
| `cargo check --locked` | passed |
| `cargo build --locked` | passed |
| `cargo test --locked` | 76 passed, 0 failed |

### Dependency security audit

`cargo-audit` 0.23.0, installed in a temporary directory, checked the 187 entries in `Cargo.lock`
against 1,701 RustSec advisories (database commit `a55cc7fef`). It exited with status 0.

| Category | Count |
|----------|-------|
| Known vulnerabilities | 0 |
| Unsound, notice or yanked warnings | 0 |
| Unmaintained-dependency warnings | 1 |

The warning:

| Field | Detail |
|-------|--------|
| Advisory | [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543), dated 2026-09-14 |
| Crate | `chrono` 0.4.46 |
| Dependency type | Direct; no other package in the project depends on it |
| Severity | None assigned: informational, no CVSS score |
| Fixed version | None; all versions are listed |
| Suggested replacements | `jiff`, `time` |

This is **not a known vulnerability**. It says the crate is no longer maintained, so future
defects, including security defects, may not be fixed.

**Decision (maintainer):** keep `chrono` for this demonstration project. No replacement was made.
Re-run `cargo audit` periodically, and reconsider if a vulnerability is reported or the project
moves beyond demonstration use. A replacement would add a dependency and must keep the API's
timestamp format unchanged.

The result reflects the advisories published when it was run. It is not a source review,
including of the bundled SQLite C code.

## Real process restart

Run against `target/debug/task-manager` from the build above, in a new empty directory outside
the repository. `/proc/<pid>/exe` confirmed that each process ran that binary. The local
`tasks.db` was not used.

### Procedure

```sh
DATABASE_URL=sqlite:restart.db BIND_ADDR=127.0.0.1:3931 <repo>/target/debug/task-manager &
curl -X POST http://127.0.0.1:3931/tasks -H 'Content-Type: application/json' \
  -d '{"title":"Survive a restart ✅","description":"line 1\nline 2"}'
sleep 1
curl -X PUT http://127.0.0.1:3931/tasks/1 -H 'Content-Type: application/json' -d '{"completed":true}'
curl http://127.0.0.1:3931/tasks/1 -o before.json
kill -TERM <pid>; wait <pid>
# Inspect restart.db read-only while no server is running, then start a new process.
DATABASE_URL=sqlite:restart.db BIND_ADDR=127.0.0.1:3931 <repo>/target/debug/task-manager &
curl http://127.0.0.1:3931/tasks/1 -o after.json
cmp before.json after.json
```

### Results

| Step | Result |
|------|--------|
| First start, database file absent | File created, `listening on http://127.0.0.1:3931` |
| Create, then update | 201, then 200 |
| `SIGTERM` to the first process (PID 474975) | Exit status 143 (ended by the signal); port then refused connections |
| Database with no server running | `PRAGMA integrity_check`: `ok`; task row present; one migration, successful |
| Start of a new process (PID 474999) | Listening, no errors logged |
| `GET /tasks/1` | 200, byte-identical to the response before the restart |
| Migration record and rows after second start | Unchanged, including the migration's install time and checksum |

Value returned both before and after:

```json
{"id":1,"title":"Survive a restart ✅","description":"line 1\nline 2","completed":true,"created_at":"2026-12-29T13:38:08.850855Z","updated_at":"2026-12-29T13:38:09.898721Z"}
```

`id`, `title`, `description`, `completed`, `created_at` and `updated_at` were each preserved.
`updated_at` differed from `created_at`, so the two timestamps were checked independently.

## Quickstart

| Step | Result |
|------|--------|
| Create, list | 201, 200 |
| `PUT` `completed`, then `PUT` `description: null` | 200 with other fields kept, then 200 with description cleared |
| Blank title, `GET /tasks/999` | 400, 404 |
| Stop with `SIGINT` (Ctrl+C), restart, `GET /tasks/1` | 200, identical to the last response |
| `DELETE /tasks/1`, restart, `GET /tasks/1` | 204, then 404 |

Differences from `quickstart.md` as written: port 3932 (3000 was held by an older server), the
database in the temporary directory, the built binary instead of `cargo run`, and `SIGINT` sent
with `kill`.

Separately, the README's `cargo run` was started on a dedicated database and port; it listened
and accepted a create request (201).

## Constitution review (v1.0.0)

| Principle or rule | Assessment |
|-------------------|------------|
| I. Requirements first | Behaviour traces to the spec and contract. No excluded feature was added; graceful shutdown was declined by the maintainer |
| II. Simplicity | Small modules; dependencies are those approved in T003 |
| III. Safe Rust | Errors use `Result`; no `unwrap`, `expect`, `panic!` or `unsafe` outside tests; queries are fixed strings with bound values |
| IV. REST contract | Requests with input are validated. `PUT` for partial update is the approved deviation recorded in the spec |
| V. Verified behaviour | Success, failure, invalid input, missing ID and status codes are tested; results above were run |
| Secrets | None hardcoded; a pattern search before the first commit found none (not a full audit) |
| Approvals | Toolchain and dependencies were approved; nothing was pushed or deployed |

## Not executed

- Rust 1.94 on platforms other than x86_64 Linux.
- A disk-full commit failure. Failed commits were tested with a blocking reader instead.
- Abrupt termination (`SIGKILL`, power loss) or a restart during a write. The restart check
  covers data committed before the process was stopped.
- Ctrl+C typed in a terminal.

## Known limitations

- No authentication (excluded by the spec).
- No graceful shutdown: stopping the server drops requests in progress (maintainer decision).
- Bursts of concurrent writes can occasionally return 500 `database is locked` (accepted in code
  review).
- The error for `"title": null` or `"completed": null` may not name the field.
- A title made only of NUL characters is accepted.
- No test detects a change to the list's ID tie-break order.
- A very long URI gets an empty 414 response, not the JSON error structure.
- `chrono` is listed as unmaintained (RUSTSEC-2026-0543). This is a maintenance concern, not a
  known vulnerability.

## For human review

- Before wider use, re-run `cargo audit` and reconsider the `chrono` decision.
- An older server (PID 457415, port 3000) was still running from a previous build.
