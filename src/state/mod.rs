use crate::services::auth_service::AuthService;
use crate::services::policy_service::PolicyService;
use crate::services::user_service::UserService;
use sqlx::MySqlPool;
use std::sync::Arc;

pub struct AppState {
    pub pool: MySqlPool,
    pub auth_service: Arc<dyn AuthService + Send + Sync>,
    pub user_service: Arc<dyn UserService + Send + Sync>,
    pub policy_service: Arc<dyn PolicyService + Send + Sync>,
}

impl AppState {
    pub fn new(
        pool: MySqlPool,
        auth_service: Arc<dyn AuthService + Send + Sync>,
        user_service: Arc<dyn UserService + Send + Sync>,
        policy_service: Arc<dyn PolicyService + Send + Sync>,
    ) -> Self {
        Self {
            pool,
            auth_service,
            user_service,
            policy_service,
        }
    }
}
