//! account routes: register (login comes in 4b)
use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::password;

/// body of POST /api/auth/register
#[derive(Deserialize)]
pub struct RegisterRequest {
    username: String,
    email: String,
    password: String,
}

/// what we send back: never the hash, never the email
#[derive(Serialize)]
pub struct UserResponse {
    id: i64,
    username: String,
}

/// every error is: status code + {"error": "..."}
type ApiError = (StatusCode, Json<Value>);

fn error(status: StatusCode, message: &str) -> ApiError {
    (status, Json(json!({ "error": message })))
}

/// 3-20 characters: letters, digits, _ or -
fn valid_username(name: &str) -> bool {
    (3..=20).contains(&name.len())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// basic check only: something@something.something
fn valid_email(email: &str) -> bool {
    match email.split_once('@') {
        Some((local, domain)) => {
            email.len() <= 254 && !local.is_empty() && domain.contains('.') && !domain.contains('@')
        }
        None => false,
    }
}

pub async fn register(
    State(pool): State<PgPool>,
    Json(req): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<UserResponse>), ApiError> {
    let username = req.username.trim();
    let email = req.email.trim();

    if !valid_username(username) {
        return Err(error(StatusCode::BAD_REQUEST, "username: 3-20 characters, letters, digits, _ or -"));
    }
    if !valid_email(email) {
        return Err(error(StatusCode::BAD_REQUEST, "invalid email"));
    }
    if !(8..=128).contains(&req.password.chars().count()) {
        return Err(error(StatusCode::BAD_REQUEST, "password: 8-128 characters"));
    }

    // argon2 is slow on purpose: run it outside the async threads
    let password = req.password.clone();
    let hash = tokio::task::spawn_blocking(move || password::hash_password(&password))
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))?
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))?;

    let result = sqlx::query_as::<_, (i64, String)>(
        "INSERT INTO users (username, email, password_hash) VALUES ($1, $2, $3) RETURNING id, username",
    )
    .bind(username)
    .bind(email)
    .bind(&hash)
    .fetch_one(&pool)
    .await;

    match result {
        Ok((id, username)) => Ok((StatusCode::CREATED, Json(UserResponse { id, username }))),
        // the lower(username) / lower(email) unique index refused it
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            Err(error(StatusCode::CONFLICT, "username or email already taken"))
        }
        Err(e) => {
            tracing::error!(error = %e, "register failed");
            Err(error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))
        }
    }
}
