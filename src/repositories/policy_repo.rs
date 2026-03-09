use crate::repositories::MySqlRepository;
use async_trait::async_trait;

#[async_trait]
pub trait PolicyRepository: Send + Sync {
    async fn get_required_permission(
        &self,
        route_pattern: &str,
        method: &str,
    ) -> anyhow::Result<Option<String>>;
}

#[async_trait]
impl PolicyRepository for MySqlRepository {
    async fn get_required_permission(
        &self,
        route_pattern: &str,
        method: &str,
    ) -> anyhow::Result<Option<String>> {
        let row = sqlx::query_scalar::<_, String>(
            r#"
            SELECT permission_code
            FROM route_permissions
            WHERE ? LIKE REPLACE(route_pattern, '*', '%')
              AND (method = ? OR method = '*')
            LIMIT 1
            "#,
        )
        .bind(route_pattern)
        .bind(method)
        .fetch_optional(&self.pool)
        .await?;

        Ok(row)
    }
}
