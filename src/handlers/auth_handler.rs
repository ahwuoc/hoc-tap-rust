use crate::dtos::user_dto::{AuthResponse, LoginUserRequest, RegisterUserRequest, UserResponseDto};
use crate::errors::app_error::AppError;
use axum::{Json, extract::State};
use std::sync::Arc;

use crate::state::AppState;

pub async fn register_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegisterUserRequest>,
) -> Result<Json<UserResponseDto>, AppError> {
    let user = state.auth_service.register(req).await?;
    Ok(Json(user))
}

pub async fn login_handler(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginUserRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let auth_res = state.auth_service.login(req).await?;
    Ok(Json(auth_res))
}
