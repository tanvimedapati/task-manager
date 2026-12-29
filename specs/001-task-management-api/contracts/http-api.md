# HTTP API Contract

Approval status is in the [spec's Approval Record](../spec.md#approval-record). Timestamps are
RFC 3339 UTC strings with microsecond precision. A title that is empty after trimming Unicode
whitespace is blank and is rejected.

## Task object

```json
{
  "id": 1,
  "title": "Write report",
  "description": null,
  "completed": false,
  "created_at": "2026-12-29T08:15:30.123456Z",
  "updated_at": "2026-12-29T08:15:30.123456Z"
}
```

## Routes

| Method and path | Request body | Success | Errors |
|-----------------|--------------|---------|--------|
| `POST /tasks` | `title` required; `description`, `completed` optional | 201, task | 400, 413, 500 |
| `GET /tasks` | none | 200, array of tasks, oldest first | 500 |
| `GET /tasks/{id}` | none | 200, task | 400, 404, 500 |
| `PUT /tasks/{id}` | at least one of `title`, `description`, `completed` | 200, task | 400, 404, 413, 500 |
| `DELETE /tasks/{id}` | none | 204, empty | 400, 404, 500 |

Bodies require `Content-Type: application/json`. Unknown fields, including `id`, `created_at` and
`updated_at`, are rejected.

A body over 2 MB is rejected with 413. Duplicate keys have no custom handling: the parser's normal
behavior applies, which rejects a repeated field with 400.

On create, `"description": null` is the same as omitting it: the task has no description. On
update, omitting `description` keeps it and `null` clears it. A `null` `title` or `completed` is
rejected on both.

`PUT` checks the ID format, then the body (size, content type, JSON, fields), then whether the
task exists. An invalid request for a nonexistent ID returns 400 or 413, not 404.

## HEAD

`HEAD` is accepted wherever `GET` is accepted, with the same status and headers and no response
body, including for error responses.

This is an exception to FR-014's requirement that an error response carry the common error
structure with a message: a `HEAD` response has no body. `GET` errors are unaffected. (Approved by
the maintainer on 2026-12-29.)

## Errors

```json
{ "error": "title must not be blank" }
```

When the body cannot be parsed into the request's fields, the message includes the parser's
explanation. That `error` string is at most 200 characters (Unicode scalar values); longer text is
cut off. Its exact wording is not part of the contract.

| Status | Cause |
|--------|-------|
| 400 | Invalid body, field, content type or ID format |
| 404 | No such task or route |
| 405 | Method not supported on the route |
| 413 | Body over the size limit |
| 500 | Unexpected failure; message is always `internal server error` |
