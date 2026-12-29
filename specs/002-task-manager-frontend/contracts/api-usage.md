# API Usage

The API is defined by Feature 001's
[HTTP contract](../../001-task-management-api/contracts/http-api.md). This feature does not change
it. Browser paths start with `/api`, which the development proxy removes.

| User action | Request | Accepted answer |
|-------------|---------|-----------------|
| Open the dashboard, retry | `GET /api/tasks` | 200, array of tasks |
| Create | `POST /api/tasks` | 201, task |
| Open the edit form | `GET /api/tasks/{id}` | 200, task |
| Save an edit, toggle completion | `PUT /api/tasks/{id}` | 200, task |
| Confirm deletion | `DELETE /api/tasks/{id}` | 204 |

Any other success status or body shape is an "unexpected response". Requests time out after 15
seconds.

| Failure | Message shown |
|---------|---------------|
| No connection or timeout | The server cannot be reached |
| 5xx without a JSON `error` | The server is unavailable |
| 400 | The server's `error` text |
| 404 | The task no longer exists |
| 413 | The task is too large |
| 500 and other 5xx with `error` | The server had a problem |
