//! private messages between two friends, stored in the messages table.
//! A conversation is a row of friendships: no longer friends, no more messages
use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, QueryRejection},
    },
    http::StatusCode,
};
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::auth::{ApiError, bad_body, error, field_error};
use crate::friends::{require_user, ring_both};
use crate::online;

/// in characters (same limit in the database)
const MAX_LENGTH: usize = 500;

/// how many messages one answer contains at most
const PAGE_SIZE: i64 = 50;

/// a user can send this many messages to a friend every 10 seconds (same duration as in the SQL below)
const MAX_RECENT: i64 = 10;

/// what the page receives for each message
#[derive(Serialize, sqlx::FromRow)]
pub struct Message {
    id: i64,
    sender_id: i64,
    text: String,
    sent_at: String, // UTC, like 2026-12-26T22:43:38Z: the browser shows it in local time
}

/// GET .../messages, ?after=42 or ?before=42
#[derive(Deserialize)]
pub struct PageQuery {
    after: Option<i64>,
    before: Option<i64>,
}

/// body of POST .../messages
#[derive(Deserialize)]
pub struct MessageRequest {
    text: String,
}

/// body of PUT .../messages/read
#[derive(Deserialize)]
pub struct ReadRequest {
    last_id: i64,
}

/// the details are for the logs only
fn internal_error(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "messages query failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

fn not_a_friend() -> ApiError {
    error(StatusCode::NOT_FOUND, "this user is not your friend")
}

/// 1 to 500 characters; line breaks are allowed, other control characters are not
fn valid_text(text: &str) -> bool {
    (1..=MAX_LENGTH).contains(&text.chars().count())
        && !text.chars().any(|c| c.is_control() && c != '\n')
}

/// id of the conversation of these two users, or a 404 error if they are not friends.
/// Every route calls it: nobody can read or write in the conversation of others
async fn conversation(pool: &PgPool, me: i64, other: i64) -> Result<i64, ApiError> {
    sqlx::query_scalar(
        "SELECT id FROM friendships \
         WHERE ((requester_id = $1 AND addressee_id = $2) \
             OR (requester_id = $2 AND addressee_id = $1)) \
           AND accepted_at IS NOT NULL",
    )
    .bind(me)
    .bind(other)
    .fetch_optional(pool)
    .await
    .map_err(internal_error)?
    .ok_or_else(not_a_friend)
}

/// GET /api/friends/{id}/messages: at most 50 messages, the oldest first.
/// No parameter: the last ones. ?after=42: those that follow message 42.
/// ?before=42: those just before it, to go back in the conversation
pub async fn list(
    State(pool): State<PgPool>,
    Path(other): Path<i64>,
    query: Result<Query<PageQuery>, QueryRejection>,
    jar: CookieJar,
) -> Result<Json<Vec<Message>>, ApiError> {
    let me = require_user(&pool, &jar).await?;
    let Query(page) = query
        .map_err(|_| error(StatusCode::BAD_REQUEST, "after and before must be message ids"))?;
    let conversation = conversation(&pool, me, other).await?;

    let messages = if let Some(after) = page.after {
        sqlx::query_as::<_, Message>(
            "SELECT id, sender_id, text, \
                 to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS sent_at \
             FROM messages WHERE friendship_id = $1 AND id > $2 \
             ORDER BY id LIMIT $3",
        )
        .bind(conversation)
        .bind(after)
        .bind(PAGE_SIZE)
        .fetch_all(&pool)
        .await
        .map_err(internal_error)?
    } else {
        // DESC: starts from the end, to keep the last ones
        let mut messages = sqlx::query_as::<_, Message>(
            "SELECT id, sender_id, text, \
                 to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD\"T\"HH24:MI:SS\"Z\"') AS sent_at \
             FROM messages WHERE friendship_id = $1 AND id < $2 \
             ORDER BY id DESC LIMIT $3",
        )
        .bind(conversation)
        // no "before": every id is smaller than this one
        .bind(page.before.unwrap_or(i64::MAX))
        .bind(PAGE_SIZE)
        .fetch_all(&pool)
        .await
        .map_err(internal_error)?;
        messages.reverse();
        messages
    };

    Ok(Json(messages))
}

/// POST /api/friends/{id}/messages: sends a message to a friend
pub async fn create(
    State(pool): State<PgPool>,
    Path(other): Path<i64>,
    jar: CookieJar,
    body: Result<Json<MessageRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let me = require_user(&pool, &jar).await?;
    let Json(req) = body.map_err(bad_body)?;
    let text = req.text.trim();

    if !valid_text(text) {
        return Err(field_error(StatusCode::BAD_REQUEST, "text", "message: 1 to 500 characters"));
    }
    let conversation = conversation(&pool, me, other).await?;

    // one message at a time in a conversation: FOR UPDATE makes the next one wait for our commit.
    // Otherwise message 43 could appear before message 42, and ?after=43 would never show 42
    let mut tx = pool.begin().await.map_err(internal_error)?;
    let locked = sqlx::query("SELECT id FROM friendships WHERE id = $1 FOR UPDATE")
        .bind(conversation)
        .fetch_optional(&mut *tx)
        .await
        .map_err(internal_error)?;
    if locked.is_none() {
        // removed from the friends just now
        return Err(not_a_friend());
    }

    // against spam. clock_timestamp(): the real time, now() is the start of the transaction
    let recent = sqlx::query_scalar::<_, i64>(
        "SELECT count(*) FROM messages \
         WHERE friendship_id = $1 AND sender_id = $2 \
           AND created_at > clock_timestamp() - interval '10 seconds'",
    )
    .bind(conversation)
    .bind(me)
    .fetch_one(&mut *tx)
    .await
    .map_err(internal_error)?;
    if recent >= MAX_RECENT {
        return Err(error(StatusCode::TOO_MANY_REQUESTS, "too many messages, wait a few seconds"));
    }

    sqlx::query("INSERT INTO messages (friendship_id, sender_id, text) VALUES ($1, $2, $3)")
        .bind(conversation)
        .bind(me)
        .bind(text)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;
    tx.commit().await.map_err(internal_error)?;

    // after the commit: before it, the pages would reload without the new message
    ring_both(me, other);

    Ok(StatusCode::CREATED)
}

/// PUT /api/friends/{id}/messages/read: we have read this friend's messages, up to last_id.
/// Not "all of them": one may have arrived that the page does not show yet
pub async fn mark_read(
    State(pool): State<PgPool>,
    Path(other): Path<i64>,
    jar: CookieJar,
    body: Result<Json<ReadRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let me = require_user(&pool, &jar).await?;
    let Json(req) = body.map_err(bad_body)?;
    let conversation = conversation(&pool, me, other).await?;

    // sender_id: we cannot mark our own messages as read
    let result = sqlx::query(
        "UPDATE messages SET read_at = now() \
         WHERE friendship_id = $1 AND sender_id = $2 AND id <= $3 AND read_at IS NULL",
    )
    .bind(conversation)
    .bind(other)
    .bind(req.last_id)
    .execute(&pool)
    .await
    .map_err(internal_error)?;

    // our other tabs must update their number of unread messages
    if result.rows_affected() > 0 {
        online::ring(me);
    }

    Ok(StatusCode::NO_CONTENT)
}

/// deletes the messages older than 30 days, read or not; returns how many
pub async fn delete_old(pool: &PgPool) -> Result<u64, sqlx::Error> {
    let result = sqlx::query("DELETE FROM messages WHERE created_at < now() - interval '30 days'")
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}
