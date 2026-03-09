use crate::models::user::User;
use crate::repositories::MySqlRepository;
use async_trait::async_trait;

#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn create_user(&self, user: User) -> anyhow::Result<()>;
    async fn get_user_permissions(&self, user_id: &str) -> anyhow::Result<Vec<String>>;
    async fn find_by_username(&self, username: &str) -> anyhow::Result<Option<User>>;
}

#[async_trait]
impl UserRepository for MySqlRepository {
    async fn create_user(&self, user: User) -> anyhow::Result<()> {
        sqlx::query!(
            "INSERT INTO users (id, username, email, password_hash, is_active) VALUES (?, ?, ?, ?, ?)",
            user.id,
            user.username,
            user.email,
            user.password_hash,
            user.is_active,
        )
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn get_user_permissions(&self, user_id: &str) -> anyhow::Result<Vec<String>> {
        let rows = sqlx::query!(
            r#"
        SELECT DISTINCT p.code
        FROM permissions p
        JOIN role_permissions rp ON p.id = rp.permission_id
        JOIN user_roles ur ON rp.role_id = ur.role_id
        WHERE ur.user_id = ?
        "#,
            user_id
        )
        .fetch_all(&self.pool)
        .await?;
        let permissions = rows.into_iter().map(|row| row.code).collect();

        Ok(permissions)
    }

    async fn find_by_username(&self, username: &str) -> anyhow::Result<Option<User>> {
        let user = sqlx::query_as::<_, User>("SELECT * FROM users WHERE username = ?")
            .bind(username)
            .fetch_optional(&self.pool)
            .await?;
        Ok(user)
    }
}
