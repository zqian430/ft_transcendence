//! the settings given by docker compose, all read here at startup:
//! a missing or broken one stops the server at once, not at the first visitor who needs it
use jsonwebtoken::EncodingKey;
use lettre::message::Mailbox;
use sqlx::postgres::PgConnectOptions;
use std::{env, fs, sync::LazyLock};

pub struct Config {
    pub port: u16,
    pub database: PgConnectOptions,
    /// None: Google login is not configured, the rest of the site works
    pub google: Option<GoogleConfig>,
    /// Ed25519 private key that signs the game tokens
    pub game_token_key: EncodingKey,
    /// secret shared with game-server
    pub internal_secret: String,
    /// public address of the site, without a final "/": the start of every link in an email.
    /// Never use the Host header instead: the sender of the request chooses it
    pub site_url: String,
    pub mail: MailConfig,
}

pub struct GoogleConfig {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
}

/// how to reach the mail server, and the address the emails come from
pub struct MailConfig {
    pub host: String,
    pub port: u16,
    /// user and password; None: Mailpit, which has no password and no encryption
    pub login: Option<(String, String)>,
    pub from: Mailbox,
}

/// main() loads it before anything else
#[cfg(not(test))]
pub static CONFIG: LazyLock<Config> = LazyLock::new(Config::from_env);

/// the tests do not read the environment
#[cfg(test)]
pub static CONFIG: LazyLock<Config> = LazyLock::new(Config::for_tests);

impl Config {
    #[cfg_attr(test, allow(dead_code))]
    fn from_env() -> Self {
        Config {
            port: port("ADMIN_SERVER_PORT"),
            database: PgConnectOptions::new()
                .host(&required("POSTGRES_HOST"))
                .port(port("POSTGRES_PORT"))
                .database(&required("POSTGRES_DB"))
                .username(&required("POSTGRES_USER"))
                .password(&secret("POSTGRES_PASSWORD_FILE")),
            google: google(),
            game_token_key: EncodingKey::from_ed_pem(secret("JWT_PRIVATE_KEY_FILE").as_bytes())
                .unwrap_or_else(|e| panic!("JWT_PRIVATE_KEY_FILE: invalid Ed25519 key: {e}")),
            internal_secret: secret("INTERNAL_API_SECRET_FILE"),
            site_url: required("SITE_URL"),
            mail: mail(),
        }
    }

    #[cfg(test)]
    fn for_tests() -> Self {
        // an Ed25519 private key: this fixed header, then 32 bytes of our choice
        let mut key = hex::decode("302e020100300506032b657004220420").unwrap();
        key.extend([1; 32]);
        Config {
            port: 0,
            database: PgConnectOptions::new(),
            google: None,
            game_token_key: EncodingKey::from_ed_der(&key),
            internal_secret: "internal-secret".to_string(),
            site_url: "https://localhost:8443".to_string(),
            mail: mailpit("localhost".to_string()),
        }
    }
}

/// an environment variable; None if it is missing or empty
fn optional(name: &str) -> Option<String> {
    env::var(name).ok().filter(|value| !value.is_empty())
}

fn required(name: &str) -> String {
    optional(name).unwrap_or_else(|| panic!("environment variable {name} is not set"))
}

fn port(name: &str) -> u16 {
    required(name).parse().unwrap_or_else(|_| panic!("{name} must be a port number"))
}

/// the content of a secret file, without the newline at its end; name: the variable that holds its path
fn secret(name: &str) -> String {
    let path = required(name);
    let content = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));
    let content = content.trim();
    if content.is_empty() {
        panic!("{path} is empty");
    }
    content.to_string()
}

fn google() -> Option<GoogleConfig> {
    // make creates an empty secret file: here it means "not configured", not a mistake
    let client_secret = optional("GOOGLE_CLIENT_SECRET_FILE")
        .and_then(|path| fs::read_to_string(path).ok())
        .map(|content| content.trim().to_string())
        .filter(|content| !content.is_empty());

    let (Some(client_id), Some(client_secret), Some(redirect_uri)) =
        (optional("GOOGLE_CLIENT_ID"), client_secret, optional("GOOGLE_REDIRECT_URI"))
    else {
        tracing::warn!("Google login disabled: client id, secret or redirect URI is missing");
        return None;
    };
    Some(GoogleConfig { client_id, client_secret, redirect_uri })
}

fn mail() -> MailConfig {
    let Some(host) = optional("SMTP_HOST") else {
        tracing::info!("SMTP_HOST is empty: emails go to Mailpit");
        return mailpit(required("MAILPIT_HOST"));
    };
    let port = port("SMTP_PORT");
    tracing::info!("emails go through {host}:{port}");
    MailConfig {
        host,
        port,
        login: Some((required("SMTP_USER"), secret("SMTP_PASSWORD_FILE"))),
        from: required("SMTP_FROM").parse().expect("SMTP_FROM must be an email address"),
    }
}

/// keeps the emails instead of sending them
fn mailpit(host: String) -> MailConfig {
    let from = "noreply@localhost".parse().expect("valid address");
    MailConfig { host, port: 1025, login: None, from }
}
