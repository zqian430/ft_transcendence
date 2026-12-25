//! user profiles
use axum::{
    Json,
    extract::{Path, State, rejection::JsonRejection},
    http::StatusCode,
};
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

use crate::auth::{ApiError, bad_body, error, field_error, valid_username};
use crate::session;

/// what every logged-in user can see: never the email
#[derive(Serialize, sqlx::FromRow)]
pub struct Profile {
    id: i64,
    username: String,
    bio: String,
    member_since: String,
}

/// body of PUT /api/users/me
#[derive(Deserialize)]
pub struct ProfileRequest {
    username: String,
    bio: String,
}

/// at most 200 characters; line breaks are allowed, other control characters are not
fn valid_bio(bio: &str) -> bool {
    bio.chars().count() <= 200 && !bio.chars().any(|c| c.is_control() && c != '\n')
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
        "SELECT id, username, bio, to_char(created_at, 'YYYY-MM-DD') AS member_since \
         FROM users WHERE id = $1",
    )
    .bind(id)
    .fetch_optional(&pool)
    .await
    .map_err(internal_error)?;

    profile.map(Json).ok_or_else(|| error(StatusCode::NOT_FOUND, "user not found"))
}

/// PUT /api/users/me: the logged-in user changes their own profile.
/// The id comes from the session, never from the request: nobody can edit someone else
pub async fn update_me(
    State(pool): State<PgPool>,
    jar: CookieJar,
    body: Result<Json<ProfileRequest>, JsonRejection>,
) -> Result<Json<Profile>, ApiError> {
    let Some((id, _)) = session::current_user(&pool, &jar).await.map_err(internal_error)? else {
        return Err(error(StatusCode::UNAUTHORIZED, "not logged in"));
    };
    let Json(req) = body.map_err(bad_body)?;
    let username = req.username.trim();
    let bio = req.bio.trim();

    if !valid_username(username) {
        return Err(field_error(
            StatusCode::BAD_REQUEST,
            "username",
            "username: 3-20 characters, letters, digits, _ or -",
        ));
    }
    if !valid_bio(bio) {
        return Err(field_error(StatusCode::BAD_REQUEST, "bio", "bio: 200 characters maximum"));
    }

    let result = sqlx::query_as::<_, Profile>(
        "UPDATE users SET username = $1, bio = $2 WHERE id = $3 \
         RETURNING id, username, bio, to_char(created_at, 'YYYY-MM-DD') AS member_since",
    )
    .bind(username)
    .bind(bio)
    .bind(id)
    .fetch_one(&pool)
    .await;

    match result {
        Ok(profile) => Ok(Json(profile)),
        // the unique index on lower(username) refused it
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            Err(field_error(StatusCode::CONFLICT, "username", "username already taken"))
        }
        Err(e) => Err(internal_error(e)),
    }
}
