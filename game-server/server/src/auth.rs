use std::sync::LazyLock;

use jsonwebtoken::{Algorithm, DecodingKey, Validation, decode};
use serde::Deserialize;

use crate::{constants::JWT_PUBLIC_KEY_FILE_ENV, lobby::UserId};

//public var to avoid adding another argument to websocket upgrade
pub static PUBLIC_KEY: LazyLock<DecodingKey> = LazyLock::new(|| {
    let path = std::env::var(JWT_PUBLIC_KEY_FILE_ENV)
        .unwrap_or_else(|_| panic!("environment variable {JWT_PUBLIC_KEY_FILE_ENV} is not set"));
    let key = std::fs::read(&path).expect("cannot read the JWT public key");
    DecodingKey::from_ed_pem(&key).expect("invalid JWT public key")
});

// value within the key
#[derive(Deserialize)]
struct Claims {
    sub: String, // account id ("subject" in the JWT standard)
    name: String,
}

/// returns the user if the token is valid
pub fn verify(token: &str) -> Option<UserId> {
    let data = decode::<Claims>(token, &PUBLIC_KEY, &Validation::new(Algorithm::EdDSA)).ok()?;
    Some(UserId {
        account_id: data.claims.sub.parse().ok()?,
        name: data.claims.name,
    })
}
