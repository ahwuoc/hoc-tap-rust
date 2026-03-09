use crate::middlewares::auth_middleware::{authenticate, policy_guard};
use crate::state::AppState;
use axum::{Router, middleware, routing::get};
use std::sync::Arc;

pub fn user_routes(state: Arc<AppState>) -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/{id}/permission",
            get(crate::handlers::user_handler::read_user_permission),
        )
        .route_layer(middleware::from_fn_with_state(state.clone(), policy_guard))
        .route_layer(middleware::from_fn(authenticate))
}
