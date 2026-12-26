//! friends and friend requests, stored in the friendships table
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::PgPool;

use crate::auth::{ApiError, bad_body, error, field_error};
use crate::session;

/// body of POST /api/friends
#[derive(Deserialize)]
pub struct FriendRequest {
    username: String,
}

/// the details are for the logs only
fn internal_error(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "friends query failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

/// id of the logged-in user, or a 401 error
async fn require_user(pool: &PgPool, jar: &CookieJar) -> Result<i64, ApiError> {
    match session::current_user(pool, jar).await.map_err(internal_error)? {
        Some((id, _)) => Ok(id),
        None => Err(error(StatusCode::UNAUTHORIZED, "not logged in")),
    }
}

/// accepts the request that `other` sent to `me`; false if there is none waiting
async fn accept_request(pool: &PgPool, me: i64, other: i64) -> Result<bool, ApiError> {
    let result = sqlx::query(
        "UPDATE friendships SET accepted_at = now() \
         WHERE requester_id = $1 AND addressee_id = $2 AND accepted_at IS NULL",
    )
    .bind(other)
    .bind(me)
    .execute(pool)
    .await
    .map_err(internal_error)?;

    Ok(result.rows_affected() == 1)
}

/// POST /api/friends: asks a user to be friends.
/// 201: the request is sent. 200: they had already asked us, so we are now friends
pub async fn create(
    State(pool): State<PgPool>,
    jar: CookieJar,
    body: Result<Json<FriendRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let me = require_user(&pool, &jar).await?;
    let Json(req) = body.map_err(bad_body)?;

    let other = sqlx::query_scalar::<_, i64>("SELECT id FROM users WHERE lower(username) = lower($1)")
        .bind(req.username.trim())
        .fetch_optional(&pool)
        .await
        .map_err(internal_error)?;

    let Some(other) = other else {
        return Err(field_error(StatusCode::NOT_FOUND, "username", "user not found"));
    };
    if other == me {
        return Err(field_error(StatusCode::BAD_REQUEST, "username", "you cannot add yourself"));
    }

    // both want to be friends: no need to wait for an answer
    if accept_request(&pool, me, other).await? {
        return Ok(StatusCode::OK);
    }

    let result = sqlx::query("INSERT INTO friendships (requester_id, addressee_id) VALUES ($1, $2)")
        .bind(me)
        .bind(other)
        .execute(&pool)
        .await;

    match result {
        Ok(_) => Ok(StatusCode::CREATED),
        // there is already a row for these two users
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => Err(field_error(
            StatusCode::CONFLICT,
            "username",
            "already your friend, or request already sent",
        )),
        Err(e) => Err(internal_error(e)),
    }
}
