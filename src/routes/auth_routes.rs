use crate::handlers::auth_handler::{login_handler, register_handler};
use crate::state::AppState;
use axum::{Router, routing::post};
use std::sync::Arc;

pub fn auth_routes() -> Router<Arc<AppState>> {
    Router::new()
        .route("/register", post(register_handler))
        .route("/login", post(login_handler))
}
