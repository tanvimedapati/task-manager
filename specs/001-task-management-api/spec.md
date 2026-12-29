# Feature Specification: Task Management API

**Feature Branch**: `001-task-management-api`

**Created**: 2026-12-29

**Status**: Approved (see Approval Record)

**Input**: User description: "Build a small, single-user Task Manager REST API that allows API
clients to create, list, retrieve, update and delete tasks." The full description supplied the data
model, the five operations, validation and persistence behavior, technology constraints and
exclusions, all of which are reflected below.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Create and view tasks (Priority: P1)

An API client records tasks and reads them back, individually or as a list.

**Why this priority**: Nothing else has value until tasks can be captured and read.

**Independent Test**: Create tasks, then list them and retrieve one by ID.

**Acceptance Scenarios**:

1. **Given** no tasks, **When** the client creates a task with only a title, **Then** it receives
   201 and the task with a generated `id`, `completed` false, no description, and `created_at`
   equal to `updated_at`.
2. **Given** no tasks, **When** the client creates a task with a title, description and
   `completed` true, **Then** it receives 201 and the task holds those values.
3. **Given** two tasks, **When** the client lists tasks, **Then** it receives 200 and both tasks.
4. **Given** no tasks, **When** the client lists tasks, **Then** it receives 200 and an empty list.
5. **Given** an existing task, **When** the client retrieves it by ID, **Then** it receives 200
   and all six task fields.
6. **Given** any state, **When** the client creates a task with a missing, empty or
   whitespace-only title, **Then** it receives 400 with an error naming `title`, and no task is
   created.
7. **Given** any state, **When** the client sends a malformed body or a wrongly typed field,
   **Then** it receives 400 with an error, and no task is created.
8. **Given** any state, **When** the client creates a task with an unknown or system-managed
   field, or an over-length title or description, **Then** it receives 400 and no task is created.
9. **Given** no task with a given ID, **When** the client retrieves it, **Then** it receives 404
   with a not-found error.

---

### User Story 2 - Update a task (Priority: P2)

An API client changes some fields of a task, such as marking it completed.

**Why this priority**: Tracking progress is the main use of a task once it exists.

**Independent Test**: Create a task, update one field, and confirm the others are unchanged.

**Acceptance Scenarios**:

1. **Given** a task with a title and description, **When** the client sends only `completed` true,
   **Then** it receives 200, `completed` is true, title, description, `id` and `created_at` are
   unchanged, and `updated_at` is later than before.
2. **Given** an existing task, **When** the client sends a new title and description, **Then** it
   receives 200 with the new values, and `completed` is unchanged.
3. **Given** an existing task, **When** the client sends a blank or null title, a wrongly typed
   field, or a malformed body, **Then** it receives 400 and the task is unchanged.
4. **Given** no task with a given ID, **When** the client sends a valid update for it, **Then**
   it receives 404 and no task is created.
5. **Given** a task with a description, **When** the client sends `"description": null`, **Then**
   it receives 200 and the task has no description.
6. **Given** an existing task, **When** the client sends an unknown or system-managed field, or
   an over-length title or description, **Then** it receives 400 and the task is unchanged.

---

### User Story 3 - Delete a task (Priority: P3)

An API client removes a task that is no longer needed.

**Why this priority**: Useful for housekeeping, but the service works without it.

**Independent Test**: Create a task, delete it, and confirm it can no longer be retrieved.

**Acceptance Scenarios**:

1. **Given** an existing task, **When** the client deletes it, **Then** it receives 204, and later
   retrieval returns 404 and the list omits it.
2. **Given** no task with a given ID, including one already deleted, **When** the client deletes
   it, **Then** it receives 404.

---

### Persistence across restarts (applies to all stories)

1. **Given** tasks were created and updated, **When** the application restarts, **Then** every
   task is returned with identical field values, including both timestamps.
2. **Given** a task was deleted, **When** the application restarts, **Then** it remains absent.

### Edge Cases

- A title that is only whitespace is blank and is rejected.
- A task ID that is not in the valid ID format is rejected with 400, not 404.
- An update with no recognized fields is rejected with 400.
- An update that resends current values succeeds and advances `updated_at`.
- Two tasks may have the same title.
- An empty-string description is valid and distinct from no description.
- `"description": null` on create is accepted and means the task has no description, the same as
  omitting it.
- An update is checked in this order: ID format, request body, then existence. An invalid request
  for a nonexistent ID gets the body's error (400 or 413), not 404.
- An unsupported method on a known route gets 405; a body over the size limit gets 413.
- `"description": null` in an update clears the description; omitting it keeps the current value.
- A request mixing valid and unknown fields is rejected as a whole.
- A title of exactly 200 characters and a description of exactly 2,000 are accepted; one more
  character is rejected. Limits count characters, not bytes.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: `POST /tasks` MUST create a task from a required `title`, optional `description` and
  optional `completed`, and return 201 with the created task. A `description` that is omitted
  or `null` MUST create a task with no description.
- **FR-002**: `GET /tasks` MUST return 200 with all tasks, oldest first.
- **FR-003**: `GET /tasks/{id}` MUST return 200 with the matching task.
- **FR-004**: `PUT /tasks/{id}` MUST change only the supplied fields among `title`, `description`
  and `completed`, and return 200 with the updated task.
- **FR-005**: `DELETE /tasks/{id}` MUST permanently delete the task and return 204 with no body.
- **FR-006**: Retrieve, update and delete MUST return 404 for a nonexistent ID. For
  update, this applies once the ID format and request body are valid, checked in that order.
- **FR-007**: The system MUST reject a missing title on create, and a blank or null title on
  create or update.
- **FR-008**: The system MUST reject malformed bodies, wrongly typed fields, a null `completed`,
  invalid ID formats, and a missing or non-JSON content type with 400. A rejected request MUST
  NOT change stored data.
- **FR-009**: When an update supplies `"description": null`, the system MUST clear the
  description.
- **FR-010**: The system MUST generate each task's `id`, unique and never reassigned to another
  task, including after deletion.
- **FR-011**: The system MUST set `created_at` and `updated_at` to the same UTC time on creation,
  never change `created_at`, and advance `updated_at` on every successful update.
- **FR-012**: The system MUST reject with 400 any create or update request containing unknown
  fields, or `id`, `created_at` or `updated_at`.
- **FR-013**: The system MUST reject with 400 a `title` longer than 200 characters or a
  `description` longer than 2,000 characters, on create and update.
- **FR-014**: Every error response for a rejected request or missing task MUST use one consistent
  structure with a human-readable message, and MUST NOT expose internal details. This
  includes 405 for an unsupported method on a known route, 413 for a request body over the size
  limit (2 MB), and 404 for an unknown route.
- **FR-015**: Unexpected failures MUST return 500 using the same error structure.
- **FR-016**: Tasks MUST persist across application restarts.

### Constraints

- Set by the project constitution and the maintainer: Rust, Axum, Tokio, SQLite, SQLx, Serde.
- Excluded: authentication, multiple users, filtering, pagination, frontend and deployment.

### REST Convention Note

Partial update conventionally uses `PATCH`; `PUT` conventionally replaces the whole resource. The
maintainer's description requires `PUT` with partial-update behavior, so this spec follows it. This
is recorded as a justified deviation from constitution Principle IV, approved by the maintainer on
2026-12-29 (see Approval Record).

### Key Entities

- **Task**: one item of work.
  - `id`: unique, system-generated.
  - `title`: required, non-blank text.
  - `description`: optional text.
  - `completed`: true or false, default false.
  - `created_at`: when the task was created; system-managed.
  - `updated_at`: when the task was last updated; system-managed.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All five operations can be completed by a client, each with a single request.
- **SC-002**: 100% of acceptance scenarios pass in automated verification.
- **SC-003**: 100% of tasks and field values are unchanged after a restart.
- **SC-004**: 100% of rejected requests leave stored data unchanged and return an explanatory
  error.
- **SC-005**: 0 omitted fields are altered by a partial update, other than `updated_at`.

## Approval Record

### 1. Explicitly approved by the maintainer

- **Original description**: the five operations (including partial update by `PUT`), the data
  model, persistence, title validation, the technology stack and the exclusions.
- **Clarifications**: null clears the description on update; unknown fields are rejected; limits
  are 200 (title) and 2,000 (description) characters.
- **Spec as it stood at planning**: approved by the request to plan from "the approved
  specification", after being told this would approve its defaults and the `PUT` deviation. This
  was one approval of the whole spec, not of each item.
- **Instructed while resolving analysis findings**: list statuses 405 and 413; add `cargo check`
  to the Phase 2, 4 and 5 checks; add a final review and completion report to T033.
- **`HEAD` requests (2026-12-29, approved after the code review of retrieval)**: `HEAD` is accepted
  wherever `GET` is accepted, with the same status and headers and no response body, including for
  errors. This is an exception to FR-014: a `HEAD` error response carries no error structure or
  message. `GET` errors are unaffected. See the
  [HTTP contract](./contracts/http-api.md#head). This records behaviour that already exists.

### 2. Introduced in the plan, later explicitly confirmed (2026-12-29)

| ID | Confirmed decision | Where it applies |
|----|--------------------|------------------|
| D1 | `"description": null` on create means no description | FR-001, contract, T016, T018 |
| D2 | `PUT` checks ID format, then body, then existence | FR-006, User Story 2, contract, T023 |
| D3 | Missing or non-JSON content type returns 400 | FR-008, contract, T010, T016 |
| D4 | The body limit behind 413 is 2 MB | FR-014, contract, T010, T017 |
| D5 | Unknown routes return 404 in the common error shape | FR-014, T012, T014 |
| D6 | IDs are positive integers, written as digits only | contract, data model, T006, T011 |
| D7 | Error body is `{"error": "message"}` | contract, T007 |
| D8 | UTC timestamps with microsecond precision; request bodies are JSON objects; title and description length validation is Unicode-aware; responses include `description`; documented server defaults | plan, contract, data model |
| D9 | "Blank" means empty after trimming Unicode whitespace | FR-007, plan, contract, T016, T018 |
| D10 | Timestamps are written as RFC 3339 strings, such as `2026-12-29T08:15:30.123456Z` | contract, data model, T008 |

**Duplicate JSON keys**: the maintainer decided against custom handling; the selected parser's
normal behavior applies. `serde_json` with Serde-derived request types rejects a repeated field,
so such a request returns 400. T016 checks this.

No design decisions await confirmation. The maintainer approved installing the Rust toolchain
(T002) and adding the dependencies (T003) on 2026-12-29.

## Assumptions

Stated by the maintainer: single user, no authentication, small demonstration scope.

Defaults not in the original description, approved with the spec at planning unless noted:

- Status codes are 201, 200, 204, 400, 404 and 500 as used above; 405 and 413 were added on the
  maintainer's instruction.
- The list is ordered oldest first.
- `completed` may be supplied on creation.
- Titles and descriptions are stored as sent, without trimming.
- Invalid ID formats return 400; empty updates return 400; same-value updates advance
  `updated_at`.
- IDs are positive integers and errors are `{"error": "message"}` (D6, D7, confirmed).
- No performance or concurrency targets apply beyond normal demonstration use.
