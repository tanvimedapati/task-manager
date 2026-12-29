//! Task Management API.

pub mod db;
pub mod error;
pub mod models;
pub mod routes;

use axum::{Router, routing::get};
use sqlx::SqlitePool;

use crate::error::ApiError;

/// Builds the application router.
pub fn router(pool: SqlitePool) -> Router {
    // Add every route to `routes` before `with_fallbacks`, so that it also gets the 405 response.
    let routes = Router::new()
        .route("/tasks", get(routes::list_tasks).post(routes::create_task))
        .route(
            "/tasks/{id}",
            get(routes::get_task)
                .put(routes::update_task)
                .delete(routes::delete_task),
        );
    with_fallbacks(routes).with_state(pool)
}

/// Gives unknown routes and unsupported methods the common error shape.
///
/// The method fallback only applies to routes that are already registered.
fn with_fallbacks<S>(routes: Router<S>) -> Router<S>
where
    S: Clone + Send + Sync + 'static,
{
    routes
        .fallback(|| async { ApiError::NotFound })
        .method_not_allowed_fallback(|| async { ApiError::MethodNotAllowed })
}

#[cfg(test)]
mod tests {
    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode},
    };
    use tower::ServiceExt;

    use super::*;

    #[tokio::test]
    async fn unsupported_method_on_a_registered_route_is_405() {
        let router: Router = with_fallbacks(Router::new().route("/thing", get(|| async {})));
        let request = Request::builder()
            .method("DELETE")
            .uri("/thing")
            .body(Body::empty())
            .unwrap();

        let response = router.oneshot(request).await.unwrap();

        assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(&body[..], br#"{"error":"method not allowed"}"#);
    }
}
