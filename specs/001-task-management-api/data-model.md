# Data Model: Task

One entity, no relationships.

## Schema (`migrations/0001_create_tasks.sql`)

```sql
CREATE TABLE tasks (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    title       TEXT    NOT NULL,
    description TEXT,
    completed   INTEGER NOT NULL DEFAULT 0 CHECK (completed IN (0, 1)),
    created_at  INTEGER NOT NULL,
    updated_at  INTEGER NOT NULL
);
```

No extra index: the primary key covers lookups, and listing reads the whole table.

## Fields

| Field | JSON type | Set by | Rules |
|-------|-----------|--------|-------|
| `id` | integer | system | positive, never reused |
| `title` | string | client | required, not blank, at most 200 characters |
| `description` | string or null | client | optional, may be empty, at most 2,000 characters |
| `completed` | boolean | client | default `false`, never null |
| `created_at` | string (RFC 3339 UTC) | system | fixed at creation |
| `updated_at` | string (RFC 3339 UTC) | system | equals `created_at` at first, then strictly increases |

## State changes

`completed` may change in either direction. Deletion is permanent.
