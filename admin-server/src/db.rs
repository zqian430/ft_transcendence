//! PostgreSQL connection pool
use sqlx::postgres::{PgPool, PgPoolOptions};
use std::time::Duration;

use crate::config::CONFIG;

/// connects to PostgreSQL and updates its tables
pub async fn connect() -> PgPool {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(CONFIG.database.clone())
        .await
        .expect("cannot connect to PostgreSQL");

    // applies the files of migrations/ that were not applied yet
    sqlx::migrate!()
        .run(&pool)
        .await
        .expect("database migrations failed");

    pool
}