//! forgotten password: a link sent by email lets the player choose a new password
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::StatusCode,
};
use serde::Deserialize;
use sqlx::PgPool;

use crate::auth::{self, ApiError, code_error, error, field_error};
use crate::email_links::{self, Purpose};
use crate::{email, password};

/// the details are for the logs only
fn internal_error(e: impl std::fmt::Display) -> ApiError {
    tracing::error!(error = %e, "password reset failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

/// body of POST /api/auth/forgot-password
#[derive(Deserialize)]
pub struct ForgotRequest {
    email: String,
}

/// POST /api/auth/forgot-password: sends a link to choose a new password.
/// Same answer whether the account exists or not
pub async fn request(
    State(pool): State<PgPool>,
    body: Result<Json<ForgotRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(req) = body.map_err(auth::bad_body)?;
    let typed = req.email.trim();
    if !auth::valid_email(typed) {
        return Err(field_error(StatusCode::BAD_REQUEST, "email", "invalid email"));
    }

    let account = sqlx::query_as::<_, (i64, String)>(
        "SELECT id, email FROM users WHERE lower(email) = lower($1)",
    )
    .bind(typed)
    .fetch_optional(&pool)
    .await
    .map_err(internal_error)?;

    // in the background: writing the link takes time too, the answer must not wait for it.
    // Sent to the address of the account, not to the typed one
    if let Some((user_id, address)) = account {
        tokio::spawn(async move {
            if let Err(e) = send_new_link(&pool, user_id, address).await {
                tracing::error!(error = %e, "cannot create the reset link");
            }
        });
    }

    Ok(StatusCode::NO_CONTENT)
}

/// does nothing if the account received too many emails: the last link sent keeps working
async fn send_new_link(pool: &PgPool, user_id: i64, address: String) -> Result<(), sqlx::Error> {
    if !email_links::count_email(pool, user_id, Purpose::ResetPassword).await? {
        tracing::info!(user_id, "reset email not sent: too many");
        return Ok(());
    }
    let token = email_links::create(pool, user_id, Purpose::ResetPassword).await?;
    send_link(address, &token);
    Ok(())
}

fn send_link(address: String, token: &str) {
    // after the "#": the browser never sends this part, so the token is in no server log
    let body = format!(
        "Hello,\n\n\
         Open this link to choose a new password:\n\n\
         {}/reset-password#token={token}\n\n\
         It works once, for 30 minutes.\n\
         If you did not ask for it, ignore this email: your password does not change.\n",
        *email::SITE_URL
    );
    email::send(address, "Choose a new password", body);
}

fn invalid_link() -> ApiError {
    let message = "this link has expired or was already used";
    code_error(StatusCode::BAD_REQUEST, "invalid_link", message)
}

/// body of POST /api/auth/check-reset-link
#[derive(Deserialize)]
pub struct CheckRequest {
    token: String,
}

/// POST /api/auth/check-reset-link: the page asks when it opens, to say at once that a link
/// is dead. It changes nothing; a POST only to keep the token out of the URL, so of the logs
pub async fn check(
    State(pool): State<PgPool>,
    body: Result<Json<CheckRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(req) = body.map_err(auth::bad_body)?;
    let valid = email_links::is_valid(&pool, &req.token, Purpose::ResetPassword)
        .await
        .map_err(internal_error)?;
    if valid { Ok(StatusCode::NO_CONTENT) } else { Err(invalid_link()) }
}

/// body of POST /api/auth/reset-password
#[derive(Deserialize)]
pub struct ResetRequest {
    token: String,
    password: String,
}

/// POST /api/auth/reset-password: uses the link, changes the password and closes every
/// access opened before (sessions, API key). The player then logs in as usual
pub async fn reset(
    State(pool): State<PgPool>,
    body: Result<Json<ResetRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(req) = body.map_err(auth::bad_body)?;
    // checked first: a refused password must not use the link
    auth::check_password(&req.password)?;

    // all or nothing: without commit(), the link still works.
    // The same link sent twice at once: the second request waits here, then finds no link
    let mut tx = pool.begin().await.map_err(internal_error)?;
    let user_id = email_links::consume(&mut *tx, &req.token, Purpose::ResetPassword)
        .await
        .map_err(internal_error)?
        .ok_or_else(invalid_link)?;

    // after the link check, so a wrong token does not cost us this slow work
    let hash = tokio::task::spawn_blocking(move || password::hash_password(&req.password))
        .await
        .map_err(internal_error)?
        .map_err(internal_error)?;

    // a verification link still waiting in an old email would log in: cancel it too.
    // Before the UPDATE: verify_email::verify also takes the link first, then the account
    sqlx::query("DELETE FROM email_links WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;

    // before the DELETEs below: this locks the account, so a login with the old password either
    // ends before them, or is refused (see the FOR SHARE in auth::login)
    sqlx::query(
        "UPDATE users SET password_hash = $1, \
         email_verified_at = coalesce(email_verified_at, now()) WHERE id = $2",
    )
    .bind(&hash)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .map_err(internal_error)?;
    // the sessions before the API key: creating a key locks its session (see api_key::create)
    sqlx::query("DELETE FROM sessions WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;
    sqlx::query("DELETE FROM api_keys WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *tx)
        .await
        .map_err(internal_error)?;
    tx.commit().await.map_err(internal_error)?;

    tracing::info!(user_id, "password reset");
    Ok(StatusCode::NO_CONTENT)
}
