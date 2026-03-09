use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct Permission {
    pub id: String,
    pub code: String,
    pub description: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}
