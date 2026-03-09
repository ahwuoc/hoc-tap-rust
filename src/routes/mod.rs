use axum::{Json, Router, http::StatusCode, response::IntoResponse, routing::get};
use serde_json::json;
use sqlx::MySqlPool;
use std::sync::Arc;
use tower_http::trace::TraceLayer;

use crate::repositories::MySqlRepository;
use crate::services::auth_service::AuthServiceImpl;
use crate::services::policy_service::PolicyServiceImpl;
use crate::services::user_service::UserServiceImpl;
use crate::state::AppState;

pub mod auth_routes;
pub mod user_routes;
pub fn app_routes(pool: MySqlPool) -> Router {
    let repo = Arc::new(MySqlRepository::new(pool.clone()));
    let auth_service = Arc::new(AuthServiceImpl::new(repo.clone()));
    let user_service = Arc::new(UserServiceImpl::new(repo.clone()));
    let policy_service = Arc::new(PolicyServiceImpl::new(repo.clone()));

    let state = Arc::new(AppState::new(
        pool,
        auth_service,
        user_service,
        policy_service,
    ));

    Router::new()
        .route("/health", get(|| async { "OK" }))
        .nest("/users", user_routes::user_routes(state.clone()))
        .nest("/auth", auth_routes::auth_routes())
        .fallback(fallback_handler)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

// method fall back 404 not found endpoin
async fn fallback_handler(uri: axum::http::Uri, method: axum::http::Method) -> impl IntoResponse {
    tracing::warn!("Route not found: {} {}", method, uri);
    (
        StatusCode::NOT_FOUND,
        Json(json!({
            "error": format!("Route not found: {} {}", method, uri),
            "status": 404
        })),
    )
}
