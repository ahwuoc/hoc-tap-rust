use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AuthError {
    #[error("Token không hợp lệ hoặc đã hết hạn")]
    InvalidToken,
    #[error("Thiếu thông tin xác thực")]
    MissingCredentials,
    #[error("Bạn không có quyền thực hiện hành động này")]
    Forbidden,
    #[error("Lỗi hệ thống")]
    InternalServerError,
}

impl AuthError {
    pub fn status_code(&self) -> StatusCode {
        match self {
            Self::InvalidToken | Self::MissingCredentials => StatusCode::UNAUTHORIZED,
            Self::Forbidden => StatusCode::FORBIDDEN,
            Self::InternalServerError => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }
}

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Auth(#[from] AuthError),

    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("{0}")]
    Anyhow(#[from] anyhow::Error),

    #[error("Internal server error: {0}")]
    Internal(String),

    #[error("{0}")]
    BadRequest(String),

    #[error("Resource not found")]
    NotFound,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            Self::Auth(err) => (err.status_code(), err.to_string()),
            Self::Database(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Lỗi cơ sở dữ liệu".to_string(),
            ),
            Self::Anyhow(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Lỗi hệ thống".to_string(),
            ),
            Self::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Lỗi hệ thống".to_string(),
            ),
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg.clone()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "Không tìm thấy tài nguyên".to_string(),
            ),
        };

        let body = Json(json!({
            "error": message,
            "status": status.as_u16()
        }));

        (status, body).into_response()
    }
}
