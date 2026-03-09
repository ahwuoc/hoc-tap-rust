use crate::dtos::user_dto::{AuthResponse, LoginUserRequest, RegisterUserRequest, UserResponseDto};
use crate::errors::app_error::{AppError, AuthError};
use crate::models::user::User;
use crate::repositories::user_repository::UserRepository;
use crate::utils::{
    crypto::{hash_password, verify_password},
    encode_jwt,
};
use async_trait::async_trait;
use std::sync::Arc;
use uuid::Uuid;

#[async_trait]
pub trait AuthService: Send + Sync {
    async fn register(&self, req: RegisterUserRequest) -> Result<UserResponseDto, AppError>;
    async fn login(&self, req: LoginUserRequest) -> Result<AuthResponse, AppError>;
}

pub struct AuthServiceImpl {
    user_repo: Arc<dyn UserRepository>,
}
impl AuthServiceImpl {
    pub fn new(user_repo: Arc<dyn UserRepository>) -> Self {
        Self { user_repo }
    }
}

#[async_trait]
impl AuthService for AuthServiceImpl {
    async fn register(&self, req: RegisterUserRequest) -> Result<UserResponseDto, AppError> {
        if let Some(_) = self.user_repo.find_by_username(&req.username).await? {
            return Err(AppError::BadRequest("Username đã tồn tại".to_string()));
        }

        let hashed = hash_password(&req.password)?;

        let user = User {
            id: Uuid::new_v4().to_string(),
            username: req.username,
            email: req.email,
            password_hash: hashed,
            is_active: true,
            created_at: None,
            updated_at: None,
        };

        self.user_repo.create_user(user.clone()).await?;

        Ok(UserResponseDto::from(user))
    }

    async fn login(&self, req: LoginUserRequest) -> Result<AuthResponse, AppError> {
        let user = self
            .user_repo
            .find_by_username(&req.username)
            .await?
            .ok_or(AppError::Auth(AuthError::MissingCredentials))?;

        if !verify_password(&req.password, &user.password_hash)? {
            return Err(AppError::Auth(AuthError::MissingCredentials));
        }

        let token = encode_jwt(user.id.clone(), user.username.clone())?;
        Ok(AuthResponse {
            token,
            user: UserResponseDto::from(user),
        })
    }
}
