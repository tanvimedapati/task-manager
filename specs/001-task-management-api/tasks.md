---
description: "Task list for the Task Management API"
---

# Tasks: Task Management API

**Sources of truth**: [spec.md](./spec.md), [constitution](../../.specify/memory/constitution.md),
[plan.md](./plan.md), [research.md](./research.md), [data-model.md](./data-model.md),
[contracts/http-api.md](./contracts/http-api.md). Validation guide: [quickstart.md](./quickstart.md).

**Format**: `[ID] [P?] [Story?] Description with file path (requirements)`. `[P]` means it can run
alongside the other `[P]` tasks in its group. Paths are relative to the repository root.

**Tests**: required by constitution Principle V. Write each story's tests first and see them fail.

## Before You Start: Decision Status

D1 to D10 in the [spec's Approval Record](./spec.md#approval-record) are confirmed. T002 and
T003 were approved on 2026-12-29.

## Setup Status

Rust 1.101.0 (with rustfmt and clippy) and the plan.md dependencies were installed with the
maintainer's approval on 2026-12-29. A C compiler (GCC 13.3) was already present.

## Phase 1: Setup

- [x] T001 Check for `cargo`, `rustc`, `cc` and `curl`, and report what is missing against the prerequisites in `specs/001-task-management-api/quickstart.md` (no changes)
- [x] T002 After approval, install the Rust toolchain (1.94 or later, with rustfmt and clippy), plus a C compiler only if separately approved; confirm `cargo --version` and `rustc --version` meet `specs/001-task-management-api/plan.md`
- [x] T003 After approval of the plan.md dependency table, create `Cargo.toml` (edition 2024, package `task-manager`, exact features)
- [x] T004 Create `src/lib.rs` declaring modules `db`, `error`, `models` and `routes`, empty files for each in `src/`, and a minimal `src/main.rs`; keep the generated `Cargo.lock`
- [X] T005 [P] Create `build.rs` that reruns the build when `migrations/` changes (FR-016)

**Verify Phase 1**: `cargo --version` reports 1.94 or later; `cargo check` succeeds.

## Phase 2: Foundational (blocks all user stories)

- [X] T006 [P] Create `migrations/0001_create_tasks.sql` from the schema in `specs/001-task-management-api/data-model.md` (FR-010, FR-016)
- [X] T007 [P] Implement `ApiError`, its JSON responses per `contracts/http-api.md`, stderr logging of 500 causes and unit tests for each status, in `src/error.rs` (FR-014, FR-015)
- [X] T008 [P] Define the `Task` response type with RFC 3339 microsecond timestamps in `src/models.rs`, per data-model.md `Task.id`, `Task.title`, `Task.description`, `Task.completed`, `Task.created_at`, `Task.updated_at` (FR-011)
- [X] T009 Implement pool setup in `src/db.rs`: connect options, `create_if_missing`, at most 5 connections, embedded migrations (FR-016)
- [X] T010 Implement the JSON body extractor (content type, JSON object only, 400 or 413) in `src/routes.rs` (FR-008)
- [X] T011 Implement the ID extractor (digits only, positive, 64-bit; data-model.md `Task.id`) with unit tests in `src/routes.rs` (FR-008)
- [X] T012 Build the router with shared pool state and unknown-route and unsupported-method fallbacks in `src/lib.rs` (FR-014)
- [X] T013 Implement configuration, startup, serving and non-zero exit on failure in `src/main.rs`, using the `DATABASE_URL` and `BIND_ADDR` defaults in plan.md (FR-016)
- [X] T014 Create the test helper (temporary database, router, `oneshot`, body reading) and an unknown-route test in `tests/api.rs` (FR-014)

**Verify Phase 2**: `cargo check` and `cargo test` pass; `cargo run` creates the database file and
`curl -i http://127.0.0.1:3000/nope` returns 404 in the contract's error shape.

## Phase 2R: Code review remediation (blocks Phase 3)

Findings from the review of T005–T014 (2026-12-29). Task IDs are appended, so earlier IDs keep
their meaning. Write each task's tests first and see them fail.

- [X] T034 (M1, medium) Reject a `DATABASE_URL` that does not open a database file, per plan.md, in `src/db.rs` (FR-016)
  - Verify: unit tests in `src/db.rs` reject `""`, `sqlite:`, `sqlite://`, `sqlite::memory:` and a `mode=memory` URL; the existing file tests still pass
  - Verify: `tests/api.rs` shows the program exits non-zero with an error for an empty `DATABASE_URL`
- [X] T035 (L1, low) Cut the invalid-body parser message to at most 200 characters, per contracts/http-api.md, in `src/routes.rs` (FR-008, FR-014)
  - Verify: unit tests with a very long field value and a very long unknown field name, including multibyte text, get 400 with an `error` of at most 200 characters
- [X] T036 (L2, low) Give tests that start the program a deadline that kills it and fails the test, in `tests/api.rs`
  - Verify: a test shows a program that keeps running is stopped at the deadline

**Verify Phase 2R**: `cargo fmt --check`, `cargo clippy --all-targets`, `cargo check` and
`cargo test` pass.

## Phase 3: User Story 1 - Create and view tasks (P1) 🎯 MVP

**Independent test**: create tasks, list them, and retrieve one by ID.

- [X] T015 [US1] Write failing tests for acceptance scenarios 1 to 5 and 9, plus list order, in `tests/api.rs` (FR-001, FR-002, FR-003, FR-006)
- [X] T016 [US1] Write failing tests for scenarios 6 to 8, plus array body, wrong content type, duplicate key (parser default behavior, no custom code), null `title` and `completed`, null `description` accepted, multibyte boundary lengths and bad IDs, in `tests/api.rs` (FR-007, FR-008, FR-012, FR-013)
- [X] T017 [US1] Write tests for unsupported method (405), oversized body (413) and closed pool (500 with no internal detail) in `tests/api.rs` (FR-014, FR-015)
  - Required (code review L3): verify 405 and its error body through the actual application router on registered routes (`/tasks` and `/tasks/{id}`), using a method the contract never supports, such as `PATCH`; the test-only route in `src/lib.rs` does not satisfy this
- [X] T018 [US1] Implement the create request type, validation and unit tests in `src/models.rs`, rejecting unknown fields, per data-model.md `Task.title`, `Task.description`, `Task.completed` (FR-001, FR-007, FR-012, FR-013)
- [X] T019 [US1] Implement insert, list (`created_at`, then `id`) and fetch queries in `src/db.rs`, writing one clock reading to data-model.md `Task.created_at` and `Task.updated_at` (FR-001, FR-002, FR-003, FR-010, FR-011)
- [X] T020 [US1] Implement `POST /tasks` in `src/routes.rs` and register it in `src/lib.rs` (FR-001)
- [X] T021 [US1] Implement `GET /tasks` and `GET /tasks/{id}` in `src/routes.rs` and register them in `src/lib.rs` (FR-002, FR-003, FR-006)

**Verify Phase 3**: `cargo check` and `cargo test` pass, covering all nine US1 scenarios.

## Phase 3R: Code review remediation (blocks Phase 4)

Findings from the review of T015–T021 (2026-12-29). Task IDs are appended, so earlier IDs keep
their meaning. Write each task's tests first.

- [X] T037 (H1, high) Report a failed commit as an error for `INSERT` and `UPDATE ... RETURNING`, using one helper per plan.md, in `src/db.rs` (FR-015, FR-016)
  - Verify: with a read transaction held on a second connection, `POST /tasks` returns 500 and stores nothing, in `tests/api.rs`; this test fails before the fix
  - Verify: unit tests in `src/db.rs` show the same for the insert query and for an `UPDATE` through the helper, which leaves the row unchanged
  - Verify: a later write succeeds once the lock is released
- [X] T038 (L1, low) Check `created_at` against clock readings taken before and after the request, with UTC microsecond precision, in `tests/api.rs` (FR-011)
- [X] T039 Verify the approved `HEAD` behaviour in contracts/http-api.md for success and error responses, in `tests/api.rs` (FR-014)

**Verify Phase 3R**: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
`cargo check` and `cargo test` pass.

## Phase 4: User Story 2 - Update a task (P2)

**Independent test**: create a task, update one field, and confirm the others are unchanged.

- [X] T022 [US2] Write failing tests for acceptance scenarios 1, 2, 4 and 5, plus same-value update advancing `updated_at`, in `tests/api.rs` (FR-004, FR-006, FR-009, FR-011)
- [X] T023 [US2] Write failing tests for scenarios 3 and 6, plus empty update, null `completed`, mixed fields and invalid body for a nonexistent ID (400), each leaving the task identical, in `tests/api.rs` (FR-007, FR-008, FR-012, FR-013)
- [X] T024 [US2] Implement the update request type with omitted, null and value unit tests in `src/models.rs`, per the plan.md null table and data-model.md `Task.title`, `Task.description`, `Task.completed` (FR-004, FR-007, FR-009, FR-012, FR-013)
- [X] T025 [US2] Implement the single `UPDATE ... RETURNING` query in `src/db.rs`, advancing data-model.md `Task.updated_at` and never setting `Task.created_at` (FR-004, FR-009, FR-011)
  - Required (code review H1): run the `UPDATE` through the T037 helper, never `fetch_one` or `fetch_optional`
- [X] T026 [US2] Implement `PUT /tasks/{id}` in `src/routes.rs` and register it in `src/lib.rs` (FR-004, FR-006)

**Verify Phase 4**: `cargo check` and `cargo test` pass for US1 and US2.

## Phase 5: User Story 3 - Delete a task (P3)

**Independent test**: create a task, delete it, and confirm it cannot be retrieved.

- [X] T027 [US3] Write failing tests for acceptance scenarios 1 and 2, a bad ID, and a deleted data-model.md `Task.id` not being reused, in `tests/api.rs` (FR-005, FR-006, FR-008, FR-010)
- [X] T028 [US3] Implement the delete query, reporting whether a row was removed, in `src/db.rs` (FR-005)
- [X] T029 [US3] Implement `DELETE /tasks/{id}` (204 or 404) in `src/routes.rs` and register it in `src/lib.rs` (FR-005, FR-006)

**Verify Phase 5**: `cargo check` and `cargo test` pass for all three stories.

## Phase 6: Persistence and Polish

- [X] T030 [P] Write `tests/persistence.rs`: reopen the same database file, compare all fields, confirm deleted tasks stay absent and migrations rerun safely (FR-016)
- [ ] T031 [P] Write `README.md`: prerequisites including Rust installation, configuration, run and test commands, link to the HTTP contract
- [ ] T032 Run `cargo fmt --check`, `cargo clippy --all-targets`, `cargo check` and `cargo test`, and fix findings in `src/` and `tests/`
- [ ] T033 Run `specs/001-task-management-api/quickstart.md`, including a real process restart, then do a final review of all changes against `.specify/memory/constitution.md` and write a completion report: what was implemented, files changed, commands and tests executed, actual results, anything not executed, known limitations and items needing human review (FR-016)
  - Required (maintainer): verify a real process restart end to end. T030 only covers reopening within one process.
    Start the compiled server on a dedicated database (never the local `tasks.db`), create a task over HTTP,
    stop the whole process with `SIGTERM`, start a new process on the same file, and confirm `GET /tasks/{id}` returns
    the same `id`, `title`, `description`, `completed`, `created_at` and `updated_at`. Check startup and migration behaviour.
  - Record the actual commands, results and issues in the completion report. Do not mark T033 done without this check.

**Verify Phase 6**: all commands in T032 are clean and every quickstart step gives its expected
status.

## Requirement Map

| Requirement | Tasks |
|-------------|-------|
| FR-001 create | T015, T018, T019, T020 |
| FR-002 list | T015, T019, T021 |
| FR-003 retrieve | T015, T019, T021 |
| FR-004 partial update | T022, T024, T025, T026 |
| FR-005 delete | T027, T028, T029 |
| FR-006 not found | T015, T021, T022, T026, T027, T029 |
| FR-007 title rules | T016, T018, T023, T024 |
| FR-008 invalid requests | T010, T011, T016, T023, T027, T035 |
| FR-009 null description | T022, T024, T025 |
| FR-010 IDs | T006, T019, T027 |
| FR-011 timestamps | T008, T019, T022, T025, T038 |
| FR-012 unknown fields | T016, T018, T023, T024 |
| FR-013 length limits | T016, T018, T023, T024 |
| FR-014 error structure | T007, T012, T014, T017, T035, T039 |
| FR-015 unexpected failures | T007, T017, T037 |
| FR-016 persistence | T005, T006, T009, T013, T030, T033, T034, T037 |

## Dependencies and Execution Order

- Phase 1 runs in order: T001, T002, T003, T004. T005 follows T004.
- Phase 2 needs Phase 1. T009 needs T006. T010 and T011 need T007. T012 needs T009. T013 and
  T014 need T012.
- Phase 2R needs Phase 2. T034, T035 and T036 come before T015; T034's program test uses T036.
- Phase 3R needs US1. T037 to T039 come before T022.
- US1 needs Phase 2R. US2 and US3 need US1 and Phase 3R, because their tests create tasks.
- US2 and US3 do not depend on each other but share files, so run them in order.
- Phase 6 needs all three stories.

## Parallel Opportunities

- T006, T007 and T008: different files, after T004.
- T030 and T031: after Phase 5.
- Tasks within a user story share files and run in order.

## Implementation Strategy

MVP is Phases 1 to 3 (T001 to T021, plus T034 to T036). Stop and demonstrate, then add US2, US3 and Phase 6, with a
review at each verification point. Commit only when the maintainer asks.
