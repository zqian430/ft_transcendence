//! user profiles
use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use axum_extra::extract::cookie::CookieJar;
use serde::Serialize;
use sqlx::PgPool;

use crate::auth::{ApiError, error};
use crate::session;

/// what every logged-in user can see: never the email
#[derive(Serialize, sqlx::FromRow)]
pub struct Profile {
    id: i64,
    username: String,
    member_since: String,
}

/// the details are for the logs only
fn internal_error(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "profile query failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

/// GET /api/users/{id}: the profile of any user, for logged-in users only
pub async fn read(
    State(pool): State<PgPool>,
    Path(id): Path<i64>,
    jar: CookieJar,
) -> Result<Json<Profile>, ApiError> {
    if session::current_user(&pool, &jar).await.map_err(internal_error)?.is_none() {
        return Err(error(StatusCode::UNAUTHORIZED, "not logged in"));
    }

    let profile = sqlx::query_as::<_, Profile>(
        "SELECT id, username, to_char(created_at, 'YYYY-MM-DD') AS member_since \
         FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(internal_error)?;

    profile.map(Json).ok_or_else(|| error(StatusCode::NOT_FOUND, "user not found"))
}
