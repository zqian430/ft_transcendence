//! friends and friend requests, stored in the friendships table
use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
};
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::auth::{ApiError, bad_body, error, field_error};
use crate::online;
use crate::session;

/// body of POST /api/friends
#[derive(Deserialize)]
pub struct FriendRequest {
    username: String,
}

/// one line of the list: a friend, or someone with a request waiting
#[derive(Serialize, sqlx::FromRow)]
pub struct Friend {
    id: i64,
    username: String,
    status: String, // "friend", "received" or "sent"
    #[sqlx(default)] // not in the database: filled by list()
    online: bool,
    unread: i64, // messages from this friend that we have not read
}

/// the details are for the logs only
fn internal_error(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "friends query failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

/// id of the logged-in user, or a 401 error
pub async fn require_user(pool: &PgPool, jar: &CookieJar) -> Result<i64, ApiError> {
    match session::current_user(pool, jar).await.map_err(internal_error)? {
        Some((id, _)) => Ok(id),
        None => Err(error(StatusCode::UNAUTHORIZED, "not logged in")),
    }
}

/// ids of the friends of this user (accepted requests only)
pub async fn friend_ids(pool: &PgPool, user_id: i64) -> Result<Vec<i64>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT CASE WHEN requester_id = $1 THEN addressee_id ELSE requester_id END \
         FROM friendships \
         WHERE (requester_id = $1 OR addressee_id = $1) AND accepted_at IS NOT NULL",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

/// their friendship or their conversation has changed: every open tab of both must reload
pub fn ring_both(me: i64, other: i64) {
    online::ring(me);
    online::ring(other);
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

/// GET /api/friends: the friends of the logged-in user, and the requests received and sent
pub async fn list(
    State(pool): State<PgPool>,
    jar: CookieJar,
) -> Result<Json<Vec<Friend>>, ApiError> {
    let me = require_user(&pool, &jar).await?;

    // we can be on either side of the row: the JOIN takes the user on the other side
    let mut friends = sqlx::query_as::<_, Friend>(
        "SELECT users.id, users.username, \
             CASE WHEN accepted_at IS NOT NULL THEN 'friend' \
                  WHEN requester_id = $1 THEN 'sent' \
                  ELSE 'received' END AS status, \
             (SELECT count(*) FROM messages \
              WHERE friendship_id = friendships.id AND sender_id <> $1 AND read_at IS NULL) AS unread \
         FROM friendships \
         JOIN users ON users.id = CASE WHEN requester_id = $1 THEN addressee_id ELSE requester_id END \
         WHERE requester_id = $1 OR addressee_id = $1 \
         ORDER BY lower(users.username)",
    )
    .bind(me)
    .fetch_all(&pool)
    .await
    .map_err(internal_error)?;

    // only friends can know who is online, not someone with a request waiting
    for friend in &mut friends {
        friend.online = friend.status == "friend" && online::is_online(friend.id);
    }

    Ok(Json(friends))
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
        ring_both(me, other);
        return Ok(StatusCode::OK);
    }

    let result = sqlx::query("INSERT INTO friendships (requester_id, addressee_id) VALUES ($1, $2)")
        .bind(me)
        .bind(other)
        .execute(&pool)
        .await;

    match result {
        Ok(_) => {
            ring_both(me, other);
            Ok(StatusCode::CREATED)
        }
        // there is already a row for these two users
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => Err(field_error(
            StatusCode::CONFLICT,
            "username",
            "already your friend, or request already sent",
        )),
        Err(e) => Err(internal_error(e)),
    }
}

/// PUT /api/friends/{id}: accepts the request sent by this user
pub async fn accept(
    State(pool): State<PgPool>,
    Path(other): Path<i64>,
    jar: CookieJar,
) -> Result<StatusCode, ApiError> {
    let me = require_user(&pool, &jar).await?;

    if accept_request(&pool, me, other).await? {
        ring_both(me, other);
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(error(StatusCode::NOT_FOUND, "no friend request from this user"))
    }
}

/// DELETE /api/friends/{id}: removes a friend, refuses a request or cancels ours.
/// The same thing for the database: the row of these two users disappears
pub async fn remove(
    State(pool): State<PgPool>,
    Path(other): Path<i64>,
    jar: CookieJar,
) -> Result<StatusCode, ApiError> {
    let me = require_user(&pool, &jar).await?;

    let result = sqlx::query(
        "DELETE FROM friendships \
         WHERE (requester_id = $1 AND addressee_id = $2) \
            OR (requester_id = $2 AND addressee_id = $1)",
    )
    .bind(me)
    .bind(other)
    .execute(&pool)
    .await
    .map_err(internal_error)?;

    if result.rows_affected() == 1 {
        ring_both(me, other);
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(error(StatusCode::NOT_FOUND, "no friend or request with this user"))
    }
}
