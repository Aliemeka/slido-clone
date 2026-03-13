use crate::errors::AppError;
use std::sync::Arc;

use sqlx::SqlitePool;

pub struct AppState {
    pub db_pool: SqlitePool,
}

impl AppState {
    pub fn new(db_pool: SqlitePool) -> Self {
        Self { db_pool }
    }
}

pub async fn connect_db(database_url: &str) -> Result<SqlitePool, AppError> {
    println!("Connecting to database at {}", database_url);
    let db_pool = SqlitePool::connect(database_url)
        .await
        .map_err(|err| AppError::InternalServerError(err.to_string()))?;

    // sqlx::migrate!("./migrations")
    //     .run(&pg_pool)
    //     .await
    //     .map_err(|err| AppError::InternalServerError(err.to_string()))?;

    Ok(db_pool)
}

pub type SharedState = Arc<AppState>;
