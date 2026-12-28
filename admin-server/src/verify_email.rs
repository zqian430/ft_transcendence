//! proving that the email of an account belongs to the player, with a one-time link
use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{StatusCode, header::SET_COOKIE},
    response::IntoResponse,
};
use serde::Deserialize;
use sqlx::PgPool;

use crate::{
    auth::{ApiError, UserResponse, bad_body, code_error, error},
    email,
    email_links::{self, Purpose},
    session,
};

/// sends the link to its player. The token is after the "#": browsers never send that part
/// to a server, so it is not in the nginx logs. The page is web-front/src/pages/VerifyEmail.tsx
pub fn send_link(to: String, username: &str, token: &str) {
    // the username lets the owner of the email notice an account that is not theirs
    let body = format!(
        "Hello,\n\n\
         The account \"{username}\" was created with this email address.\n\
         To verify it and log in, open this link within 24 hours:\n\n\
         {}/verify-email#token={token}\n\n\
         If you did not create this account, do not open the link and ignore this email.\n",
        *email::SITE_URL
    );
    email::send(to, "Verify your email", body);
}

/// body of POST /api/auth/verify-email
#[derive(Deserialize)]
pub struct VerifyRequest {
    token: String,
}

fn verify_failed(e: sqlx::Error) -> ApiError {
    tracing::error!(error = %e, "email verification failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "internal error")
}

/// POST /api/auth/verify-email: uses the link and logs in (session cookie), like login.
/// The page sends it when it opens. A POST: a mail program that only reads the URL of the
/// link does not use it
pub async fn verify(
    State(pool): State<PgPool>,
    body: Result<Json<VerifyRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(req) = body.map_err(bad_body)?;

    // all or nothing: if the update or the session fails, the link still works
    let mut tx = pool.begin().await.map_err(verify_failed)?;
    let Some(id) = email_links::consume(&mut *tx, &req.token, Purpose::VerifyEmail)
        .await
        .map_err(verify_failed)?
    else {
        return Err(code_error(
            StatusCode::BAD_REQUEST,
            "invalid_link",
            "this link has expired or was already used",
        ));
    };
    // coalesce: keeps the first date if Google has verified the account in the meantime
    let username = sqlx::query_scalar::<_, String>(
        "UPDATE users SET email_verified_at = coalesce(email_verified_at, now()) \
         WHERE id = $1 RETURNING username",
    )
    .bind(id)
    .fetch_one(&mut *tx)
    .await
    .map_err(verify_failed)?;
    let cookie = session::create(&mut *tx, id).await.map_err(verify_failed)?;
    tx.commit().await.map_err(verify_failed)?;

    tracing::info!(user_id = id, "email verified, logged in");
    Ok(([(SET_COOKIE, cookie)], Json(UserResponse { id, username })))
}

/// body of POST /api/auth/resend-verification
#[derive(Deserialize)]
pub struct ResendRequest {
    email: String,
}

/// POST /api/auth/resend-verification: sends a new link, the previous one stops working.
/// Always answers 202 before looking for the account: neither the answer nor its duration
/// tells whether the account exists or is already verified
pub async fn resend(
    State(pool): State<PgPool>,
    body: Result<Json<ResendRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(req) = body.map_err(bad_body)?;
    tokio::spawn(async move {
        if let Err(e) = send_new_link(&pool, req.email.trim()).await {
            tracing::error!(error = %e, "cannot create a new verification link");
        }
    });
    Ok(StatusCode::ACCEPTED)
}

/// does nothing if the account does not exist, is already verified or received too many emails
async fn send_new_link(pool: &PgPool, email: &str) -> Result<(), sqlx::Error> {
    let account = sqlx::query_as::<_, (i64, String, String)>(
        "SELECT id, username, email FROM users \
         WHERE lower(email) = lower($1) AND email_verified_at IS NULL",
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;

    if let Some((id, username, email)) = account {
        // too many emails: the last link sent keeps working
        if !email_links::count_email(pool, id, Purpose::VerifyEmail).await? {
            tracing::info!(user_id = id, "verification email not sent: too many");
            return Ok(());
        }
        let token = email_links::create(pool, id, Purpose::VerifyEmail).await?;
        send_link(email, &username, &token);
    }
    Ok(())
}
