//! Internal channel: routes that only game-server may call (nginx never forwards them)
use axum::{
    Router,
    extract::Request,
    http::{StatusCode, header::AUTHORIZATION},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use sqlx::PgPool;
use subtle::ConstantTimeEq;

use crate::config::CONFIG;
use crate::error::error;
use crate::games;

/// middleware: lets a request through only if it carries "Authorization: Bearer <secret>"
pub async fn require_secret(request: Request, next: Next) -> Response {
    let sent = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .unwrap_or("");

    // constant-time comparison: the time taken does not tell how many characters match
    if bool::from(sent.as_bytes().ct_eq(CONFIG.internal_secret.as_bytes())) {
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
        .route("/internal/games", post(games::create))
        .route_layer(middleware::from_fn(require_secret))
}
