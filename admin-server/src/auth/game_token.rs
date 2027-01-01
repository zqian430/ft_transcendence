//! Game tokens: short-lived JWTs that tell game-server who the player is
use axum::Json;
use jsonwebtoken::{Algorithm, Header, encode, get_current_timestamp};
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::CONFIG;
use crate::error::{ApiError, internal_error};
use crate::auth::session::CurrentUser;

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
pub async fn create(user: CurrentUser) -> Result<Json<Value>, ApiError> {
    let claims = Claims {
        sub: user.id.to_string(),
        name: user.username,
        exp: get_current_timestamp() + LIFETIME_SECS,
    };
    let token = encode(&Header::new(Algorithm::EdDSA), &claims, &CONFIG.game_token_key)
        .map_err(|e| internal_error("game token signing", e))?;

    Ok(Json(json!({ "token": token })))
}
