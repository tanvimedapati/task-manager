# Task Manager

A small single-user REST API for creating, listing, retrieving, updating and deleting tasks,
built with Rust, Axum, Tokio, SQLite and SQLx. It demonstrates spec-driven development; the
specification and design documents are in
[specs/001-task-management-api](specs/001-task-management-api/).

There is no authentication. Run it only where you trust everyone who can reach it.

The application has two parts:

- **Backend**: a Rust REST API storing tasks in SQLite, described below.
- **Frontend**: a React dashboard to create, filter, edit, complete and delete tasks. See
  [frontend/README.md](frontend/README.md).

## Prerequisites

- Rust 1.94 or later. The usual way to install it is [rustup](https://rustup.rs/).
- A C compiler, to build the bundled SQLite (on Debian or Ubuntu, the `build-essential` package).
- `curl`, for the examples below.

No separate SQLite installation or SQLx command-line tool is needed.

## Run

From the repository root:

```sh
cargo run
```

The program creates the database file if needed, applies migrations, then listens and prints its
address. If it cannot use the database or the address, it prints the error and exits with a
failure status.

Stop it with Ctrl+C. There is no graceful shutdown: the process ends immediately, and a request
still in progress gets no response. Writes that were already committed are kept.

## Configuration

Both settings are environment variables.

| Variable | Default | Meaning |
|----------|---------|---------|
| `DATABASE_URL` | `sqlite:tasks.db` | SQLite database file. A relative path starts at the working directory, and the parent directory must exist. In-memory and temporary databases are rejected. |
| `BIND_ADDR` | `127.0.0.1:3000` | Address and port to listen on. The default accepts local connections only. |

```sh
DATABASE_URL=sqlite:demo.db BIND_ADDR=127.0.0.1:8080 cargo run
```

## Use

```sh
curl -i -X POST http://127.0.0.1:3000/tasks \
  -H 'Content-Type: application/json' \
  -d '{"title":"Write report","description":"first draft"}'
curl -i http://127.0.0.1:3000/tasks
curl -i http://127.0.0.1:3000/tasks/1
curl -i -X PUT http://127.0.0.1:3000/tasks/1 \
  -H 'Content-Type: application/json' \
  -d '{"completed":true}'
curl -i -X DELETE http://127.0.0.1:3000/tasks/1
```

Routes, status codes, validation rules and error bodies are defined in the
[HTTP contract](specs/001-task-management-api/contracts/http-api.md).

## Test

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo check
cargo test
```

The tests use their own temporary databases. Some take about five seconds, because they wait for
SQLite's busy timeout to provoke a failed write.
