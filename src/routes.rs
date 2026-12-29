//! Request handlers and extractors. Every error is an `ApiError`, so all errors share one shape.

use axum::{
    Json,
    body::Bytes,
    extract::{FromRequest, FromRequestParts, Path, Request, State},
    http::{HeaderMap, StatusCode, header, request::Parts},
};
use serde::de::DeserializeOwned;
use sqlx::SqlitePool;

use crate::{
    db,
    error::ApiError,
    models::{CreateTask, Task, UpdateTask},
};

/// Parser messages can repeat client input, so they are cut to this many characters.
const MAX_PARSER_MESSAGE_CHARS: usize = 200;

/// `POST /tasks`
pub async fn create_task(
    State(pool): State<SqlitePool>,
    JsonBody(request): JsonBody<CreateTask>,
) -> Result<(StatusCode, Json<Task>), ApiError> {
    request
        .validate()
        .map_err(|message| ApiError::BadRequest(message.to_owned()))?;
    let task = db::insert_task(&pool, &request).await?;
    Ok((StatusCode::CREATED, Json(task)))
}

/// `GET /tasks`
pub async fn list_tasks(State(pool): State<SqlitePool>) -> Result<Json<Vec<Task>>, ApiError> {
    Ok(Json(db::list_tasks(&pool).await?))
}

/// `GET /tasks/{id}`
pub async fn get_task(
    State(pool): State<SqlitePool>,
    TaskId(id): TaskId,
) -> Result<Json<Task>, ApiError> {
    let task = db::find_task(&pool, id).await?;
    task.map(Json).ok_or(ApiError::NotFound)
}

/// `PUT /tasks/{id}`: a partial update.
///
/// The extractor order gives the contract's check order: ID, body, then existence.
pub async fn update_task(
    State(pool): State<SqlitePool>,
    TaskId(id): TaskId,
    JsonBody(changes): JsonBody<UpdateTask>,
) -> Result<Json<Task>, ApiError> {
    changes
        .validate()
        .map_err(|message| ApiError::BadRequest(message.to_owned()))?;
    let task = db::update_task(&pool, id, &changes).await?;
    task.map(Json).ok_or(ApiError::NotFound)
}

/// `DELETE /tasks/{id}`
pub async fn delete_task(
    State(pool): State<SqlitePool>,
    TaskId(id): TaskId,
) -> Result<StatusCode, ApiError> {
    if db::delete_task(&pool, id).await? {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(ApiError::NotFound)
    }
}

/// A JSON object body.
///
/// Checked in order: size (413), content type, JSON object, then fields (all 400).
pub struct JsonBody<T>(pub T);

impl<T, S> FromRequest<S> for JsonBody<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(request: Request, state: &S) -> Result<Self, Self::Rejection> {
        let is_json = has_json_content_type(request.headers());

        // `Bytes` applies Axum's default body limit of 2 MB.
        let body = Bytes::from_request(request, state)
            .await
            .map_err(|rejection| {
                if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
                    ApiError::PayloadTooLarge
                } else {
                    ApiError::BadRequest("could not read request body".to_owned())
                }
            })?;

        if !is_json {
            return Err(ApiError::BadRequest(
                "Content-Type must be application/json".to_owned(),
            ));
        }

        // Serde would otherwise accept an array as a struct, matching fields by position.
        if body.trim_ascii_start().first() != Some(&b'{') {
            return Err(ApiError::BadRequest(
                "request body must be a JSON object".to_owned(),
            ));
        }

        serde_json::from_slice(&body)
            .map(Self)
            .map_err(|error| invalid_body(&error))
    }
}

fn invalid_body(error: &serde_json::Error) -> ApiError {
    let message = format!("invalid request body: {error}");
    ApiError::BadRequest(message.chars().take(MAX_PARSER_MESSAGE_CHARS).collect())
}

fn has_json_content_type(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|essence| essence.trim().eq_ignore_ascii_case("application/json"))
}

/// The `{id}` path segment: ASCII digits forming a positive 64-bit integer.
pub struct TaskId(pub i64);

impl<S: Send + Sync> FromRequestParts<S> for TaskId {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let Path(raw) = Path::<String>::from_request_parts(parts, state)
            .await
            .map_err(|_| invalid_id())?;
        parse_id(&raw).map(Self).ok_or_else(invalid_id)
    }
}

fn invalid_id() -> ApiError {
    ApiError::BadRequest("task ID must be a positive integer".to_owned())
}

fn parse_id(raw: &str) -> Option<i64> {
    // `i64::from_str` alone would also accept a leading `+` or `-`.
    if !raw.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    raw.parse().ok().filter(|id| *id > 0)
}

#[cfg(test)]
mod tests {
    use axum::{Router, body::Body, response::IntoResponse, routing::get};
    use serde::Deserialize;
    use tower::ServiceExt;

    use super::*;

    #[derive(Debug, Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Sample {
        name: String,
    }

    async fn extract(
        content_type: Option<&str>,
        body: impl Into<Body>,
    ) -> Result<String, ApiError> {
        let mut request = Request::builder().method("POST").uri("/");
        if let Some(value) = content_type {
            request = request.header(header::CONTENT_TYPE, value);
        }
        let request = request.body(body.into()).unwrap();
        JsonBody::<Sample>::from_request(request, &())
            .await
            .map(|JsonBody(sample)| sample.name)
    }

    fn status(result: Result<String, ApiError>) -> StatusCode {
        result.unwrap_err().into_response().status()
    }

    #[tokio::test]
    async fn accepts_a_json_object() {
        for content_type in ["application/json", "Application/JSON; charset=utf-8"] {
            let name = extract(Some(content_type), " \n{\"name\":\"a\"}").await;
            assert_eq!(name.unwrap(), "a");
        }
    }

    #[tokio::test]
    async fn rejects_missing_or_wrong_content_type() {
        for content_type in [None, Some("text/plain"), Some("application/problem+json")] {
            let result = extract(content_type, r#"{"name":"a"}"#).await;
            assert_eq!(status(result), StatusCode::BAD_REQUEST, "{content_type:?}");
        }
    }

    #[tokio::test]
    async fn rejects_invalid_bodies() {
        let bodies = [
            "",
            "{",
            r#"["a"]"#,
            r#""a""#,
            "null",
            "{}",
            r#"{"name":1}"#,
            r#"{"name":"a","extra":1}"#,
            r#"{"name":"a","name":"b"}"#,
            r#"{"name":"a"} trailing"#,
        ];
        for body in bodies {
            let result = extract(Some("application/json"), body).await;
            assert_eq!(status(result), StatusCode::BAD_REQUEST, "{body}");
        }
    }

    #[tokio::test]
    async fn rejects_a_body_over_two_megabytes_before_other_checks() {
        for content_type in [Some("application/json"), Some("text/plain")] {
            let result = extract(content_type, vec![b' '; 2 * 1024 * 1024 + 1]).await;
            assert_eq!(status(result), StatusCode::PAYLOAD_TOO_LARGE);
        }
    }

    #[tokio::test]
    async fn parser_messages_are_at_most_200_characters() {
        let long = "é".repeat(10_000);
        for body in [
            format!(r#"{{"{long}":1}}"#),
            format!(r#"{{"name":"a","{long}":1}}"#),
            format!(r#"{{"name":{{"{long}":1}}}}"#),
        ] {
            let error = extract(Some("application/json"), body).await.unwrap_err();
            let ApiError::BadRequest(message) = error else {
                panic!("expected a 400, got {error:?}");
            };
            assert!(message.starts_with("invalid request body: "), "{message}");
            assert!(
                message.chars().count() <= 200,
                "{}",
                message.chars().count()
            );
        }
    }

    #[tokio::test]
    async fn a_long_wrongly_typed_value_is_cut_off() {
        #[derive(Debug, Deserialize)]
        struct Flag {
            #[allow(dead_code)] // Only deserialization is exercised.
            flag: bool,
        }
        let request = Request::builder()
            .method("POST")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(format!(
                r#"{{"flag":"{}"}}"#,
                "é".repeat(10_000)
            )))
            .unwrap();

        let result = JsonBody::<Flag>::from_request(request, &()).await;

        let Err(ApiError::BadRequest(message)) = result.map(|_| ()) else {
            panic!("expected a 400");
        };
        assert_eq!(message.chars().count(), 200);
    }

    #[test]
    fn parses_only_positive_decimal_ids() {
        assert_eq!(parse_id("1"), Some(1));
        assert_eq!(parse_id("9223372036854775807"), Some(i64::MAX));
        for raw in [
            "",
            "0",
            "-1",
            "+1",
            "1.5",
            "abc",
            " 1",
            "٣",
            "9223372036854775808",
        ] {
            assert_eq!(parse_id(raw), None, "{raw:?}");
        }
    }

    #[tokio::test]
    async fn id_extractor_reads_the_path() {
        let router: Router = Router::new().route(
            "/items/{id}",
            get(|TaskId(id): TaskId| async move { id.to_string() }),
        );
        for (uri, expected) in [
            ("/items/7", StatusCode::OK),
            ("/items/x", StatusCode::BAD_REQUEST),
            ("/items/%FF", StatusCode::BAD_REQUEST),
        ] {
            let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
            let response = router.clone().oneshot(request).await.unwrap();
            assert_eq!(response.status(), expected, "{uri}");
        }
    }
}
