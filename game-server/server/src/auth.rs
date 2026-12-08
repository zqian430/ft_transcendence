use std::sync::LazyLock;

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::Deserialize;

//public var to avoid adding another argument to websocket upgrade
pub static PUBLIC_KEY: LazyLock<DecodingKey> = LazyLock::new(|| {
    let path = std::env::var("JWT_PUBLIC_KEY_FILE").expect("JWT_PUBLIC_KEY_FILE is not set");
    let key = std::fs::read(&path).expect("cannot read the JWT public key");
    DecodingKey::from_ed_pem(&key).expect("invalid JWT public key")
});

// value within the key
#[derive(Deserialize)]
struct Claims {
    name: String,
}

/// returns the username if the token is valid
pub fn verify(token: &str) -> Option<String> {
    let data = decode::<Claims>(token, &PUBLIC_KEY, &Validation::new(Algorithm::EdDSA)).ok()?;
    Some(data.claims.name)
}
