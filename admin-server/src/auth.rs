//! account routes: register and login
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{StatusCode, header::SET_COOKIE},
    response::IntoResponse,
};
use axum_extra::extract::cookie::CookieJar;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::{password, session};
use std::sync::LazyLock;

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

/// every error is: status code + {"error": "..."}, sometimes with a "field"
pub type ApiError = (StatusCode, Json<Value>);

pub fn error(status: StatusCode, message: &str) -> ApiError {
    (status, Json(json!({ "error": message })))
}

/// error caused by one field of a form: the page shows it under this field
pub fn field_error(status: StatusCode, field: &str, message: &str) -> ApiError {
    (status, Json(json!({ "error": message, "field": field })))
}

/// axum could not read the JSON body: answer in our {"error": ...} format
pub fn bad_body(rejection: JsonRejection) -> ApiError {
    tracing::info!(error = %rejection, "bad request body");
    let message = match &rejection {
        JsonRejection::MissingJsonContentType(_) => "Content-Type must be application/json",
        JsonRejection::JsonSyntaxError(_) => "malformed JSON",
        JsonRejection::JsonDataError(_) => "missing or invalid field",
        _ => "invalid request body",
    };
    error(rejection.status(), message)
}

/// 3-20 characters: letters, digits, _ or -
pub fn valid_username(name: &str) -> bool {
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

/// register could not write to the database: the details are for the logs only
fn register_failed(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "register failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

/// POST /api/auth/register: creates the account and logs in (session cookie)
pub async fn register(
    State(pool): State<PgPool>,
    body: Result<Json<RegisterRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(req) = body.map_err(bad_body)?;
    let username = req.username.trim();
    let email = req.email.trim();

    if !valid_username(username) {
        return Err(field_error(
            StatusCode::BAD_REQUEST,
            "username",
            "username: 3-20 characters, letters, digits, _ or -",
        ));
    }
    if !valid_email(email) {
        return Err(field_error(StatusCode::BAD_REQUEST, "email", "invalid email"));
    }
    if !(8..=128).contains(&req.password.chars().count()) {
        return Err(field_error(StatusCode::BAD_REQUEST, "password", "password: 8-128 characters"));
    }

    // argon2 is slow on purpose: run it outside the async threads
    let password = req.password.clone();
    let hash = tokio::task::spawn_blocking(move || password::hash_password(&password))
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))?
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))?;

    // all or nothing: without commit(), the database forgets the account and the session
    let mut tx = pool.begin().await.map_err(register_failed)?;

    let result = sqlx::query_as::<_, (i64, String)>(
        "INSERT INTO users (username, email, password_hash) VALUES ($1, $2, $3) RETURNING id, username",
    )
    .bind(username)
    .bind(email)
    .bind(&hash)
    .fetch_one(&mut *tx)
    .await;

    let (id, username) = match result {
        Ok(row) => row,
        // a unique index refused it: its name tells which field is taken
        Err(sqlx::Error::Database(e)) if e.is_unique_violation() => {
            let (field, message) = match e.constraint() {
                Some("users_email_lower_key") => ("email", "email already taken"),
                _ => ("username", "username already taken"),
            };
            return Err(field_error(StatusCode::CONFLICT, field, message));
        }
        Err(e) => return Err(register_failed(e)),
    };

    let cookie = session::create(&mut *tx, id).await.map_err(register_failed)?;
    tx.commit().await.map_err(register_failed)?;
    tracing::info!(user_id = id, "register success");

    Ok((StatusCode::CREATED, [(SET_COOKIE, cookie)], Json(UserResponse { id, username })))
}

/// body of POST /api/auth/login
#[derive(Deserialize)]
pub struct LoginRequest {
    email: String,
    password: String,
}

/// hash checked when the username does not exist,
/// so "unknown user" takes as long as "wrong password"
static DUMMY_HASH: LazyLock<String> =
    LazyLock::new(|| password::hash_password("dummy-password").expect("cannot build dummy hash"));

pub async fn login(
    State(pool): State<PgPool>,
    body: Result<Json<LoginRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(req) = body.map_err(bad_body)?;
    let unauthorized = || error(StatusCode::UNAUTHORIZED, "invalid email or password");

    // same limit as register: a huge password would make argon2 very slow
    if req.password.chars().count() > 128 {
        return Err(unauthorized());
    }

    let row = sqlx::query_as::<_, (i64, String, Option<String>)>(
        "SELECT id, username, password_hash FROM users WHERE lower(email) = lower($1)",
    )
    .bind(req.email.trim())
    .fetch_optional(&pool)
    .await
    .map_err(|e| {
        tracing::error!(error = %e, "login query failed");
        error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
    })?;

    // unknown email, or Google-only account (no password): check the dummy hash anyway
    let (user, stored_hash) = match row {
        Some((id, username, Some(hash))) => (Some((id, username)), hash),
        _ => (None, DUMMY_HASH.clone()),
    };

    let password = req.password;
    let ok = tokio::task::spawn_blocking(move || password::verify_password(&password, &stored_hash))
        .await
        .map_err(|_| error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))?;

    match user {
        Some((id, username)) if ok => {
            let cookie = session::create(&pool, id).await.map_err(|e| {
                tracing::error!(error = %e, "cannot create session");
                error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
            })?;
            tracing::info!(user_id = id, "login success");
            Ok(([(SET_COOKIE, cookie)], Json(UserResponse { id, username })))
        }
        _ => {
            tracing::info!("login failed");
            Err(unauthorized())
        }
    }
}

/// GET /api/auth/me: who is logged in with this cookie? null if nobody:
/// not an error, because browsers print every 401 in the console
pub async fn me(
    State(pool): State<PgPool>,
    jar: CookieJar,
) -> Result<Json<Option<UserResponse>>, ApiError> {
    match session::current_user(&pool, &jar).await {
        Ok(Some((id, username))) => Ok(Json(Some(UserResponse { id, username }))),
        Ok(None) => Ok(Json(None)),
        Err(e) => {
            tracing::error!(error = %e, "session lookup failed");
            Err(error(StatusCode::INTERNAL_SERVER_ERROR, "internal error"))
        }
    }
}

/// POST /api/auth/logout: deletes the session and the cookie
pub async fn logout(
    State(pool): State<PgPool>,
    jar: CookieJar,
) -> Result<impl IntoResponse, ApiError> {
    session::delete(&pool, &jar).await.map_err(|e| {
        tracing::error!(error = %e, "logout failed");
        error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
    })?;
    Ok((StatusCode::NO_CONTENT, [(SET_COOKIE, session::clear_cookie())]))
}