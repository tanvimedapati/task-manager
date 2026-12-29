# Quickstart: Validate the Task Management API

Applies once the feature is implemented. Needs Rust 1.94 or later, a C compiler (for bundled
SQLite) and `curl`.

## Checks

```sh
cargo check
cargo test
```

## Run

```sh
DATABASE_URL=sqlite:quickstart.db cargo run
```

## Exercise (second terminal)

```sh
B=http://127.0.0.1:3000
J='Content-Type: application/json'
curl -i -X POST $B/tasks -H "$J" -d '{"title":"Demo","description":"first"}'   # 201
curl -i $B/tasks                                                              # 200
curl -i -X PUT $B/tasks/1 -H "$J" -d '{"completed":true}'                     # 200, rest kept
curl -i -X PUT $B/tasks/1 -H "$J" -d '{"description":null}'                   # 200, cleared
curl -i -X POST $B/tasks -H "$J" -d '{"title":"  "}'                          # 400
curl -i $B/tasks/999                                                          # 404
```

## Persistence

Stop the server with Ctrl+C, start it with the same command, then run `curl -i $B/tasks/1`. All
fields must match the last response. Then `curl -i -X DELETE $B/tasks/1` returns 204, and the
task stays absent after another restart.

Expected bodies are defined in [contracts/http-api.md](./contracts/http-api.md).
