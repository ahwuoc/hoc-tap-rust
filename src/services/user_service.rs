use crate::repositories::user_repository::UserRepository;
use async_trait::async_trait;
use std::sync::Arc;

#[async_trait]
pub trait UserService: Send + Sync {
    async fn get_user_permissions(&self, user_id: &str) -> anyhow::Result<Vec<String>>;
}

pub struct UserServiceImpl {
    user_repo: Arc<dyn UserRepository>,
}

impl UserServiceImpl {
    pub fn new(user_repo: Arc<dyn UserRepository>) -> Self {
        Self { user_repo }
    }
}

#[async_trait]
impl UserService for UserServiceImpl {
    async fn get_user_permissions(&self, user_id: &str) -> anyhow::Result<Vec<String>> {
        self.user_repo.get_user_permissions(user_id).await
    }
}
