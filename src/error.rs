//! The API's single error type and its JSON responses.

use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug)]
pub enum ApiError {
    /// The request is invalid; the message is shown to the client.
    BadRequest(String),
    NotFound,
    MethodNotAllowed,
    PayloadTooLarge,
    /// An unexpected failure. The cause is logged and never sent to the client.
    Internal(String),
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::Internal(error.to_string())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::BadRequest(message) => (StatusCode::BAD_REQUEST, message),
            Self::NotFound => (StatusCode::NOT_FOUND, "not found".to_owned()),
            Self::MethodNotAllowed => (
                StatusCode::METHOD_NOT_ALLOWED,
                "method not allowed".to_owned(),
            ),
            Self::PayloadTooLarge => (
                StatusCode::PAYLOAD_TOO_LARGE,
                "request body too large".to_owned(),
            ),
            Self::Internal(cause) => {
                eprintln!("internal error: {cause}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal server error".to_owned(),
                )
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

#[cfg(test)]
mod tests {
    use axum::body::to_bytes;
    use serde_json::Value;

    use super::*;

    async fn assert_response(error: ApiError, status: StatusCode, message: &str) {
        let response = error.into_response();
        assert_eq!(response.status(), status);
        assert_eq!(response.headers()["content-type"], "application/json");
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body, json!({ "error": message }));
    }

    #[tokio::test]
    async fn client_errors_map_to_their_status() {
        assert_response(
            ApiError::BadRequest("title must not be blank".to_owned()),
            StatusCode::BAD_REQUEST,
            "title must not be blank",
        )
        .await;
        assert_response(ApiError::NotFound, StatusCode::NOT_FOUND, "not found").await;
        assert_response(
            ApiError::MethodNotAllowed,
            StatusCode::METHOD_NOT_ALLOWED,
            "method not allowed",
        )
        .await;
        assert_response(
            ApiError::PayloadTooLarge,
            StatusCode::PAYLOAD_TOO_LARGE,
            "request body too large",
        )
        .await;
    }

    #[tokio::test]
    async fn internal_errors_hide_their_cause() {
        assert_response(
            ApiError::from(sqlx::Error::PoolClosed),
            StatusCode::INTERNAL_SERVER_ERROR,
            "internal server error",
        )
        .await;
    }
}
