//! Google login (OAuth 2.0 "authorization code" flow)
use axum::{
    extract::{Query, State},
    http::{HeaderName, StatusCode, header::{LOCATION, SET_COOKIE}},
    response::{AppendHeaders, IntoResponse},
};
use axum_extra::extract::cookie::CookieJar;
use serde::Deserialize;
use sqlx::PgPool;
use std::{env, fs, sync::LazyLock};

use crate::session;

/// short-lived cookie that proves the callback comes from a login we started (CSRF)
const STATE_COOKIE: &str = "oauth_state";

/// these routes are opened by the browser itself, not by fetch: a JSON error would fill
/// the whole page. So an error is a redirect to the game page, like a success
type LoginError = (StatusCode, [(HeaderName, String); 1]);

/// only a code in the URL, never the text: anyone can write a URL, and the popup
/// must not show a stranger's text (web-front/src/auth/googleError.ts has the messages)
fn login_error(code: &str) -> LoginError {
    (StatusCode::SEE_OTHER, [(LOCATION, format!("/?google_error={code}"))])
}

struct GoogleConfig {
    client_id: String,
    client_secret: String,
    redirect_uri: String,
}

/// read once, at first use; None means Google login is not configured
static GOOGLE: LazyLock<Option<GoogleConfig>> = LazyLock::new(|| {
    let client_id = env::var("GOOGLE_CLIENT_ID").unwrap_or_default();
    let redirect_uri = env::var("GOOGLE_REDIRECT_URI").unwrap_or_default();
    let client_secret = env::var("GOOGLE_CLIENT_SECRET_FILE")
        .ok()
        .and_then(|path| fs::read_to_string(path).ok())
        .unwrap_or_default()
        .trim()
        .to_string();

    if client_id.is_empty() || client_secret.is_empty() || redirect_uri.is_empty() {
        tracing::warn!("Google login disabled: client id, secret or redirect URI is missing");
        return None;
    }
    Some(GoogleConfig { client_id, client_secret, redirect_uri })
});

/// GET /api/auth/google: send the browser to Google's login page
pub async fn start() -> Result<impl IntoResponse, LoginError> {
    let Some(google) = GOOGLE.as_ref() else {
        return Err(login_error("not_configured"));
    };

    let state = hex::encode(rand::random::<[u8; 16]>());
    let url = reqwest::Url::parse_with_params(
        "https://accounts.google.com/o/oauth2/v2/auth",
        &[
            ("client_id", google.client_id.as_str()),
            ("redirect_uri", google.redirect_uri.as_str()),
            ("response_type", "code"),
            ("scope", "openid email profile"),
            ("state", state.as_str()),
            ("prompt", "select_account"),
        ],
    )
    .map_err(|_| login_error("failed"))?;

    let cookie = format!(
        "{STATE_COOKIE}={state}; HttpOnly; Secure; SameSite=Lax; Path=/api/auth/google; Max-Age=600"
    );
    Ok((StatusCode::SEE_OTHER, [(LOCATION, url.to_string()), (SET_COOKIE, cookie)]))
}

/// query string Google sends back to /api/auth/google/callback
#[derive(Deserialize)]
pub struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

/// answer of Google's token endpoint (we only need the access token)
#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
}

/// answer of Google's userinfo endpoint
#[derive(Deserialize)]
struct GoogleUser {
    sub: String,
    email: String,
    #[serde(default)]
    email_verified: bool,
}

/// one HTTP client for all calls to Google
static HTTP: LazyLock<reqwest::Client> = LazyLock::new(reqwest::Client::new);

/// GET /api/auth/google/callback: Google sends the browser back here
pub async fn callback(
    State(pool): State<PgPool>,
    jar: CookieJar,
    Query(query): Query<CallbackQuery>,
) -> Result<impl IntoResponse, LoginError> {
    let Some(google) = GOOGLE.as_ref() else {
        return Err(login_error("not_configured"));
    };
    if query.error.is_some() {
        return Err(login_error("cancelled"));
    }

    // the state in the URL must match the cookie set by start(): the login was started here
    let expected = jar.get(STATE_COOKIE).map(|c| c.value().to_string());
    let (Some(code), Some(state), Some(expected)) = (query.code, query.state, expected) else {
        return Err(login_error("failed"));
    };
    if state != expected {
        return Err(login_error("failed"));
    }

    let user = fetch_google_user(google, &code).await.map_err(|e| {
        tracing::warn!(error = %e, "Google token/userinfo request failed");
        login_error("failed")
    })?;

    let user_id = find_or_create_user(&pool, &user).await?;

    let cookie = session::create(&pool, user_id).await.map_err(|e| {
        tracing::error!(error = %e, "cannot create session");
        login_error("failed")
    })?;
    tracing::info!(user_id, "Google login success");

    // logged in: go back to the site, forget the state cookie
    let clear_state =
        format!("{STATE_COOKIE}=; HttpOnly; Secure; SameSite=Lax; Path=/api/auth/google; Max-Age=0");
    Ok((
        StatusCode::SEE_OTHER,
        AppendHeaders([
            (SET_COOKIE, cookie),
            (SET_COOKIE, clear_state),
            (LOCATION, "/".to_string()),
        ]),
    ))
}

/// exchange the one-time code for an access token, then ask Google who the user is
async fn fetch_google_user(google: &GoogleConfig, code: &str) -> Result<GoogleUser, reqwest::Error> {
    let token: TokenResponse = HTTP
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", code),
            ("client_id", google.client_id.as_str()),
            ("client_secret", google.client_secret.as_str()),
            ("redirect_uri", google.redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    HTTP.get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(token.access_token)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

fn db_error(e: sqlx::Error) -> LoginError {
    tracing::error!(error = %e, "Google login database error");
    login_error("failed")
}

/// known Google account -> its user; email already registered -> link it;
/// otherwise -> create a new account without password
async fn find_or_create_user(pool: &PgPool, google: &GoogleUser) -> Result<i64, LoginError> {
    // 1. this Google account already logged in before
    let known = sqlx::query_scalar::<_, i64>("SELECT id FROM users WHERE google_sub = $1")
        .bind(&google.sub)
        .fetch_optional(pool)
        .await
        .map_err(db_error)?;
    if let Some(id) = known {
        return Ok(id);
    }

    // never trust an email Google has not verified
    if !google.email_verified {
        return Err(login_error("email_not_verified"));
    }

    // 2. email already registered: link the Google account to it.
    //    FOR NO KEY UPDATE: nobody can change this account (email link, login) until the commit,
    //    so what we read here is still true when we write
    let mut tx = pool.begin().await.map_err(db_error)?;
    let existing = sqlx::query_as::<_, (i64, Option<String>, bool)>(
        "SELECT id, google_sub, email_verified_at IS NOT NULL FROM users \
         WHERE lower(email) = lower($1) FOR NO KEY UPDATE",
    )
    .bind(&google.email)
    .fetch_optional(&mut *tx)
    .await
    .map_err(db_error)?;
    if let Some((id, old_sub, verified)) = existing {
        // the same Google login, done twice at the same time: the other one has linked it
        if old_sub.as_ref() == Some(&google.sub) {
            return Ok(id);
        }
        // the player had proven with a link that the email is theirs: they keep everything.
        // Otherwise a stranger may have created that account (or the email belonged to another
        // Google account before): remove every old way in (password, sessions, API key)
        let keep_logins = verified && old_sub.is_none();
        if !keep_logins {
            sqlx::query("UPDATE users SET password_hash = NULL WHERE id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
            sqlx::query("DELETE FROM sessions WHERE user_id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
            sqlx::query("DELETE FROM api_keys WHERE user_id = $1")
                .bind(id)
                .execute(&mut *tx)
                .await
                .map_err(db_error)?;
        }

        // after the DELETEs: google_sub is unique, so changing it blocks the creation of an
        // API key. If we then waited for this key's session, both would wait for ever
        sqlx::query(
            "UPDATE users SET google_sub = $1, \
             email_verified_at = coalesce(email_verified_at, now()) WHERE id = $2",
        )
        .bind(&google.sub)
        .bind(id)
        .execute(&mut *tx)
        .await
        .map_err(db_error)?;
        tx.commit().await.map_err(db_error)?;
        tracing::info!(user_id = id, keep_logins, "Google account linked to existing user");
        return Ok(id);
    }
    // nothing to write: gives the connection back to the pool
    drop(tx);

    // 3. new user: username from the email, with a number added if it is taken
    let base = base_username(&google.email);
    for attempt in 0..5 {
        let username = if attempt == 0 {
            base.clone()
        } else {
            format!("{base}{:04}", rand::random::<u16>() % 10000)
        };
        let inserted = sqlx::query_scalar::<_, i64>(
            "INSERT INTO users (username, email, google_sub, email_verified_at) \
             VALUES ($1, $2, $3, now()) RETURNING id",
        )
        .bind(&username)
        .bind(&google.email)
        .bind(&google.sub)
        .fetch_one(pool)
        .await;
        match inserted {
            Ok(id) => {
                tracing::info!(user_id = id, "new user created with Google");
                return Ok(id);
            }
            // username taken: try again with a number
            Err(sqlx::Error::Database(e)) if e.constraint() == Some("users_username_lower_key") => continue,
            Err(e) => return Err(db_error(e)),
        }
    }
    Err(login_error("failed"))
}

/// "Jean.Dupont+x@gmail.com" -> "JeanDupontx": same rules as register (3-20 chars, letters, digits, _ -)
fn base_username(email: &str) -> String {
    let local = email.split('@').next().unwrap_or("");
    let name: String = local
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(15)
        .collect();
    if name.len() < 3 { format!("player{name}") } else { name }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{db, email_links::{self, Purpose}};

    /// what an account still has: (password, sessions, API keys, verified, Google id)
    type Logins = (bool, i64, i64, bool, Option<String>);

    async fn state(pool: &PgPool, id: i64) -> Logins {
        sqlx::query_as(
            "SELECT password_hash IS NOT NULL, \
             (SELECT count(*) FROM sessions WHERE user_id = users.id), \
             (SELECT count(*) FROM api_keys WHERE user_id = users.id), \
             email_verified_at IS NOT NULL, google_sub FROM users WHERE id = $1",
        )
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
    }

    /// an account with a password, a session and an API key, and its future Google user
    async fn account(pool: &PgPool, verified: bool, must_verify: bool) -> (i64, GoogleUser) {
        let name = hex::encode(rand::random::<[u8; 8]>());
        let id = sqlx::query_scalar::<_, i64>(
            "INSERT INTO users (username, email, password_hash, email_verified_at, must_verify_email) \
             VALUES ($1, $1 || '@example.com', 'hash', CASE WHEN $2 THEN now() END, $3) RETURNING id",
        )
        .bind(&name)
        .bind(verified)
        .bind(must_verify)
        .fetch_one(pool)
        .await
        .unwrap();
        session::create(pool, id).await.unwrap();
        sqlx::query("INSERT INTO api_keys (user_id, key_hash) VALUES ($1, $2)")
            .bind(id)
            .bind(session::hash(&name))
            .execute(pool)
            .await
            .unwrap();
        // in upper case: emails are compared without it
        let email = format!("{}@EXAMPLE.com", name.to_uppercase());
        (id, GoogleUser { sub: format!("google-{name}"), email, email_verified: true })
    }

    /// needs a PostgreSQL made for tests, and the POSTGRES_* variables of docker-compose.yml:
    /// cargo test google_ -- --ignored
    #[tokio::test]
    #[ignore = "needs PostgreSQL"]
    async fn google_keeps_the_logins_of_verified_accounts_only() {
        let pool = db::connect().await;
        // (verified, must_verify_email): verified, unverified, created before the rule
        for (verified, must_verify) in [(true, true), (false, true), (false, false)] {
            let (id, google) = account(&pool, verified, must_verify).await;
            let kept = i64::from(verified);
            let expected = (verified, kept, kept, true, Some(google.sub.clone()));
            // the second login finds the Google account and changes nothing
            for _ in 0..2 {
                assert_eq!(find_or_create_user(&pool, &google).await.unwrap(), id);
                assert_eq!(state(&pool, id).await, expected);
            }
        }
    }

    #[tokio::test]
    #[ignore = "needs PostgreSQL"]
    async fn google_replaced_by_another_google_account_removes_the_logins() {
        let pool = db::connect().await;
        let (id, mut google) = account(&pool, true, true).await;
        find_or_create_user(&pool, &google).await.unwrap();
        google.sub.push_str("-other");
        assert_eq!(find_or_create_user(&pool, &google).await.unwrap(), id);
        assert_eq!(state(&pool, id).await, (false, 0, 0, true, Some(google.sub)));
    }

    #[tokio::test]
    #[ignore = "needs PostgreSQL"]
    async fn google_creates_a_verified_account() {
        let pool = db::connect().await;
        let name = hex::encode(rand::random::<[u8; 7]>());
        let google = GoogleUser {
            sub: format!("google-{name}"),
            email: format!("{name}@example.com"),
            email_verified: true,
        };
        let id = find_or_create_user(&pool, &google).await.unwrap();
        assert_eq!(state(&pool, id).await, (false, 0, 0, true, Some(google.sub)));
    }

    /// the link is used while Google login runs: Google waits, then sees a verified account
    #[tokio::test]
    #[ignore = "needs PostgreSQL"]
    async fn google_waits_for_a_verification_in_progress() {
        let pool = db::connect().await;
        let (id, google) = account(&pool, false, true).await;
        let token = email_links::create(&pool, id, Purpose::VerifyEmail).await.unwrap();

        let mut tx = pool.begin().await.unwrap();
        email_links::consume(&mut *tx, &token, Purpose::VerifyEmail).await.unwrap();
        sqlx::query("UPDATE users SET email_verified_at = now() WHERE id = $1")
            .bind(id)
            .execute(&mut *tx)
            .await
            .unwrap();
        let sub = google.sub.clone();
        let other = pool.clone();
        let login = tokio::spawn(async move { find_or_create_user(&other, &google).await.unwrap() });
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        assert!(!login.is_finished());
        tx.commit().await.unwrap();

        assert_eq!(login.await.unwrap(), id);
        assert_eq!(state(&pool, id).await, (true, 1, 1, true, Some(sub)));
    }

    /// an API key is created while Google login runs: Google waits, then deletes this key too
    /// (they must not wait for each other: PostgreSQL would cancel one of them)
    #[tokio::test]
    #[ignore = "needs PostgreSQL"]
    async fn google_waits_for_an_api_key_in_progress() {
        let pool = db::connect().await;
        let (id, google) = account(&pool, false, true).await;
        sqlx::query("DELETE FROM api_keys WHERE user_id = $1").bind(id).execute(&pool).await.unwrap();

        // the two steps of api_key::create, with Google login between them
        let mut tx = pool.begin().await.unwrap();
        sqlx::query("SELECT 1 FROM sessions WHERE user_id = $1 FOR SHARE")
            .bind(id)
            .execute(&mut *tx)
            .await
            .unwrap();
        let sub = google.sub.clone();
        let other = pool.clone();
        let login = tokio::spawn(async move { find_or_create_user(&other, &google).await.unwrap() });
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        assert!(!login.is_finished());
        sqlx::query("INSERT INTO api_keys (user_id, key_hash) VALUES ($1, $2)")
            .bind(id)
            .bind(session::hash(&sub))
            .execute(&mut *tx)
            .await
            .unwrap();
        tx.commit().await.unwrap();

        assert_eq!(login.await.unwrap(), id);
        assert_eq!(state(&pool, id).await, (false, 0, 0, true, Some(sub)));
    }
}
