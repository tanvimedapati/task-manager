# Research: Task Management API

No Technical Context items remain unclarified. Crate versions were read from crates.io on
2026-12-29. Nothing was compiled: no Rust toolchain is installed.

## SQLx version
- **Decision**: 0.9, minimum Rust 1.94.
- **Rationale**: current stable release for a new project.
- **Alternatives**: 0.8, if an older toolchain is required.
- **Note**: 0.9 query functions accept only static SQL unless explicitly asserted safe, which
  suits this design.

## Query style
- **Decision**: runtime `sqlx::query` with bound parameters.
- **Rationale**: no build-time database or offline metadata to maintain.
- **Alternatives**: `query!` macros give compile-time checks but add setup.

## Task ID
- **Decision**: `INTEGER PRIMARY KEY AUTOINCREMENT`.
- **Rationale**: never reuses a deleted ID (FR-010); no extra dependency.
- **Alternatives**: UUID (extra crate); plain rowid (can reuse IDs).

## Timestamp storage
- **Decision**: integer microseconds.
- **Rationale**: exact round trip, correct ordering, atomic `MAX(now, updated_at + 1)`.
- **Alternatives**: RFC 3339 text (harder to advance in SQL).

## Request parsing
- **Decision**: small custom extractor over the raw body using `serde_json`.
- **Rationale**: Axum's `Json` returns 415 and 422, while the spec requires 400.
- **Alternatives**: mapping `JsonRejection`, which still needs a separate object check.

## Length limits
- **Decision**: enforce in Rust only, with no SQL `CHECK` on length.
- **Rationale**: SQLite `length()` stops at a NUL character, so a valid request could fail in
  the database and return 500.

## Migrations
- **Decision**: embedded `sqlx::migrate!()` run at startup, with `build.rs` watching the folder.
- **Alternatives**: `sqlx-cli`, an extra tool to install.
