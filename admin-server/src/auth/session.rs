//! login sessions: a random token in an HttpOnly cookie, only its SHA-256 hash in the database
use axum::{
    extract::FromRequestParts,
    http::{StatusCode, request::Parts},
};
use axum_extra::extract::cookie::CookieJar;
use sha2::{Digest, Sha256};
use sqlx::{PgExecutor, PgPool};

use crate::error::{ApiError, error};

/// name of the cookie that holds the session token
const COOKIE_NAME: &str = "session";

/// 7 days, in seconds (same duration as in the SQL below)
const MAX_AGE: u32 = 7 * 24 * 60 * 60;

/// the database stores only this hash: a stolen database gives no usable token
pub fn hash(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

/// creates a session for this user and returns the Set-Cookie header value.
/// db: the pool, or a transaction (login checks the account and creates the session together)
pub async fn create(db: impl PgExecutor<'_>, user_id: i64) -> Result<String, sqlx::Error> {
    // 32 random bytes = 64 hex characters, impossible to guess
    let token = hex::encode(rand::random::<[u8; 32]>());

    sqlx::query(
        "INSERT INTO sessions (token_hash, user_id, expires_at) VALUES ($1, $2, now() + interval '7 days')",
    )
    .bind(hash(&token))
    .bind(user_id)
    .execute(db)
    .await?;

    Ok(format!(
        "{COOKIE_NAME}={token}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age={MAX_AGE}"
    ))
}

/// like current_user, but nobody can delete the session before the end of the transaction
pub async fn lock_current(
    db: impl PgExecutor<'_>,
    jar: &CookieJar,
) -> Result<Option<i64>, sqlx::Error> {
    let Some(cookie) = jar.get(COOKIE_NAME) else {
        return Ok(None);
    };

    sqlx::query_scalar::<_, i64>(
        "SELECT user_id FROM sessions WHERE token_hash = $1 AND expires_at > now() FOR SHARE",
    )
    .bind(hash(cookie.value()))
    .fetch_optional(db)
    .await
}

/// the logged-in user. A route that has it in its parameters answers 401 to a visitor
#[derive(sqlx::FromRow)]
pub struct CurrentUser {
    pub id: i64,
    pub username: String,
}

/// axum calls this before the route; an error is sent back and the route does not run
impl FromRequestParts<PgPool> for CurrentUser {
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, pool: &PgPool) -> Result<Self, ApiError> {
        let jar = CookieJar::from_headers(&parts.headers);
        current_user(pool, &jar)
            .await?
            .ok_or_else(|| error(StatusCode::UNAUTHORIZED, "not logged in"))
    }
}

/// returns the user if the request has a valid, not expired session cookie
pub async fn current_user(pool: &PgPool, jar: &CookieJar) -> Result<Option<CurrentUser>, sqlx::Error> {
    let Some(cookie) = jar.get(COOKIE_NAME) else {
        return Ok(None); // no cookie: not logged in
    };

    sqlx::query_as::<_, CurrentUser>(
        "SELECT users.id, users.username FROM sessions \
         JOIN users ON users.id = sessions.user_id \
         WHERE sessions.token_hash = $1 AND sessions.expires_at > now()",
    )
    .bind(hash(cookie.value()))
    .fetch_optional(pool)
    .await
}

/// deletes the session of this cookie (if any)
pub async fn delete(pool: &PgPool, jar: &CookieJar) -> Result<(), sqlx::Error> {
    if let Some(cookie) = jar.get(COOKIE_NAME) {
        sqlx::query("DELETE FROM sessions WHERE token_hash = $1")
            .bind(hash(cookie.value()))
            .execute(pool)
            .await?;
    }
    Ok(())
}

/// Set-Cookie value that makes the browser forget the cookie
pub fn clear_cookie() -> String {
    format!("{COOKIE_NAME}=; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=0")
}

/// delete sessions whose expiry date has passed; returns how many rows were removed
pub async fn delete_expired(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM sessions WHERE expires_at < now()")
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}
