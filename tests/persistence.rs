//! Tasks must survive closing the database and opening the same file again (FR-016).
//!
//! Each test uses its own temporary database. A restart of the real process is checked by hand
//! with quickstart.md.

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode, header},
};
use serde_json::{Value, json};
use sqlx::SqlitePool;
use tempfile::TempDir;
use tower::ServiceExt;

/// A database file that can be opened and closed repeatedly.
struct Database {
    url: String,
    /// Held so that the file outlives the test.
    _dir: TempDir,
}

impl Database {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let url = format!("sqlite:{}", dir.path().join("test.db").display());
        Self { url, _dir: dir }
    }

    /// Does what program startup does: opens the file, runs migrations and builds the router.
    async fn open(&self) -> App {
        let pool = task_manager::db::connect(&self.url).await.unwrap();
        App {
            router: task_manager::router(pool.clone()),
            pool,
        }
    }
}

struct App {
    router: Router,
    pool: SqlitePool,
}

impl App {
    /// Sends a request and returns the JSON body, or `Null` if there is none.
    async fn send(
        &self,
        method: &str,
        uri: &str,
        body: Option<Value>,
        expected: StatusCode,
    ) -> Value {
        let mut request = Request::builder().method(method).uri(uri);
        if body.is_some() {
            request = request.header(header::CONTENT_TYPE, "application/json");
        }
        let body = body.map_or_else(Body::empty, |json| Body::from(json.to_string()));
        let request = request.body(body).unwrap();
        let response = self.router.clone().oneshot(request).await.unwrap();
        assert_eq!(response.status(), expected, "{method} {uri}");
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        }
    }

    async fn create(&self, body: Value) -> Value {
        self.send("POST", "/tasks", Some(body), StatusCode::CREATED)
            .await
    }

    async fn update(&self, task: &Value, body: Value) -> Value {
        let uri = format!("/tasks/{}", task["id"]);
        self.send("PUT", &uri, Some(body), StatusCode::OK).await
    }

    async fn list(&self) -> Value {
        self.send("GET", "/tasks", None, StatusCode::OK).await
    }

    async fn close(self) {
        self.pool.close().await;
        assert_eq!(self.pool.size(), 0, "connections are still open");
    }
}

#[tokio::test]
async fn every_field_survives_reopening_the_database() {
    let database = Database::new();
    let app = database.open().await;
    // A completed task, one without a description, and one changed after creation.
    let done = app
        .create(json!({ "title": "Done  ✅ ", "description": "line 1\nline 2", "completed": true }))
        .await;
    let bare = app.create(json!({ "title": "No description" })).await;
    let original = app
        .create(json!({ "title": "Old", "description": "to be cleared" }))
        .await;
    let updated = app
        .update(
            &original,
            json!({ "title": "New", "description": null, "completed": true }),
        )
        .await;
    assert_ne!(updated["updated_at"], updated["created_at"]);
    let before = app.list().await;
    assert_eq!(before, json!([done, bare, updated]));
    app.close().await;

    let app = database.open().await;

    assert_eq!(app.list().await, before);
    for task in [&done, &bare, &updated] {
        let uri = format!("/tasks/{}", task["id"]);
        assert_eq!(&app.send("GET", &uri, None, StatusCode::OK).await, task);
    }
}

#[tokio::test]
async fn deleted_tasks_stay_absent_and_their_ids_stay_unused() {
    let database = Database::new();
    let app = database.open().await;
    let kept = app.create(json!({ "title": "kept" })).await;
    let deleted = app.create(json!({ "title": "deleted" })).await;
    let uri = format!("/tasks/{}", deleted["id"]);
    app.send("DELETE", &uri, None, StatusCode::NO_CONTENT).await;
    app.close().await;

    let app = database.open().await;

    app.send("GET", &uri, None, StatusCode::NOT_FOUND).await;
    assert_eq!(app.list().await, json!([kept]));
    // The deleted task had the highest ID, which must not be handed out again.
    let next = app.create(json!({ "title": "next" })).await;
    assert!(next["id"].as_i64().unwrap() > deleted["id"].as_i64().unwrap());
}

#[tokio::test]
async fn migrations_rerun_safely_on_every_start() {
    let database = Database::new();
    let app = database.open().await;
    let task = app.create(json!({ "title": "a" })).await;
    app.close().await;

    for _ in 0..2 {
        let app = database.open().await;
        assert_eq!(app.list().await, json!([task]));
        let applied: i64 = sqlx::query_scalar("SELECT count(*) FROM _sqlx_migrations")
            .fetch_one(&app.pool)
            .await
            .unwrap();
        assert_eq!(applied, 1);
        app.close().await;
    }
}
