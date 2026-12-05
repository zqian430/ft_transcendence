mod password;
mod db;
use axum::{
    Json, Router,
    routing::{get, post},
};
use serde::Deserialize;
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

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let pool = db::connect().await;
    tracing::info!("connected to PostgreSQL");

    let port = env::var("ADMIN_SERVER_PORT").unwrap_or_else(|_| "5000".to_string());

    let app = Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/api/auth/login", post(login));

    let addr = format!("0.0.0.0:{}", port);
    tracing::info!("admin-server listens on {addr}");

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}