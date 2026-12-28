//! API keys: let programs outside the site use the public API without a session cookie
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use axum_extra::extract::cookie::CookieJar;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::auth::{ApiError, error};
use crate::session;

/// the details are for the logs only
fn internal_error(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "api key query failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

/// POST /api/auth/api-key: gives a new key to the logged-in user, the old one stops working
pub async fn create(State(pool): State<PgPool>, jar: CookieJar) -> Result<Json<Value>, ApiError> {
    // whoever removes the logins of an account waits for our commit to delete this session,
    // then deletes the key too
    let mut tx = pool.begin().await.map_err(internal_error)?;
    let Some(user_id) = session::lock_current(&mut *tx, &jar).await.map_err(internal_error)? else {
        return Err(error(StatusCode::UNAUTHORIZED, "not logged in"));
    };

    // 32 random bytes = 64 hex characters, like the session token
    let key = hex::encode(rand::random::<[u8; 32]>());

    sqlx::query(
        "INSERT INTO api_keys (user_id, key_hash) VALUES ($1, $2) \
         ON CONFLICT (user_id) DO UPDATE SET key_hash = EXCLUDED.key_hash, created_at = now()",
    )
    .bind(user_id)
    .bind(session::hash(&key))
    .execute(&mut *tx)
    .await
    .map_err(internal_error)?;
    tx.commit().await.map_err(internal_error)?;

    // the only time the key is shown: the database keeps only its hash
    Ok(Json(json!({ "api_key": key })))
}

/// returns the id of the user who owns the key sent in the X-API-Key header
pub async fn require_user(pool: &PgPool, headers: &HeaderMap) -> Result<i64, ApiError> {
    let key = headers
        .get("X-API-Key")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("");

    let user_id = sqlx::query_scalar::<_, i64>("SELECT user_id FROM api_keys WHERE key_hash = $1")
        .bind(session::hash(key))
        .fetch_optional(pool)
        .await
        .map_err(internal_error)?;

    user_id.ok_or_else(|| error(StatusCode::UNAUTHORIZED, "missing or invalid API key"))
}