# CLAUDE.md

## 1. Project Context

This repository contains a Task Manager REST API built using:

- Rust
- Axum
- Tokio
- SQLite
- SQLx
- Serde

The application supports creating, retrieving, updating, and deleting tasks.

The project is intended as a demonstration of AI-assisted software development and spec-driven development.

Keep the implementation small, maintainable, and appropriate for a demonstration project.

## 2. Collaboration Style

- Understand the requirements before implementing.
- Ask questions when requirements are ambiguous.
- Do not invent requirements or silently make major assumptions.
- Break complex work into smaller, manageable tasks.
- Present an implementation plan before major changes.
- Wait for approval before proceeding with major implementations.
- Explain significant technical decisions.

## 3. Prompting and Communication Preferences

- Be concise, structured, and technically accurate.
- State assumptions explicitly.
- Explain unfamiliar concepts when necessary.
- Prefer practical examples over unnecessary theory.
- Report limitations and uncertainties honestly.
- Recommend one approach when multiple alternatives exist.

## 4. Coding Standards

- Follow idiomatic Rust conventions.
- Use appropriate Rust types and ownership patterns.
- Handle errors using `Result` and appropriate error types.
- Avoid unnecessary cloning and dependencies.
- Keep modules cohesive and responsibilities separate.
- Follow REST API conventions.
- Validate incoming requests.
- Avoid hardcoded credentials and secrets.
- Keep database operations safe and parameterized.

## 5. Development Workflow

For each feature:

1. Understand the requirement.
2. Identify relevant files and dependencies.
3. Clarify ambiguities.
4. Propose an implementation plan.
5. Implement in small increments.
6. Write or update tests.
7. Run relevant checks.
8. Review the changes.
9. Report the outcome.

Do not implement unrelated features.

## 6. Actions Requiring Human Approval

Ask before:

- Deleting or overwriting existing files.
- Introducing or upgrading dependencies.
- Modifying project-wide configuration.
- Running destructive database operations.
- Installing system packages.
- Using `sudo`.
- Modifying files outside this repository.
- Deploying or publishing the application.
- Running commands with potentially destructive effects.

## 7. Prohibited Operations

- Never expose, print, or commit credentials or secrets.
- Never access production systems.
- Never deploy without explicit approval.
- Never disable security checks to make tests pass.
- Never silently bypass validation.
- Never claim that tests passed unless they were executed successfully.
- Never modify unrelated projects or directories.

## 8. Testing and Verification

- Write tests for new functionality.
- Include success and failure scenarios.
- Test invalid inputs and nonexistent resource IDs.
- Verify appropriate HTTP status codes.
- Run `cargo check` after relevant code changes.
- Run `cargo test` and report the actual results.
- Report any tests that could not be executed.

## 9. Reporting Expectations

After completing a task, report:

1. What was implemented.
2. Which files were created or modified.
3. Which commands and tests were executed.
4. Test results.
5. Known limitations.
6. Anything requiring human review.
