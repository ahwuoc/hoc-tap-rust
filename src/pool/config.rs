use std::env;

use sqlx::{MySqlPool, mysql::MySqlPoolOptions};

pub async fn init_db_pool() -> MySqlPool {
    let db = env::var("DATABASE_URL").expect("DATABASE_URL not set");
    MySqlPoolOptions::new()
        .max_connections(50)
        .connect(&db)
        .await
        .expect("Failed to connect to database")
}
