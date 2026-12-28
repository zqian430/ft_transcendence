//! Game tokens: short-lived JWTs that tell game-server who the player is
use axum::{Json, extract::State, http::StatusCode};
use axum_extra::extract::cookie::CookieJar;
use jsonwebtoken::{Algorithm, EncodingKey, Header, encode, get_current_timestamp};
use serde::Serialize;
use serde_json::{Value, json};
use sqlx::PgPool;
use std::{env, fs, sync::LazyLock};

use crate::error::{ApiError, error, internal_error};
use crate::session;

/// Ed25519 private key that signs game tokens; loaded at startup (see main.rs)
pub static SIGNING_KEY: LazyLock<EncodingKey> = LazyLock::new(|| {
    let path = env::var("JWT_PRIVATE_KEY_FILE")
        .unwrap_or_else(|_| panic!("environment variable JWT_PRIVATE_KEY_FILE is not set"));
    let pem = fs::read(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    EncodingKey::from_ed_pem(&pem).unwrap_or_else(|e| panic!("invalid Ed25519 key in {path}: {e}"))
});

/// how long a game token is valid: just enough to open the game WebSocket
const LIFETIME_SECS: u64 = 60;

/// what the token says; game-server reads it after checking the signature
#[derive(Serialize)]
struct Claims {
    sub: String,  // user id ("subject"); the JWT standard wants a string
    name: String, // username, to show in the game
    exp: u64,     // expiry, in seconds since 1970-01-01
}

/// GET /api/auth/game-token: a logged-in user gets a token to open the game WebSocket
pub async fn create(
    State(pool): State<PgPool>,
    jar: CookieJar,
) -> Result<Json<Value>, ApiError> {
    let Some((id, username)) = session::current_user(&pool, &jar).await? else {
        return Err(error(StatusCode::UNAUTHORIZED, "not logged in"));
    };

    let claims = Claims {
        sub: id.to_string(),
        name: username,
        exp: get_current_timestamp() + LIFETIME_SECS,
    };
    let token = encode(&Header::new(Algorithm::EdDSA), &claims, &SIGNING_KEY)
        .map_err(|e| internal_error("game token signing", e))?;

    Ok(Json(json!({ "token": token })))
}
