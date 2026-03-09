use crate::errors::app_error::AppError;
use bcrypt::{DEFAULT_COST, hash, verify};

pub fn hash_password(password: &str) -> Result<String, AppError> {
    hash(password, DEFAULT_COST)
        .map_err(|e| AppError::Internal(format!("Lỗi khi hash mật khẩu: {}", e)))
}

pub fn verify_password(password: &str, hashed: &str) -> Result<bool, AppError> {
    verify(password, hashed).map_err(|e| {
        let text = format!("Lỗi khi kiểm tra mật khẩu: {}", e);
        println!("{:?}", text);
        AppError::Internal(text)
    })
}
