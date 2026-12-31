# Tasks: Task Manager Frontend

Numbering is separate from Feature 001. Tests live beside the code they cover.

## Setup

- [X] T001 Create `frontend/` with `package.json`, TypeScript and Vite configuration, proxy and ignore file (FR-014)

## Foundation

- [X] T002 API client with response checks and error messages in `frontend/src/api.ts`, with tests (FR-009)
- [X] T003 [P] Input rules in `frontend/src/validation.ts`, with tests (FR-003)
- [X] T004 [P] Fake API and test setup in `frontend/src/test/` (FR-013)

## User stories

- [X] T005 [US1] List state in `frontend/src/useTasks.ts`; counts, filters, loading, empty and error states in `App.tsx` and `components/` (FR-001, FR-007, FR-008)
- [X] T006 [US2] Create dialog with validation and duplicate protection (FR-002, FR-003, FR-010)
- [X] T007 [US3] Completion toggle (FR-005)
- [X] T008 [US4] Edit dialog sending only changes (FR-004)
- [X] T009 [US5] Delete with confirmation (FR-006)
- [X] T010 Component tests for stories 1 to 5 in `frontend/src/App.test.tsx` (SC-002)

## Polish and verification

- [X] T011 Styles in `frontend/src/styles.css` (FR-011, FR-012)
- [X] T012 [P] `frontend/README.md` and root `README.md`
- [X] T013 Type check, tests, build, backend tests, live check of all operations through the proxy
- [X] T014 Visual and responsive check in a real browser (FR-011, FR-012): done by the maintainer at desktop width and an emulated iPhone 16 Pro Max viewport. The 360 px width (SC-004) was not checked
- [X] T015 Completion report with constitution review

## Dependencies

T001, then T002 to T004, then T005 to T009 in order, then T010 to T015.
