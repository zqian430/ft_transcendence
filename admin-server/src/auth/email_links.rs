//! one-time links sent by email: a random token in the link, only its SHA-256 hash in the database
use sqlx::{PgExecutor, PgPool};

use crate::auth::session;

/// what a link allows: a link made for one purpose is refused for the other
#[derive(Clone, Copy)]
pub enum Purpose {
    VerifyEmail,
    ResetPassword,
}

impl Purpose {
    /// name in the database (see the CHECK of migration 0010)
    fn name(self) -> &'static str {
        match self {
            Purpose::VerifyEmail => "verify_email",
            Purpose::ResetPassword => "reset_password",
        }
    }

    /// a password link can take over any account: it expires quickly
    fn minutes(self) -> i32 {
        match self {
            Purpose::VerifyEmail => 24 * 60,
            Purpose::ResetPassword => 30,
        }
    }
}

/// may this account receive one more email of this kind? At most one per minute and 5 per hour.
/// If yes, the email is counted. Never tell the visitor about a refusal: it would reveal that
/// the account exists. One statement, so simultaneous requests cannot both pass
pub async fn count_email(
    db: impl PgExecutor<'_>,
    user_id: i64,
    purpose: Purpose,
) -> Result<bool, sqlx::Error> {
    // the WHERE decides: when it is false, nothing is written and 0 row is affected
    let result = sqlx::query(
        "INSERT INTO email_limits AS l (user_id, purpose) VALUES ($1, $2) \
         ON CONFLICT (user_id, purpose) DO UPDATE SET \
         sent = CASE WHEN l.hour_start <= now() - interval '1 hour' THEN 1 ELSE l.sent + 1 END, \
         hour_start = CASE WHEN l.hour_start <= now() - interval '1 hour' THEN now() ELSE l.hour_start END, \
         last_sent_at = now() \
         WHERE l.last_sent_at <= now() - interval '1 minute' \
         AND (l.sent < 5 OR l.hour_start <= now() - interval '1 hour')",
    )
    .bind(user_id)
    .bind(purpose.name())
    .execute(db)
    .await?;
    Ok(result.rows_affected() == 1)
}

/// creates a link for this user and returns its token; the previous link of the same purpose
/// stops working. db: the pool, or a transaction (the account and its link created together)
pub async fn create(
    db: impl PgExecutor<'_>,
    user_id: i64,
    purpose: Purpose,
) -> Result<String, sqlx::Error> {
    // 32 random bytes = 64 hex characters, impossible to guess
    let token = hex::encode(rand::random::<[u8; 32]>());

    sqlx::query(
        "INSERT INTO email_links (token_hash, user_id, purpose, expires_at) \
         VALUES ($1, $2, $3, now() + make_interval(mins => $4)) \
         ON CONFLICT (user_id, purpose) DO UPDATE \
         SET token_hash = excluded.token_hash, expires_at = excluded.expires_at",
    )
    .bind(session::hash(&token))
    .bind(user_id)
    .bind(purpose.name())
    .bind(purpose.minutes())
    .execute(db)
    .await?;

    Ok(token)
}

/// is this link still usable? It is not used, so it keeps working
pub async fn is_valid(
    db: impl PgExecutor<'_>,
    token: &str,
    purpose: Purpose,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS (SELECT 1 FROM email_links \
         WHERE token_hash = $1 AND purpose = $2 AND expires_at > now())",
    )
    .bind(session::hash(token))
    .bind(purpose.name())
    .fetch_one(db)
    .await
}

/// uses a link: returns its user and deletes it, so it works only once.
/// None if it is unknown, expired, already used or made for another purpose.
/// db: a transaction, so a failure afterwards does not waste the link
pub async fn consume(
    db: impl PgExecutor<'_>,
    token: &str,
    purpose: Purpose,
) -> Result<Option<i64>, sqlx::Error> {
    sqlx::query_scalar::<_, i64>(
        "DELETE FROM email_links \
         WHERE token_hash = $1 AND purpose = $2 AND expires_at > now() RETURNING user_id",
    )
    .bind(session::hash(token))
    .bind(purpose.name())
    .fetch_optional(db)
    .await
}

/// deletes the links whose expiry date has passed; returns how many rows were removed
pub async fn delete_expired(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM email_links WHERE expires_at < now()")
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}
