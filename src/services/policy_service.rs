use async_trait::async_trait;
use std::sync::Arc;

use crate::repositories::policy_repo::PolicyRepository;

#[async_trait]
pub trait PolicyService: Send + Sync {
    async fn get_required_permission(
        &self,
        path: &str,
        method: &str,
    ) -> anyhow::Result<Option<String>>;
}

pub struct PolicyServiceImpl {
    policy_repo: Arc<dyn PolicyRepository>,
}

impl PolicyServiceImpl {
    pub fn new(policy_repo: Arc<dyn PolicyRepository>) -> Self {
        Self { policy_repo }
    }
}

#[async_trait]
impl PolicyService for PolicyServiceImpl {
    async fn get_required_permission(
        &self,
        path: &str,
        method: &str,
    ) -> anyhow::Result<Option<String>> {
        self.policy_repo.get_required_permission(path, method).await
    }
}
