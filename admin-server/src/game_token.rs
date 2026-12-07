//! Game tokens: short-lived JWTs that tell game-server who the player is
use jsonwebtoken::EncodingKey;
use std::{env, fs, sync::LazyLock};

/// Ed25519 private key that signs game tokens; loaded at startup (see main.rs)
pub static SIGNING_KEY: LazyLock<EncodingKey> = LazyLock::new(|| {
    let path = env::var("JWT_PRIVATE_KEY_FILE")
        .unwrap_or_else(|_| panic!("environment variable JWT_PRIVATE_KEY_FILE is not set"));
    let pem = fs::read(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    EncodingKey::from_ed_pem(&pem).unwrap_or_else(|e| panic!("invalid Ed25519 key in {path}: {e}"))
});
