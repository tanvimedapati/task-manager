# Task Manager REST API Constitution

## Core Principles

### I. Requirements Before Implementation

- Requirements MUST be understood before implementation begins.
- Ambiguities MUST be raised as questions. Requirements MUST NOT be invented, and major
  assumptions MUST be stated explicitly and never made silently.
- Unrelated features MUST NOT be implemented.

Rationale: the project demonstrates spec-driven development, so behavior must trace to a spec.

### II. Simplicity and Maintainability

- The implementation MUST stay small and appropriate for a demonstration project.
- Modules MUST be cohesive, with separate responsibilities.
- Unnecessary dependencies and cloning MUST be avoided.
- When several approaches exist, one MUST be recommended and significant technical decisions
  explained.

Rationale: a small codebase can be read and reviewed in full.

### III. Safe, Idiomatic Rust

- Code MUST follow idiomatic Rust conventions for types and ownership.
- Errors MUST be handled with `Result` and appropriate error types.
- Database operations MUST be safe and parameterized.

Rationale: explicit errors and parameterized queries prevent silent failures and SQL injection.

### IV. Validated REST Contract

- The API MUST follow REST conventions and return appropriate HTTP status codes.
- Every incoming request MUST be validated. Validation MUST NOT be silently bypassed.

Rationale: clients depend on predictable responses to both valid and invalid input.

### V. Verified Behavior (NON-NEGOTIABLE)

- New functionality MUST have tests covering success and failure scenarios, including invalid
  input, nonexistent resource IDs, and HTTP status codes.
- `cargo check` MUST be run after relevant code changes, and `cargo test` MUST be run before a
  feature is reported complete.
- Tests MUST NOT be reported as passing unless they were executed successfully. Tests that could
  not be executed MUST be reported.
- Security checks MUST NOT be disabled to make tests pass.

Rationale: a claim of completion is only useful when backed by actual results.

## Technology and Security Constraints

- Stack: Rust, Axum, Tokio, SQLite, SQLx, Serde.
- Scope: an API to create, retrieve, update, and delete tasks.
- Credentials and secrets MUST NOT be hardcoded, exposed, printed, or committed.
- Production systems MUST NOT be accessed.
- Projects and directories unrelated to this repository MUST NOT be modified.

## Development Workflow and Quality Gates

Each feature MUST follow these steps: understand the requirement; identify relevant files and
dependencies; clarify ambiguities; propose a plan; implement in small increments; write or update
tests; run checks; review the changes; report the outcome.

A plan MUST be presented and approved before major implementation.

Human approval MUST be obtained before:

- Deleting or overwriting existing files.
- Introducing or upgrading dependencies.
- Modifying project-wide configuration.
- Running destructive database operations or other potentially destructive commands.
- Installing system packages or using `sudo`.
- Modifying files outside this repository.
- Deploying or publishing the application.

Completion reports MUST list what was implemented, files changed, commands and tests executed,
test results, known limitations, and items requiring human review.

## Governance

- This constitution applies to specs, plans, tasks, and implementation.
- Any conflict between `constitution.md` and `CLAUDE.md` MUST be raised and resolved by a human
  before dependent work continues. Neither document automatically takes precedence.
- Amendments MUST be proposed with their rationale, approved by a human maintainer, and recorded
  with an updated version and amendment date.
- Versioning is semantic: MAJOR for removing or redefining principles, MINOR for new or materially
  expanded guidance, PATCH for clarifications and wording.
- Every plan and code review MUST check compliance. Deviations MUST be justified in writing and
  approved by a human.

**Version**: 1.0.0 | **Ratified**: 2026-12-29 | **Last Amended**: 2026-12-29
