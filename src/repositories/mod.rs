use sqlx::MySqlPool;

pub mod policy_repo;
pub mod user_repository;
pub struct MySqlRepository {
    pub pool: MySqlPool,
}

impl MySqlRepository {
    pub fn new(pool: MySqlPool) -> Self {
        Self { pool }
    }
}
