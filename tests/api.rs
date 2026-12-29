//! Integration tests against the real router and a temporary database.

use std::{
    io::Read,
    path::Path,
    process::{Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderMap, Request, StatusCode, header},
};
use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{Value, json};
use sqlx::{Connection, SqliteConnection, SqlitePool};
use tempfile::TempDir;
use tower::ServiceExt;

struct TestApp {
    router: Router,
    pool: SqlitePool,
    url: String,
    /// Held so that the database outlives the test.
    _dir: TempDir,
}

async fn test_app() -> TestApp {
    let dir = tempfile::tempdir().unwrap();
    let url = format!("sqlite:{}", dir.path().join("test.db").display());
    let pool = task_manager::db::connect(&url).await.unwrap();
    TestApp {
        router: task_manager::router(pool.clone()),
        pool,
        url,
        _dir: dir,
    }
}

impl TestApp {
    /// Returns the status and JSON body, checking that the body is declared as JSON.
    async fn send(&self, request: Request<Body>) -> (StatusCode, Value) {
        let response = self.router.clone().oneshot(request).await.unwrap();
        let status = response.status();
        assert_eq!(
            response.headers()[header::CONTENT_TYPE],
            "application/json",
            "{status}"
        );
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (status, serde_json::from_slice(&body).unwrap())
    }

    async fn request(&self, method: &str, uri: &str) -> (StatusCode, Value) {
        let request = Request::builder()
            .method(method)
            .uri(uri)
            .body(Body::empty())
            .unwrap();
        self.send(request).await
    }

    async fn post(&self, content_type: Option<&str>, body: String) -> (StatusCode, Value) {
        let mut request = Request::builder().method("POST").uri("/tasks");
        if let Some(value) = content_type {
            request = request.header(header::CONTENT_TYPE, value);
        }
        self.send(request.body(Body::from(body)).unwrap()).await
    }

    async fn create(&self, body: Value) -> (StatusCode, Value) {
        self.post(Some("application/json"), body.to_string()).await
    }

    async fn list(&self) -> Value {
        let (status, body) = self.request("GET", "/tasks").await;
        assert_eq!(status, StatusCode::OK);
        body
    }

    /// Asserts a 400 with only an `error` string, and that nothing was stored.
    async fn assert_rejected(&self, content_type: Option<&str>, body: String) -> String {
        let label: String = body.chars().take(80).collect();
        let (status, response) = self.post(content_type, body).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{label}: {response}");
        assert_eq!(self.list().await, json!([]), "{label}");
        error_message(&response)
    }
}

fn error_message(body: &Value) -> String {
    let object = body.as_object().unwrap();
    assert_eq!(object.len(), 1, "{body}");
    object["error"].as_str().unwrap().to_owned()
}

// User Story 1: acceptance scenarios 1 to 5 and 9

#[tokio::test]
async fn creating_with_only_a_title_applies_the_defaults() {
    let app = test_app().await;

    let (status, task) = app.create(json!({ "title": "Write report" })).await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(
        task,
        json!({
            "id": 1,
            "title": "Write report",
            "description": null,
            "completed": false,
            "created_at": task["created_at"],
            "updated_at": task["created_at"]
        })
    );
    let created_at = task["created_at"].as_str().unwrap();
    assert_eq!(created_at.len(), "2026-12-29T08:15:30.123456Z".len());
    assert!(created_at.ends_with('Z'), "{created_at}");
}

#[tokio::test]
async fn creating_with_all_fields_keeps_their_values() {
    let app = test_app().await;

    let (status, task) = app
        .create(json!({ "title": "A", "description": "B", "completed": true }))
        .await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task["title"], "A");
    assert_eq!(task["description"], "B");
    assert_eq!(task["completed"], true);
}

#[tokio::test]
async fn listing_returns_every_task() {
    let app = test_app().await;
    assert_eq!(app.list().await, json!([]));

    let (_, first) = app.create(json!({ "title": "Same title" })).await;
    let (_, second) = app.create(json!({ "title": "Same title" })).await;

    assert_eq!(app.list().await, json!([first, second]));
}

#[tokio::test]
async fn listing_is_ordered_by_creation_time_then_id() {
    let app = test_app().await;
    for created_at in [30_i64, 10, 10, 20] {
        sqlx::query("INSERT INTO tasks (title, created_at, updated_at) VALUES ('a', ?, ?)")
            .bind(created_at)
            .bind(created_at)
            .execute(&app.pool)
            .await
            .unwrap();
    }

    let ids: Vec<i64> = app
        .list()
        .await
        .as_array()
        .unwrap()
        .iter()
        .map(|task| task["id"].as_i64().unwrap())
        .collect();

    assert_eq!(ids, [2, 3, 4, 1]);
}

#[tokio::test]
async fn retrieving_returns_the_created_task() {
    let app = test_app().await;
    app.create(json!({ "title": "other" })).await;
    let (_, created) = app
        .create(json!({ "title": "wanted", "description": "d" }))
        .await;

    let uri = format!("/tasks/{}", created["id"]);
    let (status, task) = app.request("GET", &uri).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(task, created);
    assert_eq!(task.as_object().unwrap().len(), 6);
}

#[tokio::test]
async fn retrieving_a_nonexistent_task_is_404() {
    let app = test_app().await;
    app.create(json!({ "title": "a" })).await;

    for uri in ["/tasks/2", "/tasks/9223372036854775807"] {
        let (status, body) = app.request("GET", uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body, json!({ "error": "not found" }));
    }
}

#[tokio::test]
async fn created_at_is_the_current_utc_time_in_microseconds() {
    let app = test_app().await;
    let mut readings = Vec::new();

    for _ in 0..5 {
        let before = Utc::now().timestamp_micros();
        let (_, task) = app.create(json!({ "title": "a" })).await;
        let after = Utc::now().timestamp_micros();

        let text = task["created_at"].as_str().unwrap();
        let created_at = DateTime::parse_from_rfc3339(text).unwrap();
        // Exactly six fraction digits and a `Z` suffix.
        assert_eq!(
            created_at
                .with_timezone(&Utc)
                .to_rfc3339_opts(SecondsFormat::Micros, true),
            text
        );
        let micros = created_at.timestamp_micros();
        assert!(
            (before..=after).contains(&micros),
            "{before} <= {micros} <= {after}"
        );
        assert_eq!(task["updated_at"], task["created_at"]);
        readings.push(micros);
    }

    // Not merely milliseconds written with six digits.
    assert!(
        readings.iter().any(|micros| micros % 1_000 != 0),
        "{readings:?}"
    );
}

// Scenarios 6 to 8 and related invalid input

#[tokio::test]
async fn a_missing_or_blank_title_is_rejected_by_name() {
    let app = test_app().await;
    let bodies = [
        json!({}),
        json!({ "description": "d" }),
        json!({ "title": "" }),
        json!({ "title": "  \t\n" }),
        json!({ "title": "\u{a0}\u{2003}\u{3000}" }),
    ];
    for body in bodies {
        let message = app
            .assert_rejected(Some("application/json"), body.to_string())
            .await;
        assert!(message.contains("title"), "{body}: {message}");
    }
}

#[tokio::test]
async fn malformed_and_wrongly_typed_bodies_are_rejected() {
    let app = test_app().await;
    let bodies = [
        "",
        "{",
        "not json",
        r#"["a"]"#,
        r#"["a", null, false]"#,
        "null",
        r#"{"title":"a"} trailing"#,
        r#"{"title":null}"#,
        r#"{"title":1}"#,
        r#"{"title":"a","description":1}"#,
        r#"{"title":"a","completed":null}"#,
        r#"{"title":"a","completed":"true"}"#,
        r#"{"title":"a","completed":1}"#,
        r#"{"title":"a","title":"b"}"#,
        r#"{"title":"a","description":null,"description":"b"}"#,
    ];
    for body in bodies {
        app.assert_rejected(Some("application/json"), body.to_owned())
            .await;
    }
}

#[tokio::test]
async fn unknown_and_system_fields_are_rejected() {
    let app = test_app().await;
    for field in ["id", "created_at", "updated_at", "priority", "Title"] {
        let body = format!(r#"{{"title":"a","{field}":1}}"#);
        app.assert_rejected(Some("application/json"), body).await;
    }
}

#[tokio::test]
async fn a_missing_or_non_json_content_type_is_rejected() {
    let app = test_app().await;
    for content_type in [None, Some("text/plain"), Some("application/xml")] {
        app.assert_rejected(content_type, r#"{"title":"a"}"#.to_owned())
            .await;
    }
}

#[tokio::test]
async fn parser_error_messages_stay_within_200_characters() {
    let app = test_app().await;
    let body = json!({ "title": "a", "é".repeat(5_000): 1 }).to_string();

    let message = app.assert_rejected(Some("application/json"), body).await;

    assert!(message.chars().count() <= 200);
}

#[tokio::test]
async fn null_or_empty_description_is_accepted() {
    let app = test_app().await;

    let (status, task) = app
        .create(json!({ "title": "a", "description": null }))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task["description"], Value::Null);

    let (status, task) = app.create(json!({ "title": "a", "description": "" })).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task["description"], "");
}

#[tokio::test]
async fn length_limits_count_characters_not_bytes() {
    let app = test_app().await;
    let title = "é".repeat(200);
    let description = "😀".repeat(2_000);

    for body in [
        json!({ "title": "é".repeat(201) }),
        json!({ "title": format!(" {title}") }),
        json!({ "title": "a", "description": "😀".repeat(2_001) }),
    ] {
        app.assert_rejected(Some("application/json"), body.to_string())
            .await;
    }

    let (status, task) = app
        .create(json!({ "title": title, "description": description }))
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(task["title"], title);
    assert_eq!(task["description"], description);
}

#[tokio::test]
async fn text_is_stored_exactly_as_sent() {
    let app = test_app().await;
    let title = "  Robert'); DROP TABLE tasks;--\u{0}end  ";

    let (status, created) = app.create(json!({ "title": title })).await;

    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(created["title"], title);
    assert_eq!(app.list().await, json!([created]));
}

#[tokio::test]
async fn invalid_ids_are_400() {
    let app = test_app().await;
    for id in ["0", "-1", "+1", "abc", "1.5", "9223372036854775808"] {
        let (status, body) = app.request("GET", &format!("/tasks/{id}")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{id}");
        error_message(&body);
    }
}

// User Story 2: update a task

impl TestApp {
    async fn put(
        &self,
        uri: &str,
        content_type: Option<&str>,
        body: String,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder().method("PUT").uri(uri);
        if let Some(value) = content_type {
            request = request.header(header::CONTENT_TYPE, value);
        }
        self.send(request.body(Body::from(body)).unwrap()).await
    }

    async fn update(&self, task: &Value, body: Value) -> (StatusCode, Value) {
        let uri = format!("/tasks/{}", task["id"]);
        self.put(&uri, Some("application/json"), body.to_string())
            .await
    }

    async fn existing_task(&self) -> Value {
        let (status, task) = self
            .create(json!({ "title": "Title", "description": "Description" }))
            .await;
        assert_eq!(status, StatusCode::CREATED);
        task
    }

    /// Asserts a 400 and that the task is identical, including `updated_at`.
    async fn assert_update_rejected(
        &self,
        task: &Value,
        content_type: Option<&str>,
        body: &str,
    ) -> String {
        let label: String = body.chars().take(80).collect();
        let uri = format!("/tasks/{}", task["id"]);
        let (status, response) = self.put(&uri, content_type, body.to_owned()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{label}: {response}");
        assert_eq!(self.list().await, json!([task]), "{label}");
        error_message(&response)
    }
}

/// The task with some fields replaced, taking the new `updated_at` from `after`.
fn changed(before: &Value, after: &Value, fields: Value) -> Value {
    let mut expected = before.clone();
    for (name, value) in fields.as_object().unwrap() {
        expected[name] = value.clone();
    }
    expected["updated_at"] = after["updated_at"].clone();
    expected
}

/// Timestamps share one fixed-width format, so they order as text.
fn assert_advanced(before: &Value, after: &Value) {
    let old = before["updated_at"].as_str().unwrap();
    let new = after["updated_at"].as_str().unwrap();
    assert!(new > old, "{new} is not after {old}");
}

#[tokio::test]
async fn updating_one_field_keeps_the_others() {
    let app = test_app().await;
    let task = app.existing_task().await;

    for fields in [
        json!({ "completed": true }),
        json!({ "title": "New title" }),
        json!({ "description": "New description" }),
        json!({ "completed": false }),
    ] {
        let current = app.list().await[0].clone();

        let (status, updated) = app.update(&task, fields.clone()).await;

        assert_eq!(status, StatusCode::OK, "{fields}");
        assert_eq!(updated, changed(&current, &updated, fields));
        assert_advanced(&current, &updated);
        assert_eq!(app.list().await, json!([updated]));
    }
}

#[tokio::test]
async fn updating_several_fields_changes_only_that_task() {
    let app = test_app().await;
    let task = app.existing_task().await;
    let other = app.existing_task().await;
    let fields = json!({ "title": "T2", "description": "D2" });

    let (status, updated) = app.update(&task, fields.clone()).await;

    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated, changed(&task, &updated, fields));
    assert_eq!(app.list().await, json!([updated, other]));
}

#[tokio::test]
async fn a_null_description_clears_it_and_an_empty_one_is_kept() {
    let app = test_app().await;
    let task = app.existing_task().await;

    for value in [Value::Null, json!(""), Value::Null] {
        let (status, updated) = app.update(&task, json!({ "description": value })).await;

        assert_eq!(status, StatusCode::OK);
        assert_eq!(updated["description"], value);
        assert_eq!(updated["title"], task["title"]);
    }
}

#[tokio::test]
async fn resending_current_values_still_advances_updated_at() {
    let app = test_app().await;
    let task = app.existing_task().await;
    let same = json!({ "title": "Title", "description": "Description", "completed": false });
    let mut previous = task.clone();

    for _ in 0..3 {
        let (status, updated) = app.update(&task, same.clone()).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(updated, changed(&task, &updated, json!({})));
        assert_advanced(&previous, &updated);
        previous = updated;
    }
}

#[tokio::test]
async fn updating_a_nonexistent_task_is_404_and_creates_nothing() {
    let app = test_app().await;
    let task = app.existing_task().await;

    for uri in ["/tasks/2", "/tasks/9223372036854775807"] {
        let (status, body) = app
            .put(uri, Some("application/json"), r#"{"title":"x"}"#.to_owned())
            .await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body, json!({ "error": "not found" }));
    }
    assert_eq!(app.list().await, json!([task]));
}

#[tokio::test]
async fn invalid_updates_leave_the_task_unchanged() {
    let app = test_app().await;
    let task = app.existing_task().await;
    let bodies = [
        "",
        "{",
        "null",
        r#"["a"]"#,
        "{}",
        r#"{"title":""}"#,
        r#"{"title":" \u3000 "}"#,
        r#"{"title":null}"#,
        r#"{"title":1}"#,
        r#"{"description":1}"#,
        r#"{"completed":null}"#,
        r#"{"completed":"true"}"#,
        r#"{"title":"a","title":"b"}"#,
        r#"{"description":null,"description":"b"}"#,
        r#"{"id":1}"#,
        r#"{"title":"new","id":2}"#,
        r#"{"title":"new","created_at":"2000-01-01T00:00:00.000000Z"}"#,
        r#"{"completed":true,"updated_at":"2000-01-01T00:00:00.000000Z"}"#,
        r#"{"completed":true,"priority":1}"#,
        // One valid and one invalid field: nothing is applied.
        r#"{"completed":true,"title":" "}"#,
    ];
    for body in bodies {
        app.assert_update_rejected(&task, Some("application/json"), body)
            .await;
    }
    for content_type in [None, Some("text/plain")] {
        app.assert_update_rejected(&task, content_type, r#"{"title":"a"}"#)
            .await;
    }
}

#[tokio::test]
async fn update_length_limits_count_characters() {
    let app = test_app().await;
    let task = app.existing_task().await;
    let title = "é".repeat(200);
    let description = "😀".repeat(2_000);

    for body in [
        json!({ "title": "é".repeat(201) }),
        json!({ "description": "😀".repeat(2_001) }),
    ] {
        app.assert_update_rejected(&task, Some("application/json"), &body.to_string())
            .await;
    }

    let (status, updated) = app
        .update(&task, json!({ "title": title, "description": description }))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["title"], title);
    assert_eq!(updated["description"], description);
}

/// The ID is checked first, then the body, then whether the task exists.
#[tokio::test]
async fn update_checks_run_in_the_contract_order() {
    let app = test_app().await;
    let json_type = Some("application/json");
    let oversize = json!({ "description": "a".repeat(2 * 1024 * 1024) }).to_string();

    for id in ["0", "-1", "abc", "9223372036854775808"] {
        let (status, body) = app
            .put(&format!("/tasks/{id}"), json_type, "{".to_owned())
            .await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{id}");
        assert!(error_message(&body).contains("task ID"), "{body}");
    }
    for body in ["{", "{}", r#"{"title":" "}"#, r#"{"id":1}"#] {
        let (status, response) = app.put("/tasks/99", json_type, body.to_owned()).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{body}: {response}");
    }
    let (status, body) = app.put("/tasks/99", json_type, oversize).await;
    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(body, json!({ "error": "request body too large" }));
}

#[tokio::test]
async fn a_database_failure_during_update_is_500() {
    let app = test_app().await;
    let task = app.existing_task().await;
    app.pool.close().await;

    let (status, body) = app.update(&task, json!({ "completed": true })).await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, json!({ "error": "internal server error" }));
}

/// Takes about five seconds, the busy timeout.
#[tokio::test]
async fn a_failed_update_commit_is_500_and_changes_nothing() {
    let app = test_app().await;
    let task = app.existing_task().await;
    let mut reader = SqliteConnection::connect(&app.url).await.unwrap();
    sqlx::raw_sql("BEGIN; SELECT count(*) FROM tasks")
        .execute(&mut reader)
        .await
        .unwrap();

    let (status, body) = app.update(&task, json!({ "title": "blocked" })).await;

    sqlx::raw_sql("COMMIT").execute(&mut reader).await.unwrap();
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body, json!({ "error": "internal server error" }));
    assert_eq!(app.list().await, json!([task]));
}

// User Story 3: delete a task

/// Asserts a 204 with no body.
async fn assert_deleted(app: &TestApp, uri: &str) {
    let (status, _, body) = raw(app, "DELETE", uri).await;
    assert_eq!(status, StatusCode::NO_CONTENT, "{uri}");
    assert!(body.is_empty(), "{uri}");
}

#[tokio::test]
async fn deleting_a_task_removes_only_that_task() {
    let app = test_app().await;
    let (_, task) = app.create(json!({ "title": "a" })).await;
    let (_, other) = app.create(json!({ "title": "b" })).await;
    let uri = format!("/tasks/{}", task["id"]);

    assert_deleted(&app, &uri).await;

    let (status, body) = app.request("GET", &uri).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body, json!({ "error": "not found" }));
    assert_eq!(app.list().await, json!([other]));
    let (status, _) = app.update(&task, json!({ "completed": true })).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn deleting_a_missing_or_already_deleted_task_is_404() {
    let app = test_app().await;
    let (_, task) = app.create(json!({ "title": "a" })).await;
    let (_, other) = app.create(json!({ "title": "b" })).await;
    let uri = format!("/tasks/{}", task["id"]);
    assert_deleted(&app, &uri).await;

    for uri in [uri.as_str(), "/tasks/99", "/tasks/9223372036854775807"] {
        let (status, body) = app.request("DELETE", uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(body, json!({ "error": "not found" }));
    }
    assert_eq!(app.list().await, json!([other]));
}

#[tokio::test]
async fn deleting_with_an_invalid_id_is_400_and_deletes_nothing() {
    let app = test_app().await;
    let (_, task) = app.create(json!({ "title": "a" })).await;

    for id in ["0", "-1", "+1", "1.0", "abc", "9223372036854775808"] {
        let (status, body) = app.request("DELETE", &format!("/tasks/{id}")).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{id}");
        assert!(error_message(&body).contains("task ID"), "{body}");
    }
    assert_eq!(app.list().await, json!([task]));
}

#[tokio::test]
async fn a_deleted_id_is_not_reused() {
    let app = test_app().await;
    let (_, task) = app.create(json!({ "title": "a" })).await;
    assert_deleted(&app, &format!("/tasks/{}", task["id"])).await;

    let (_, next) = app.create(json!({ "title": "b" })).await;

    assert!(next["id"].as_i64().unwrap() > task["id"].as_i64().unwrap());
}

#[tokio::test]
async fn a_database_failure_during_delete_is_500() {
    let app = test_app().await;
    app.pool.close().await;

    let (status, body) = app.request("DELETE", "/tasks/1").await;

    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, json!({ "error": "internal server error" }));
}

/// Takes about five seconds, the busy timeout.
#[tokio::test]
async fn a_failed_delete_commit_is_500_and_keeps_the_task() {
    let app = test_app().await;
    let (_, task) = app.create(json!({ "title": "a" })).await;
    let mut reader = SqliteConnection::connect(&app.url).await.unwrap();
    sqlx::raw_sql("BEGIN; SELECT count(*) FROM tasks")
        .execute(&mut reader)
        .await
        .unwrap();

    let (status, body) = app.request("DELETE", "/tasks/1").await;

    sqlx::raw_sql("COMMIT").execute(&mut reader).await.unwrap();
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{body}");
    assert_eq!(body, json!({ "error": "internal server error" }));
    assert_eq!(app.list().await, json!([task]));
}

// Error responses from the router

/// Code review L3: checked on the registered application routes.
#[tokio::test]
async fn unsupported_methods_on_task_routes_are_405() {
    let app = test_app().await;
    let (_, task) = app.create(json!({ "title": "a" })).await;

    // Methods that the contract never supports on the route.
    for (method, uri) in [
        ("PATCH", "/tasks"),
        ("PUT", "/tasks"),
        ("DELETE", "/tasks"),
        ("PATCH", "/tasks/1"),
        ("POST", "/tasks/1"),
    ] {
        let (status, body) = app.request(method, uri).await;
        assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED, "{method} {uri}");
        assert_eq!(body, json!({ "error": "method not allowed" }));
    }
    assert_eq!(app.list().await, json!([task]));
}

#[tokio::test]
async fn a_body_over_two_megabytes_is_413() {
    let app = test_app().await;
    let body = json!({ "title": "a", "description": "a".repeat(2 * 1024 * 1024) }).to_string();

    let (status, response) = app.post(Some("application/json"), body).await;

    assert_eq!(status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(response, json!({ "error": "request body too large" }));
    assert_eq!(app.list().await, json!([]));
}

#[tokio::test]
async fn a_database_failure_is_500_without_internal_detail() {
    let app = test_app().await;
    app.pool.close().await;
    let expected = json!({ "error": "internal server error" });

    for uri in ["/tasks", "/tasks/1"] {
        let (status, body) = app.request("GET", uri).await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR, "{uri}");
        assert_eq!(body, expected);
    }
    let (status, body) = app.create(json!({ "title": "a" })).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body, expected);
}

/// Code review H1. A read transaction elsewhere lets the insert run but blocks its commit.
///
/// Takes about five seconds, the busy timeout.
#[tokio::test]
async fn a_failed_commit_is_500_and_stores_nothing() {
    let app = test_app().await;
    let mut reader = SqliteConnection::connect(&app.url).await.unwrap();
    sqlx::raw_sql("BEGIN; SELECT count(*) FROM tasks")
        .execute(&mut reader)
        .await
        .unwrap();

    let (status, body) = app.create(json!({ "title": "blocked" })).await;

    sqlx::raw_sql("COMMIT").execute(&mut reader).await.unwrap();
    let stored = app.list().await;
    assert_eq!(
        status,
        StatusCode::INTERNAL_SERVER_ERROR,
        "stored: {stored}; response: {body}"
    );
    assert_eq!(body, json!({ "error": "internal server error" }));
    assert_eq!(stored, json!([]));

    // The connection that failed is usable again.
    let (status, task) = app.create(json!({ "title": "after" })).await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(app.list().await, json!([task]));
}

/// Status, headers and body, without requiring the body to be JSON.
async fn raw(app: &TestApp, method: &str, uri: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .body(Body::empty())
        .unwrap();
    let response = app.router.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let body = to_bytes(body, usize::MAX).await.unwrap();
    (parts.status, parts.headers, body.to_vec())
}

async fn assert_head_matches_get(app: &TestApp, uri: &str, expected: StatusCode) {
    let (get_status, get_headers, get_body) = raw(app, "GET", uri).await;
    let (status, headers, body) = raw(app, "HEAD", uri).await;

    assert_eq!(get_status, expected, "{uri}");
    assert!(!get_body.is_empty(), "{uri}");
    assert_eq!(status, get_status, "{uri}");
    assert_eq!(headers, get_headers, "{uri}");
    assert!(body.is_empty(), "{uri}: {body:?}");
}

#[tokio::test]
async fn head_matches_get_without_a_body() {
    let app = test_app().await;
    app.create(json!({ "title": "a" })).await;

    for (uri, status) in [
        ("/tasks", StatusCode::OK),
        ("/tasks/1", StatusCode::OK),
        ("/tasks/2", StatusCode::NOT_FOUND),
        ("/tasks/abc", StatusCode::BAD_REQUEST),
        ("/nope", StatusCode::NOT_FOUND),
    ] {
        assert_head_matches_get(&app, uri, status).await;
    }

    app.pool.close().await;
    for uri in ["/tasks", "/tasks/1"] {
        assert_head_matches_get(&app, uri, StatusCode::INTERNAL_SERVER_ERROR).await;
    }
}

#[tokio::test]
async fn unknown_route_returns_404_in_the_error_shape() {
    let app = test_app().await;
    for (method, uri) in [("GET", "/nope"), ("POST", "/nope/1"), ("GET", "/tasks/")] {
        let (status, body) = app.request(method, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{method} {uri}");
        assert_eq!(body, json!({ "error": "not found" }));
    }
}

// Startup

/// Runs the program and returns its exit status and stderr.
///
/// Returns `None` if it is still running at the deadline, after killing it.
fn run_program(
    directory: &Path,
    database_url: &str,
    deadline: Duration,
) -> Option<(ExitStatus, String)> {
    let mut child = Command::new(env!("CARGO_BIN_EXE_task-manager"))
        .current_dir(directory)
        .env("DATABASE_URL", database_url)
        .env("BIND_ADDR", "127.0.0.1:0")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        if started.elapsed() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            return None;
        }
        thread::sleep(Duration::from_millis(20));
    };

    let mut stderr = String::new();
    child
        .stderr
        .take()
        .unwrap()
        .read_to_string(&mut stderr)
        .unwrap();
    Some((status, stderr))
}

fn assert_startup_fails(directory: &Path, database_url: &str) {
    let (status, stderr) = run_program(directory, database_url, Duration::from_secs(10))
        .unwrap_or_else(|| panic!("still running with DATABASE_URL={database_url:?}"));
    assert!(!status.success());
    assert!(stderr.starts_with("error:"), "{stderr}");
}

#[test]
fn startup_fails_with_nonzero_exit_for_an_unusable_database() {
    let dir = tempfile::tempdir().unwrap();
    assert_startup_fails(dir.path(), "sqlite:missing/test.db");
}

#[test]
fn startup_fails_with_nonzero_exit_for_an_empty_database_url() {
    let dir = tempfile::tempdir().unwrap();
    assert_startup_fails(dir.path(), "");
}

#[test]
fn a_program_that_keeps_running_is_stopped_at_the_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let result = run_program(dir.path(), "sqlite:test.db", Duration::from_secs(2));
    assert!(result.is_none(), "{result:?}");
}
