use crate::errors::app_error::AppError;
use crate::state::AppState;
use axum::{
    Json,
    extract::{Path, State},
};
use std::sync::Arc;

pub async fn read_user_permission(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
) -> Result<Json<Vec<String>>, AppError> {
    let user_permision = state.user_service.get_user_permissions(&user_id).await?;
    Ok(Json(user_permision))
}
