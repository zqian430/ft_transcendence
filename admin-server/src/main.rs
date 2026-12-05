mod password;
mod db;
mod auth;
use axum::{
    Json, Router,
    extract::State,
    http::StatusCode,
    routing::{get, post},
};
use serde::Deserialize;
use sqlx::PgPool;
use std::env;

/// body of POST /api/auth/login
#[derive(Deserialize)]
struct LoginRequest {
    username: String,
    password: String,
}

/// temporary handler: only proves the request reaches admin-server
async fn login(Json(req): Json<LoginRequest>) -> &'static str {
    // never log the password
    tracing::info!(username = %req.username, password_len = req.password.len(), "login attempt");
    "login received\n"
}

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

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let pool = db::connect().await;
    tracing::info!("connected to PostgreSQL");

    let port = env::var("ADMIN_SERVER_PORT").unwrap_or_else(|_| "5000".to_string());

    let app = Router::new()
        .route("/health", get(health))
        .route("/api/auth/register", post(auth::register))
        .route("/api/auth/login", post(login))
        .with_state(pool);

    let addr = format!("0.0.0.0:{}", port);
    tracing::info!("admin-server listens on {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}