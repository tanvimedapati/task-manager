# Data Model: Frontend

The stored entity is defined by Feature 001's
[data model](../001-task-management-api/data-model.md). The browser keeps no storage of its own.

| Type | Fields | Use |
|------|--------|-----|
| `Task` | `id`, `title`, `description` (string or null), `completed`, `created_at`, `updated_at` | Accepted from the API only after every field is type-checked |
| `NewTask` | `title`, `description?` | `POST` body; `description` omitted when empty |
| `TaskChanges` | `title?`, `description?` (string or null), `completed?` | `PUT` body; only changed fields |
| `Filter` | `all`, `pending`, `completed` | View only |
