# Feature Specification: Task Manager Frontend

**Feature Branch**: `feature/002-task-manager-frontend`

**Created**: 2026-12-29

**Status**: Approved for implementation by the maintainer's request to specify, plan and implement
in one run. Defaults under [Clarifications](#clarifications) were chosen during that run and have
not been separately confirmed.

**Input**: a polished, responsive task dashboard for the Feature 001 API, built with React, Vite,
TypeScript, CSS and the Fetch API in `frontend/`.

## User Scenarios & Testing

### User Story 1 - See my tasks (Priority: P1)

**Acceptance Scenarios**:

1. **Given** tasks exist, **When** the dashboard opens, **Then** every task is listed with its
   title, description if any, completion status and creation time (and update time if it differs).
2. **Given** the list is loading, **Then** a loading state is shown.
3. **Given** no tasks, **Then** an empty state offers to create one.
4. **Given** tasks exist, **Then** total, completed and pending counts match the API data.
5. **Given** the filter is Pending or Completed, **Then** only those tasks are shown, and an empty
   result is explained.
6. **Given** the API cannot be reached or fails, **Then** an understandable error with a retry
   action is shown.

### User Story 2 - Create a task (Priority: P1)

1. **Given** the form, **When** a valid title and optional description are submitted, **Then** the
   task appears in the list and the user is told it was created.
2. **Given** a blank or over-long title, or an over-long description, **Then** the problem is
   shown and no request is sent.
3. **Given** a submission is in progress, **Then** it cannot be submitted again.
4. **Given** the server rejects the request, **Then** its message is shown and the input is kept.

### User Story 3 - Complete and reopen (Priority: P2)

1. **Given** a task, **When** its completion control is used, **Then** its status and the counts
   update after the server confirms.
2. **Given** the change fails, **Then** the old status remains and the failure is explained.

### User Story 4 - Edit a task (Priority: P2)

1. **Given** a task, **When** editing starts, **Then** the form holds the task's current values
   from the server.
2. **Given** some fields are changed, **Then** only those fields are sent.
3. **Given** the description is emptied, **Then** it is cleared (`null`).
4. **Given** nothing is changed, **Then** the form closes without a request.
5. **Given** the task no longer exists, **Then** the user is told and the list is refreshed.

### User Story 5 - Delete a task (Priority: P3)

1. **Given** a task, **When** delete is chosen, **Then** confirmation is asked before any request.
2. **Given** the confirmation is cancelled, **Then** nothing changes.
3. **Given** it is confirmed, **Then** the task is removed and the counts update.
4. **Given** the task was already deleted, **Then** the user is told and the list is refreshed.

### Edge Cases

- A response that is not the documented shape is reported as unexpected, never rendered.
- Long words and multi-line descriptions wrap without breaking the layout.
- When a write gets no clear answer, the list is re-read so that it shows what was really saved.

## Requirements

- **FR-001**: Show application name, header, total, completed and pending counts, a create action
  and the task list, all derived from API data.
- **FR-002**: Create tasks with a required title and optional description.
- **FR-003**: Validate in the browser with the API's rules: title not blank and at most 200
  characters, description at most 2,000, counted as Unicode characters. Send text as typed.
- **FR-004**: Edit title, description and completion status with the API's partial-update rules,
  sending no unchanged or unknown fields.
- **FR-005**: Toggle completion from the list.
- **FR-006**: Delete only after confirmation.
- **FR-007**: Filter by All, Pending and Completed.
- **FR-008**: Show loading, empty and error states.
- **FR-009**: Explain network failure, unavailable API, 400, 404, 413, 500 and unexpected
  responses in plain language.
- **FR-010**: Prevent duplicate submissions while a request is in progress.
- **FR-011**: Work on desktop and mobile widths, with keyboard access and labelled controls.
- **FR-012**: Use a white, minimal design with a blue accent and subtle grey borders.
- **FR-013**: Use no mock data outside tests.
- **FR-014**: In development, reach the API through a proxy at `/api`; do not change the backend.

## Success Criteria

- **SC-001**: All five API operations can be performed from the dashboard.
- **SC-002**: Every acceptance scenario is covered by an automated test.
- **SC-003**: Every change shown as saved is confirmed by the server.
- **SC-004**: The layout has no horizontal scrolling at 360 px width.

## Clarifications

No question blocked the work. These defaults were chosen:

| Question | Default |
|----------|---------|
| List order | The API's order, oldest first |
| Create and edit presentation | A modal dialog |
| Optimistic updates | None: the list changes after the server answers |
| Concurrent edits elsewhere | Editing re-reads the task first; the last save wins |
| Live refresh | None; reload the page |
| Pagination, search, sorting, dark mode, routing | Out of scope |

## Assumptions

- One user, no authentication, current evergreen browsers, as in Feature 001.
- Production deployment is out of scope.
