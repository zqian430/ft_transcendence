mod api_key;
mod auth;
mod avatars;
mod db;
mod deck_files;
mod decks;
mod email;
mod email_links;
mod error;
mod friends;
mod game_token;
mod internal;
mod messages;
mod oauth;
mod online;
mod password;
mod reset_password;
mod session;
#[cfg(test)]
mod tests;
mod users;
mod verify_email;

use axum::{
    Router,
    extract::State,
    http::StatusCode,
    routing::{get, post, put},
};
use sqlx::PgPool;
use std::{env, sync::LazyLock, time::Duration};

/// used by the docker healthcheck: healthy only if the database answers
async fn health(State(pool): State<PgPool>) -> StatusCode {
    match sqlx::query("SELECT 1").execute(&pool).await {
        Ok(_) => StatusCode::OK,
        Err(e) => {
            tracing::warn!(error = %e, "database health check failed");
            StatusCode::SERVICE_UNAVAILABLE
        }
    }
}

/// every route of the server; the tests call it too
fn app(pool: PgPool) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/verify-email", post(verify_email::verify))
        .route("/api/auth/resend-verification", post(verify_email::resend))
        .route("/api/auth/forgot-password", post(reset_password::request))
        .route("/api/auth/check-reset-link", post(reset_password::check))
        .route("/api/auth/reset-password", post(reset_password::reset))
        .route("/api/auth/me", get(auth::me))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/auth/game-token", get(game_token::create))
        .route("/api/auth/api-key", post(api_key::create))
        .route("/api/decks", get(decks::list).post(decks::create))
        .route("/api/decks/export", get(deck_files::export))
        .route("/api/decks/import", post(deck_files::import))
        .route("/api/decks/bulk-delete", post(deck_files::bulk_delete))
        .route("/api/decks/{id}", get(decks::read).put(decks::update).delete(decks::remove))
        .route("/api/auth/google", get(oauth::start))
        .route("/api/auth/google/callback", get(oauth::callback))
        .route("/api/users/me", put(users::update_me))
        .route("/api/users/me/avatar", put(avatars::update_me))
        .route("/api/users/{id}", get(users::read))
        .route("/api/users/{id}/avatar", get(avatars::read))
        .route("/api/friends", get(friends::list).post(friends::create))
        .route("/api/friends/{id}", put(friends::accept).delete(friends::remove))
        .route("/api/friends/{id}/messages", get(messages::list).post(messages::create))
        .route("/api/friends/{id}/messages/read", put(messages::mark_read))
        .route("/ws/friends", get(online::connect))
        .merge(internal::router())
        .with_state(pool)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let pool = db::connect().await;
    tracing::info!("connected to PostgreSQL");

    // load the game token key now: a missing or broken key stops the server at startup
    LazyLock::force(&game_token::SIGNING_KEY);
    tracing::info!("game token signing key loaded");

    // same for the internal secret shared with game-server
    LazyLock::force(&internal::SECRET);
    tracing::info!("internal api secret loaded");

    // same for the email settings; the mail server itself may be down
    LazyLock::force(&email::MAILER);
    LazyLock::force(&email::SITE_URL);

    // background task: every hour, remove expired sessions, expired email links and old messages from the database
    let cleanup_pool = pool.clone();
    tokio::spawn(async move {
        let mut timer = tokio::time::interval(Duration::from_secs(60 * 60));
        loop {
            timer.tick().await;
            match session::delete_expired(&cleanup_pool).await {
                Ok(count) => tracing::info!("session cleanup: {count} expired sessions deleted"),
                Err(e) => tracing::warn!(error = %e, "session cleanup failed"),
            }
            match email_links::delete_expired(&cleanup_pool).await {
                Ok(count) => tracing::info!("email link cleanup: {count} expired links deleted"),
                Err(e) => tracing::warn!(error = %e, "email link cleanup failed"),
            }
            match messages::delete_old(&cleanup_pool).await {
                Ok(count) => tracing::info!("message cleanup: {count} old messages deleted"),
                Err(e) => tracing::warn!(error = %e, "message cleanup failed"),
            }
        }
    });

    let port = env::var("ADMIN_SERVER_PORT").unwrap_or_else(|_| "5000".to_string());

    let addr = format!("0.0.0.0:{}", port);
    tracing::info!("admin-server listens on {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app(pool)).await.unwrap();
}