use crate::errors::app_error::{AppError, AuthError};
use crate::state::AppState;
use crate::utils::decode_jwt;
use axum::{
    extract::{Request, State},
    http::header,
    middleware::Next,
    response::Response,
};
use std::sync::Arc;

pub async fn authenticate(mut request: Request, next: Next) -> Result<Response, AppError> {
    let auth_header = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .ok_or(AppError::Auth(AuthError::MissingCredentials))?;

    if !auth_header.starts_with("Bearer ") {
        return Err(AppError::Auth(AuthError::InvalidToken));
    }
    let get_token = &auth_header[7..];
    let claims = decode_jwt(get_token)?;
    request.extensions_mut().insert(claims.sub);

    Ok(next.run(request).await)
}

pub async fn have_permission(
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
    required_code: &'static str,
) -> Result<Response, AppError> {
    let user_id = request
        .extensions()
        .get::<String>()
        .ok_or(AppError::Auth(AuthError::MissingCredentials))?;
    let get_user_perm = state.user_service.get_user_permissions(user_id).await?;
    let has_perm = get_user_perm.iter().any(|p| p == required_code);
    if has_perm {
        Ok(next.run(request).await)
    } else {
        Err(AppError::Auth(AuthError::Forbidden))
    }
}

pub async fn policy_guard(
    State(state): State<Arc<AppState>>,
    request: Request,
    next: Next,
) -> Result<Response, AppError> {
    let path = request.uri().path().to_string();
    let method = request.method().to_string();
    let required_permission = state
        .policy_service
        .get_required_permission(&path, &method)
        .await?;

    let permission_code = match required_permission {
        Some(code) => code,
        None => return Ok(next.run(request).await),
    };
    let user_id = request
        .extensions()
        .get::<String>()
        .ok_or(AppError::Auth(AuthError::MissingCredentials))?;
    let user_perms = state.user_service.get_user_permissions(user_id).await?;
    if user_perms.iter().any(|p| p == &permission_code) {
        Ok(next.run(request).await)
    } else {
        tracing::warn!(
            "Access denied: user {} lacks permission '{}' for {} {}",
            user_id,
            permission_code,
            method,
            path
        );
        Err(AppError::Auth(AuthError::Forbidden))
    }
}
