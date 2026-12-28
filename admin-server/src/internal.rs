//! Internal channel: routes that only game-server may call (nginx never forwards them)
use axum::{
    Router,
    extract::Request,
    http::{StatusCode, header::AUTHORIZATION},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::get,
};
use sqlx::PgPool;
use std::{env, fs, sync::LazyLock};
use subtle::ConstantTimeEq;

use crate::error::error;

/// secret shared with game-server; loaded at startup (see main.rs)
pub static SECRET: LazyLock<String> = LazyLock::new(|| {
    let path = env::var("INTERNAL_API_SECRET_FILE")
        .unwrap_or_else(|_| panic!("environment variable INTERNAL_API_SECRET_FILE is not set"));
    let content = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    // the file ends with a newline that game-server will not send
    let secret = content.trim().to_string();
    if secret.is_empty() {
        panic!("{path} is empty");
    }
    secret
});

/// middleware: lets a request through only if it carries "Authorization: Bearer <secret>"
pub async fn require_secret(request: Request, next: Next) -> Response {
    let sent = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or("");

    // constant-time comparison: the time taken does not tell how many characters match
    if bool::from(sent.as_bytes().ct_eq(SECRET.as_bytes())) {
        next.run(request).await
    } else {
        error(StatusCode::UNAUTHORIZED, "invalid internal secret").into_response()
    }
}

/// GET /internal/ping: lets game-server check that it can reach admin-server
async fn ping() -> StatusCode {
    StatusCode::OK
}

/// every internal route, all behind require_secret
pub fn router() -> Router<PgPool> {
    Router::new()
        .route("/internal/ping", get(ping))
        .route_layer(middleware::from_fn(require_secret))
}
