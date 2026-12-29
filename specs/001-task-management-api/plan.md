# Implementation Plan: Task Management API

**Branch**: `001-task-management-api` (feature ID) | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

A single-process REST service over one SQLite table, with five operations on tasks. Axum handles
HTTP, SQLx handles persistence with embedded migrations, and validation lives in the request
models. There are no service or repository traits: handlers call plain database functions.

Details: [research.md](./research.md), [data-model.md](./data-model.md),
[contracts/http-api.md](./contracts/http-api.md), [quickstart.md](./quickstart.md).

## Technical Context

**Language/Version**: Rust, edition 2024, toolchain 1.94 or later (required by SQLx 0.9).
Version 1.101.0 installed 2026-12-29.

**Primary Dependencies** (versions checked on crates.io, 2026-12-29):

| Crate | Version and features | Justification |
|-------|----------------------|---------------|
| `axum` | 0.8 | Routing and HTTP; required stack |
| `tokio` | 1: `rt-multi-thread`, `macros`, `net` | Async runtime; required stack |
| `sqlx` | 0.9, no defaults: `runtime-tokio`, `sqlite`, `migrate`, `macros` | SQLite access and migrations; `sqlite` bundles the library |
| `serde` | 1: `derive` | Request and response types; required stack |
| `serde_json` | 1 | JSON parsing with control over error status |
| `chrono` | 0.4, no defaults: `clock`, `std` | Current UTC time and RFC 3339 formatting |
| `tower` (dev) | 0.5: `util` | Drive the router in tests without a socket |
| `tempfile` (dev) | 3 | Isolated database file per test |

Deliberately omitted: `uuid` (integer IDs suffice), `thiserror`/`anyhow` (one small error enum),
`validator` (four rules), `serde_with` (one short helper), `tracing` (`eprintln!` for 500 causes),
`reqwest` and `http-body-util` (`axum::body::to_bytes` reads test responses).

**Storage**: SQLite file, default `tasks.db`

**Testing**: `cargo test`: unit tests beside the code, integration tests in `tests/`

**Target Platform**: Linux, local execution

**Project Type**: web service

**Performance Goals**: none beyond demonstration use (spec assumption)

**Constraints**: no authentication, so the server binds to `127.0.0.1` by default

**Scale/Scope**: single user, one table, five endpoints

## Constitution Check

| Principle | Before research | After design |
|-----------|-----------------|--------------|
| I. Requirements first | Pass | Pass: see Decision Status |
| II. Simplicity | Pass | Pass: one crate, no traits or layers beyond need |
| III. Safe, idiomatic Rust | Pass | Pass: `Result`, one error type, bound parameters only |
| IV. Validated REST contract | Justified deviation | Approved 2026-12-29 (see Complexity Tracking) |
| V. Verified behavior | Pass | Pass as planned; tests not yet written |
| Approval gates | Pending | Toolchain and dependencies approved 2026-12-29 |

## Project Structure

### Documentation (this feature)

```text
specs/001-task-management-api/
├── spec.md
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/http-api.md
├── checklists/requirements.md
└── tasks.md              # later, from /speckit-tasks
```

### Source Code (repository root, all new)

```text
Cargo.toml
Cargo.lock                # committed: this is an application
build.rs                  # rebuild when migrations change
migrations/
└── 0001_create_tasks.sql
src/
├── main.rs               # read config, open database, serve
├── lib.rs                # build the router (shared with tests)
├── routes.rs             # handlers, JSON body and ID extractors
├── models.rs             # Task, request types, validation
├── db.rs                 # pool setup, migrations, queries
└── error.rs              # ApiError and response mapping
tests/
├── api.rs                # acceptance scenarios and errors
└── persistence.rs        # restart behavior
```

**Structure Decision**: one crate with a library and a thin binary, so tests use the real router.

## Architecture

Request flow: router, then extractor (content type, JSON object, types, unknown fields), then
validation, then one SQL statement, then response.

### Database connections and persistence

- `DATABASE_URL` (default `sqlite:tasks.db`) and `BIND_ADDR` (default `127.0.0.1:3000`).
- `SqliteConnectOptions` with `create_if_missing(true)`; pool of at most 5 connections.
- SQLite's default rollback journal and full synchronous mode are kept for durability. SQLx's
  default busy timeout covers brief write contention.
- Migrations are embedded with `sqlx::migrate!()` and run at startup, before the server listens.
  A connection or migration failure stops startup with a non-zero exit.
- `DATABASE_URL` must open a database file (FR-016). Empty values (including `sqlite:`) and
  in-memory forms (`:memory:`, `mode=memory`) give a temporary database, so startup rejects them.
  The check asks SQLite for the opened database's file name, before migrations run, rather than
  re-parsing the URL. No file name means: print an error to stderr, exit non-zero, never listen.
  An unset variable still uses the default. (Code review M1, approved 2026-12-29.)
- A write succeeds only once it is committed (FR-015, FR-016). Outside an explicit transaction,
  SQLite commits when the statement finishes, after `RETURNING` rows are produced. SQLx's
  `fetch_one` and `fetch_optional` stop at the first row and discard a commit error, so a failed
  write looks successful. Every `INSERT` or `UPDATE ... RETURNING` therefore goes through one
  helper in `db.rs` that reads the statement to completion (`fetch_all`) and returns the commit
  error, which becomes a 500. `DELETE` uses `execute`, which also runs to completion. (Code review
  H1, approved 2026-12-29.)
- `*.db` is already ignored by git.

### Partial update and null handling

Each request field distinguishes "omitted" from "null":

| Field | Omitted | `null` | Value |
|-------|---------|--------|-------|
| `title` | keep | 400 | validate, replace |
| `description` | keep | clear | validate, replace |
| `completed` | keep | 400 | replace |

`description` deserializes as `Option<Option<String>>`. `title` and `completed` use a helper that
rejects `null` instead of treating it as omitted. The update is a single `UPDATE ... RETURNING`
statement, so there is no read-then-write race. No matching row means 404.

### Timestamps

Stored as integer microseconds since the Unix epoch (UTC), returned as RFC 3339 with microseconds,
for example `2026-12-29T08:15:30.123456Z`. Create writes one clock reading to both columns. Update
writes `MAX(now, updated_at + 1)`, so `updated_at` always advances, even on same-value updates or
if the clock steps back. `created_at` is never in an update's `SET` list.

### Validation and errors

- Body must be `application/json` and a JSON object. The object check matters because Serde would
  otherwise accept a JSON array as a struct.
- `deny_unknown_fields` rejects unknown and system-managed fields.
- Duplicate keys get no custom handling. Serde-derived types deserialized by `serde_json` reject
  a repeated field, which maps to 400 like other invalid bodies.
- `title`: present on create, not blank after trimming, at most 200 characters, stored as sent.
- `description`: at most 2,000 characters. Characters are Unicode scalar values.
- Update with no fields: 400. ID: digits only, positive, fits a signed 64-bit integer.
- Order for updates: ID format, then body (size, content type, JSON, fields), then existence. An
  invalid request for a nonexistent ID therefore returns the body's 400 or 413, not 404.
- `ApiError` variants map to 400, 404, 405, 413 and 500, all as `{"error": "message"}`.
  A 500 logs its cause to stderr and returns a fixed message.
- Invalid-body messages include the JSON parser's explanation, which can repeat client input. The
  whole `error` string is cut to at most 200 Unicode scalar values. (Code review L1, approved
  2026-12-29.)
- Fallback handlers give unknown routes and unsupported methods the same structure.

## Testing Strategy

**Unit** (`models.rs`, `error.rs`): blank and boundary lengths with multibyte characters,
omitted/null/value deserialization, unknown fields, error-to-status mapping.

**Integration** (`tests/api.rs`, temporary database, `oneshot` requests):

- Every acceptance scenario in User Stories 1 to 3.
- 400 cases: malformed JSON, array body, wrong types, null `title`/`completed`, unknown and
  system fields, duplicate key, empty update, over-length values, bad IDs, wrong content type.
- Rejected requests leave the stored task identical, including `updated_at`.
- 404 for nonexistent and deleted IDs; a deleted ID is not reused.
- List order; 405, 413 and unknown-route structure; 500 (closed pool) leaks no detail.
- 405 is verified on the registered application routes, not only on a test-only route (code
  review L3).
- Tests that start the program wait with a deadline and kill it on expiry, so a startup that
  wrongly succeeds fails the test instead of hanging it (code review L2).
- Failed commits are reproduced by holding a read transaction on a second connection past the busy
  timeout: the write must report an error (500 over HTTP) and leave the data unchanged (code
  review H1).
- `created_at` must lie between clock readings taken before and after the request, in UTC with
  microsecond precision (code review L1).
- `HEAD` matches `GET` in status and headers and has no body (HTTP contract).

**Persistence** (`tests/persistence.rs`): write, close the pool, reopen the same file, compare all
fields; confirm deleted tasks stay absent and migrations rerun safely. A real process restart is
checked manually with [quickstart.md](./quickstart.md).

Gates: `cargo check`, `cargo test`, plus `cargo fmt --check` and `cargo clippy` if available.

## Requirement Traceability

| Requirement | Design | Verified by |
|-------------|--------|-------------|
| FR-001 | `POST /tasks`, create request | US1 1, 2 |
| FR-002 | `ORDER BY created_at, id` | US1 3, 4; order test |
| FR-003 | `GET /tasks/{id}` | US1 5 |
| FR-004 | Single partial `UPDATE` | US2 1, 2 |
| FR-005 | `DELETE`, 204 | US3 1 |
| FR-006 | No row means `NotFound` | US1 9, US2 4, US3 2 |
| FR-007 | Title validation, null rejection | US1 6, US2 3 |
| FR-008 | Custom extractors | US1 7, US2 3, unchanged-data tests |
| FR-009 | `Option<Option<String>>` | US2 5 |
| FR-010 | `AUTOINCREMENT` | ID reuse test |
| FR-011 | Timestamp rules | US1 1, US2 1, same-value test |
| FR-012 | `deny_unknown_fields` | US1 8, US2 6 |
| FR-013 | Character counts | Boundary tests |
| FR-014 | `ApiError`, fallbacks | Error shape tests |
| FR-015 | Internal variant | Closed-pool test |
| FR-016 | SQLite file, migrations | `persistence.rs`, quickstart |

Success criteria: SC-001 by the five routes; SC-002 by `api.rs`; SC-003 by `persistence.rs`;
SC-004 by unchanged-data tests; SC-005 by partial-update tests.

## Technical Assumptions

- `"description": null` on create is accepted and means no description (FR-001). This is a
  create rule of its own: nothing is being cleared.
- Responses always include `description`, as `null` when there is none.
- Blank means empty after Rust's Unicode whitespace trim; zero-width characters do not count.
- One server process uses the database file.
- Request bodies are limited by Axum's 2 MB default.

## Decision Status

See the [spec's Approval Record](./spec.md#approval-record). D1 to D10 were confirmed by the
maintainer on 2026-12-29, along with using the parser's normal behavior for duplicate keys. No
design decisions await confirmation.

Toolchain installation and dependencies were approved on 2026-12-29.

## Complexity Tracking

| Violation | Why Needed | Simpler Alternative Rejected Because |
|-----------|------------|--------------------------------------|
| Principle IV: `PUT` performs partial update | Maintainer's requirement; approved 2026-12-29 | `PATCH` is conventional but contradicts the specified contract |
