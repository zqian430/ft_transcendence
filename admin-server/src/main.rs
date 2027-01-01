mod auth;
mod config;
mod db;
mod decks;
mod email;
mod error;
mod friends;
mod games;
mod internal;
#[cfg(test)]
mod tests;
mod users;

use axum::{
    Router,
    extract::State,
    http::StatusCode,
    routing::{get, post, put},
};
use sqlx::PgPool;
use std::{sync::LazyLock, time::Duration};

use config::CONFIG;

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
        .route("/api/auth/verify-email", post(auth::verify_email::verify))
        .route("/api/auth/resend-verification", post(auth::verify_email::resend))
        .route("/api/auth/forgot-password", post(auth::reset_password::request))
        .route("/api/auth/check-reset-link", post(auth::reset_password::check))
        .route("/api/auth/reset-password", post(auth::reset_password::reset))
        .route("/api/auth/me", get(auth::me))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/auth/game-token", get(auth::game_token::create))
        .route("/api/auth/api-key", post(auth::api_key::create))
        .route("/api/decks", get(decks::list).post(decks::create))
        .route("/api/decks/export", get(decks::files::export))
        .route("/api/decks/import", post(decks::files::import))
        .route("/api/decks/bulk-delete", post(decks::files::bulk_delete))
        .route("/api/decks/{id}", get(decks::read).put(decks::update).delete(decks::remove))
        .route("/api/auth/google", get(auth::oauth::start))
        .route("/api/auth/google/callback", get(auth::oauth::callback))
        .route("/api/users/me", put(users::update_me))
        .route("/api/users/me/avatar", put(users::avatars::update_me))
        .route("/api/users/{id}", get(users::read))
        .route("/api/users/{id}/avatar", get(users::avatars::read))
        .route("/api/users/{id}/stats", get(games::stats::read))
        .route("/api/users/{id}/games", get(games::history::list))
        .route("/api/users/{id}/achievements", get(games::achievements::list))
        .route("/api/leaderboard", get(games::stats::leaderboard))
        .route("/api/friends", get(friends::list).post(friends::create))
        .route("/api/friends/{id}", put(friends::accept).delete(friends::remove))
        .route("/api/friends/{id}/messages", get(friends::messages::list).post(friends::messages::create))
        .route("/api/friends/{id}/messages/read", put(friends::messages::mark_read))
        .route("/ws/friends", get(friends::online::connect))
        .merge(internal::router())
        .with_state(pool)
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    // read every setting now: a missing or broken one stops the server at startup
    LazyLock::force(&CONFIG);
    LazyLock::force(&email::TRANSPORT);

    let pool = db::connect().await;
    tracing::info!("connected to PostgreSQL");

    // background task: every hour, remove expired sessions, expired email links and old messages from the database
    let cleanup_pool = pool.clone();
    tokio::spawn(async move {
        let mut timer = tokio::time::interval(Duration::from_secs(60 * 60));
        loop {
            timer.tick().await;
            match auth::session::delete_expired(&cleanup_pool).await {
                Ok(count) => tracing::info!("session cleanup: {count} expired sessions deleted"),
                Err(e) => tracing::warn!(error = %e, "session cleanup failed"),
            }
            match auth::email_links::delete_expired(&cleanup_pool).await {
                Ok(count) => tracing::info!("email link cleanup: {count} expired links deleted"),
                Err(e) => tracing::warn!(error = %e, "email link cleanup failed"),
            }
            match friends::messages::delete_old(&cleanup_pool).await {
                Ok(count) => tracing::info!("message cleanup: {count} old messages deleted"),
                Err(e) => tracing::warn!(error = %e, "message cleanup failed"),
            }
        }
    });


    let addr = format!("0.0.0.0:{}", CONFIG.port);
    tracing::info!("admin-server listens on {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app(pool)).await.unwrap();
}