//! tests of the main routes: they call the server like a browser does, without the network.
//! Each test gets its own empty database, created then deleted by sqlx::test.
//!
//! docker run -d --rm --name test-db -e POSTGRES_PASSWORD=test -p 127.0.0.1:55432:5432 postgres:18
//! DATABASE_URL=postgres://postgres:test@localhost:55432/postgres cargo test tests:: -- --ignored
use axum::{
    Router,
    body::{Body, Bytes, to_bytes},
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

use crate::{
    app,
    auth::{
        email_links::{self, Purpose},
        session,
    },
    config::CONFIG,
};

/// what the server answered
struct Answer {
    status: StatusCode,
    headers: HeaderMap,
    body: Bytes,
}

impl Answer {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.body).expect("the answer is not JSON")
    }

    /// the session cookie given by this answer, as the browser sends it back
    fn cookie(&self) -> Login {
        let cookie = self.headers[header::SET_COOKIE].to_str().unwrap();
        Login::Cookie(cookie.split(';').next().unwrap().to_string())
    }

    /// checks the status and the message of an error
    #[track_caller]
    fn is_error(&self, status: StatusCode, message: &str) {
        assert_eq!((self.status, &self.json()["error"]), (status, &json!(message)));
    }
}

/// how a request says who sends it
enum Login {
    Nobody,
    Cookie(String),
    ApiKey(String),
    GameServer,
}
use Login::Nobody;

async fn send(app: &Router, login: &Login, method: Method, path: &str, kind: &str, body: Body) -> Answer {
    let mut request = Request::builder().method(method).uri(path).header(header::CONTENT_TYPE, kind);
    request = match login {
        Login::Nobody => request,
        Login::Cookie(cookie) => request.header(header::COOKIE, cookie),
        Login::ApiKey(key) => request.header("X-API-Key", key),
        Login::GameServer => {
            request.header(header::AUTHORIZATION, format!("Bearer {}", CONFIG.internal_secret))
        }
    };
    let response = app.clone().oneshot(request.body(body).unwrap()).await.unwrap();
    let (parts, body) = response.into_parts();
    let body = to_bytes(body, usize::MAX).await.unwrap();
    Answer { status: parts.status, headers: parts.headers, body }
}

async fn get(app: &Router, login: &Login, path: &str) -> Answer {
    send(app, login, Method::GET, path, "", Body::empty()).await
}

async fn delete(app: &Router, login: &Login, path: &str) -> Answer {
    send(app, login, Method::DELETE, path, "", Body::empty()).await
}

async fn post(app: &Router, login: &Login, path: &str, body: Value) -> Answer {
    send(app, login, Method::POST, path, "application/json", Body::from(body.to_string())).await
}

async fn put(app: &Router, login: &Login, path: &str, body: Value) -> Answer {
    send(app, login, Method::PUT, path, "application/json", Body::from(body.to_string())).await
}

/// a logged-in user, written directly in the database: hashing a password is slow
async fn user(pool: &PgPool, name: &str) -> (i64, Login) {
    let id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO users (username, email) VALUES ($1, $1 || '@example.com') RETURNING id",
    )
    .bind(name)
    .fetch_one(pool)
    .await
    .unwrap();
    let cookie = session::create(pool, id).await.unwrap();
    (id, Login::Cookie(cookie.split(';').next().unwrap().to_string()))
}

/// the API key of a new user
async fn api_user(app: &Router, pool: &PgPool, name: &str) -> Login {
    let (_, login) = user(pool, name).await;
    let answer = post(app, &login, "/api/auth/api-key", json!({})).await;
    assert_eq!(answer.status, StatusCode::OK);
    Login::ApiKey(answer.json()["api_key"].as_str().unwrap().to_string())
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn routes_refuse_a_visitor(pool: PgPool) {
    let app = app(pool.clone());
    let expired = user(&pool, "expired").await.1;
    sqlx::query("UPDATE sessions SET expires_at = now()").execute(&pool).await.unwrap();

    for login in [Nobody, Login::Cookie("session=wrong".to_string()), expired] {
        for (method, path) in [
            (Method::GET, "/api/auth/game-token"),
            (Method::POST, "/api/auth/api-key"),
            (Method::PUT, "/api/users/me"),
            (Method::PUT, "/api/users/me/avatar"),
            (Method::GET, "/api/users/1"),
            (Method::GET, "/api/users/1/avatar"),
            (Method::GET, "/api/users/1/stats"),
            (Method::GET, "/api/users/1/games"),
            (Method::GET, "/api/users/1/achievements"),
            (Method::GET, "/api/leaderboard"),
            (Method::GET, "/api/friends"),
            (Method::POST, "/api/friends"),
            (Method::PUT, "/api/friends/1"),
            (Method::DELETE, "/api/friends/1"),
            (Method::GET, "/api/friends/1/messages"),
            (Method::POST, "/api/friends/1/messages"),
            (Method::PUT, "/api/friends/1/messages/read"),
        ] {
            let answer = send(&app, &login, method, path, "", Body::empty()).await;
            answer.is_error(StatusCode::UNAUTHORIZED, "not logged in");
        }
    }

    for login in [Nobody, Login::ApiKey("wrong".to_string())] {
        for (method, path) in [
            (Method::GET, "/api/decks"),
            (Method::POST, "/api/decks"),
            (Method::GET, "/api/decks/1"),
            (Method::PUT, "/api/decks/1"),
            (Method::DELETE, "/api/decks/1"),
            (Method::GET, "/api/decks/export"),
            (Method::POST, "/api/decks/import"),
            (Method::POST, "/api/decks/bulk-delete"),
        ] {
            let answer = send(&app, &login, method, path, "", Body::empty()).await;
            answer.is_error(StatusCode::UNAUTHORIZED, "missing or invalid API key");
        }
    }
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn account_from_register_to_logout(pool: PgPool) {
    let app = app(pool.clone());
    let form = json!({ "username": "Alice", "email": "alice@example.com", "password": "password1" });
    let answer = post(&app, &Nobody, "/api/auth/register", form).await;
    assert_eq!(answer.status, StatusCode::CREATED);
    let alice = answer.json();
    assert_eq!(alice["username"], "Alice");
    let id = alice["id"].as_i64().unwrap();

    // the email is not verified yet
    let form = json!({ "email": "ALICE@example.com", "password": "password1" });
    let answer = post(&app, &Nobody, "/api/auth/login", form.clone()).await;
    assert_eq!(answer.status, StatusCode::FORBIDDEN);
    assert_eq!(answer.json()["code"], "email_not_verified");

    // the real link is in an email: make another one
    let token = email_links::create(&pool, id, Purpose::VerifyEmail).await.unwrap();
    let link = json!({ "token": token });
    let answer = post(&app, &Nobody, "/api/auth/verify-email", link.clone()).await;
    assert_eq!((answer.status, answer.json()), (StatusCode::OK, alice.clone()));
    let answer = post(&app, &Nobody, "/api/auth/verify-email", link).await;
    assert_eq!(answer.status, StatusCode::BAD_REQUEST);
    assert_eq!(answer.json()["code"], "invalid_link");

    let answer = post(&app, &Nobody, "/api/auth/login", form).await;
    assert_eq!((answer.status, answer.json()), (StatusCode::OK, alice.clone()));
    let login = answer.cookie();
    assert_eq!(get(&app, &login, "/api/auth/me").await.json(), alice);
    assert_eq!(get(&app, &login, "/api/auth/game-token").await.status, StatusCode::OK);

    let answer = post(&app, &login, "/api/auth/logout", json!({})).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    let answer = get(&app, &login, "/api/auth/me").await;
    assert_eq!((answer.status, answer.json()), (StatusCode::OK, Value::Null));
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn register_and_login_refuse_bad_forms(pool: PgPool) {
    let app = app(pool.clone());
    user(&pool, "taken").await;

    for (username, email, password, status, field) in [
        ("a", "a@example.com", "password1", StatusCode::BAD_REQUEST, "username"),
        ("alice", "example.com", "password1", StatusCode::BAD_REQUEST, "email"),
        ("alice", "a@example.com", "short", StatusCode::BAD_REQUEST, "password"),
        ("TAKEN", "a@example.com", "password1", StatusCode::CONFLICT, "username"),
        ("alice", "TAKEN@example.com", "password1", StatusCode::CONFLICT, "email"),
    ] {
        let form = json!({ "username": username, "email": email, "password": password });
        let answer = post(&app, &Nobody, "/api/auth/register", form).await;
        assert_eq!((answer.status, &answer.json()["field"]), (status, &json!(field)));
    }

    // "taken" has no password, "nobody" does not exist: same answer
    for email in ["taken@example.com", "nobody@example.com"] {
        let form = json!({ "email": email, "password": "password1" });
        let answer = post(&app, &Nobody, "/api/auth/login", form).await;
        answer.is_error(StatusCode::UNAUTHORIZED, "invalid email or password");
    }

    for (kind, body, status, message) in [
        ("text/plain", "{}", StatusCode::UNSUPPORTED_MEDIA_TYPE, "Content-Type must be application/json"),
        ("application/json", "{", StatusCode::BAD_REQUEST, "malformed JSON"),
        ("application/json", "{}", StatusCode::UNPROCESSABLE_ENTITY, "missing or invalid field"),
    ] {
        let answer =
            send(&app, &Nobody, Method::POST, "/api/auth/login", kind, Body::from(body)).await;
        answer.is_error(status, message);
    }
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn password_reset_closes_the_old_accesses(pool: PgPool) {
    let app = app(pool.clone());
    let (id, old_login) = user(&pool, "alice").await;
    let answer = post(&app, &old_login, "/api/auth/api-key", json!({})).await;
    let old_key = Login::ApiKey(answer.json()["api_key"].as_str().unwrap().to_string());
    assert_eq!(get(&app, &old_key, "/api/decks").await.status, StatusCode::OK);

    for email in ["alice@example.com", "nobody@example.com"] {
        let answer = post(&app, &Nobody, "/api/auth/forgot-password", json!({ "email": email })).await;
        assert_eq!(answer.status, StatusCode::NO_CONTENT);
    }

    // in the database, like the link of the email. Wait for the one made in the background,
    // or it would replace ours
    while sqlx::query("SELECT 1 FROM email_links").fetch_optional(&pool).await.unwrap().is_none() {
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    let token = email_links::create(&pool, id, Purpose::ResetPassword).await.unwrap();
    let link = json!({ "token": token });
    let answer = post(&app, &Nobody, "/api/auth/check-reset-link", link.clone()).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);

    // a refused password does not use the link
    let form = json!({ "token": token, "password": "short" });
    let answer = post(&app, &Nobody, "/api/auth/reset-password", form).await;
    assert_eq!((answer.status, &answer.json()["field"]), (StatusCode::BAD_REQUEST, &json!("password")));
    let form = json!({ "token": token, "password": "password2" });
    let answer = post(&app, &Nobody, "/api/auth/reset-password", form).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);

    let answer = post(&app, &Nobody, "/api/auth/check-reset-link", link).await;
    assert_eq!(answer.json()["code"], "invalid_link");
    assert_eq!(get(&app, &old_login, "/api/auth/me").await.json(), Value::Null);
    assert_eq!(get(&app, &old_key, "/api/decks").await.status, StatusCode::UNAUTHORIZED);
    let form = json!({ "email": "alice@example.com", "password": "password2" });
    assert_eq!(post(&app, &Nobody, "/api/auth/login", form).await.status, StatusCode::OK);
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn profile_and_avatar(pool: PgPool) {
    let app = app(pool.clone());
    let (alice, login) = user(&pool, "alice").await;
    user(&pool, "bob").await;
    let page = format!("/api/users/{alice}");

    let form = json!({ "username": "Alice2", "bio": " hello " });
    let answer = put(&app, &login, "/api/users/me", form).await;
    let profile = answer.json();
    assert_eq!(answer.status, StatusCode::OK);
    assert_eq!((&profile["username"], &profile["bio"]), (&json!("Alice2"), &json!("hello")));
    assert_eq!(get(&app, &login, &page).await.json(), profile);
    get(&app, &login, "/api/users/999").await.is_error(StatusCode::NOT_FOUND, "user not found");

    let long = "a".repeat(201);
    for (username, bio, status, field) in [
        ("BOB", "", StatusCode::CONFLICT, "username"),
        ("a b", "", StatusCode::BAD_REQUEST, "username"),
        ("alice", long.as_str(), StatusCode::BAD_REQUEST, "bio"),
    ] {
        let form = json!({ "username": username, "bio": bio });
        let answer = put(&app, &login, "/api/users/me", form).await;
        assert_eq!((answer.status, &answer.json()["field"]), (status, &json!(field)));
    }

    // no avatar yet: the default picture. Then this picture is sent back as a new avatar
    let avatar = format!("{page}/avatar");
    let default = get(&app, &login, &avatar).await;
    assert_eq!(default.status, StatusCode::OK);
    assert_eq!(default.headers[header::CONTENT_TYPE], "image/png");
    let me = "/api/users/me/avatar";
    let answer = send(&app, &login, Method::PUT, me, "", Body::from(default.body)).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&app, &login, &avatar).await.status, StatusCode::OK);

    let answer = send(&app, &login, Method::PUT, me, "", Body::from("text")).await;
    answer.is_error(StatusCode::BAD_REQUEST, "avatar: not a valid PNG or JPEG");
    let answer = send(&app, &login, Method::PUT, me, "", Body::from(vec![0; 1024 * 1024 + 1])).await;
    answer.is_error(StatusCode::PAYLOAD_TOO_LARGE, "avatar: 1 MB maximum");
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn friends_and_messages(pool: PgPool) {
    let app = app(pool.clone());
    let (alice, as_alice) = user(&pool, "alice").await;
    let (bob, as_bob) = user(&pool, "bob").await;
    let ask = |name: &str| json!({ "username": name });
    let alice_to_bob = format!("/api/friends/{bob}/messages");
    let bob_to_alice = format!("/api/friends/{alice}/messages");

    let answer = post(&app, &as_alice, "/api/friends", ask("alice")).await;
    answer.is_error(StatusCode::BAD_REQUEST, "you cannot add yourself");
    let answer = post(&app, &as_alice, "/api/friends", ask("nobody")).await;
    answer.is_error(StatusCode::NOT_FOUND, "user not found");
    assert_eq!(post(&app, &as_alice, "/api/friends", ask("BOB")).await.status, StatusCode::CREATED);
    assert_eq!(post(&app, &as_alice, "/api/friends", ask("bob")).await.status, StatusCode::CONFLICT);
    assert_eq!(get(&app, &as_alice, "/api/friends").await.json()[0]["status"], "sent");
    assert_eq!(get(&app, &as_bob, "/api/friends").await.json()[0]["status"], "received");

    // no message before the request is accepted, and only the other one can accept it
    let hello = json!({ "text": " hello " });
    let answer = post(&app, &as_alice, &alice_to_bob, hello.clone()).await;
    answer.is_error(StatusCode::NOT_FOUND, "this user is not your friend");
    let answer = put(&app, &as_alice, &format!("/api/friends/{bob}"), json!({})).await;
    answer.is_error(StatusCode::NOT_FOUND, "no friend request from this user");
    let answer = put(&app, &as_bob, &format!("/api/friends/{alice}"), json!({})).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);

    assert_eq!(post(&app, &as_alice, &alice_to_bob, hello.clone()).await.status, StatusCode::CREATED);
    let messages = get(&app, &as_bob, &bob_to_alice).await.json();
    assert_eq!(messages.as_array().unwrap().len(), 1);
    assert_eq!((&messages[0]["text"], &messages[0]["sender_id"]), (&json!("hello"), &json!(alice)));
    assert_eq!(get(&app, &as_bob, "/api/friends").await.json()[0]["unread"], 1);
    let last = json!({ "last_id": messages[0]["id"] });
    let answer = put(&app, &as_bob, &format!("{bob_to_alice}/read"), last).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&app, &as_bob, "/api/friends").await.json()[0]["unread"], 0);

    let answer = post(&app, &as_alice, &alice_to_bob, json!({ "text": " " })).await;
    answer.is_error(StatusCode::BAD_REQUEST, "message: 1 to 500 characters");
    let answer = get(&app, &as_alice, &format!("{alice_to_bob}?after=x")).await;
    answer.is_error(StatusCode::BAD_REQUEST, "after and before must be message ids");
    for _ in 0..9 {
        let answer = post(&app, &as_alice, &alice_to_bob, hello.clone()).await;
        assert_eq!(answer.status, StatusCode::CREATED);
    }
    let answer = post(&app, &as_alice, &alice_to_bob, hello).await;
    answer.is_error(StatusCode::TOO_MANY_REQUESTS, "too many messages, wait a few seconds");

    let friend = format!("/api/friends/{alice}");
    assert_eq!(delete(&app, &as_bob, &friend).await.status, StatusCode::NO_CONTENT);
    let answer = delete(&app, &as_bob, &friend).await;
    answer.is_error(StatusCode::NOT_FOUND, "no friend or request with this user");
    let answer = get(&app, &as_bob, &bob_to_alice).await;
    answer.is_error(StatusCode::NOT_FOUND, "this user is not your friend");
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn decks(pool: PgPool) {
    let app = app(pool.clone());
    let alice = api_user(&app, &pool, "alice").await;
    let bob = api_user(&app, &pool, "bob").await;
    let cards = ["Archer", "Bombo", "Tower", "Wall", "Fireball", "Shield", "Freeze", "Heal"];
    let deck = |name: &str| json!({ "name": name, "cards": cards });

    let answer = post(&app, &alice, "/api/decks", deck("Rush")).await;
    assert_eq!(answer.status, StatusCode::CREATED);
    let id = answer.json()["id"].as_i64().unwrap();
    let page = format!("/api/decks/{id}");
    let answer = post(&app, &alice, "/api/decks", deck("rush")).await;
    answer.is_error(StatusCode::CONFLICT, "you already have a deck with this name");
    let answer = post(&app, &alice, "/api/decks", json!({ "name": "Small", "cards": [] })).await;
    answer.is_error(StatusCode::BAD_REQUEST, "cards: a deck has exactly 8 cards");
    assert_eq!(put(&app, &alice, &page, deck("Slow")).await.json()["name"], "Slow");
    assert_eq!(get(&app, &alice, &page).await.json()["name"], "Slow");

    // the deck of someone else does not exist for bob
    get(&app, &bob, &page).await.is_error(StatusCode::NOT_FOUND, "deck not found");
    put(&app, &bob, &page, deck("Bob")).await.is_error(StatusCode::NOT_FOUND, "deck not found");
    delete(&app, &bob, &page).await.is_error(StatusCode::NOT_FOUND, "deck not found");

    // what is exported can be imported by another player
    for format in ["json", "csv"] {
        let file = get(&app, &alice, &format!("/api/decks/export?format={format}")).await;
        assert_eq!(file.status, StatusCode::OK);
        let import = format!("/api/decks/import?format={format}");
        let answer = send(&app, &bob, Method::POST, &import, "", Body::from(file.body)).await;
        assert_eq!((answer.status, answer.json()), (StatusCode::OK, json!({ "imported": 1 })));
    }
    let answer = get(&app, &alice, "/api/decks/export?format=xml").await;
    answer.is_error(StatusCode::BAD_REQUEST, "format: json or csv");

    // one unknown id: nothing is deleted
    let answer = post(&app, &alice, "/api/decks/bulk-delete", json!({ "ids": [id, 999] })).await;
    answer.is_error(StatusCode::NOT_FOUND, "deck not found");
    let answer = post(&app, &alice, "/api/decks/bulk-delete", json!({ "ids": [id, id] })).await;
    assert_eq!(answer.status, StatusCode::NO_CONTENT);
    assert_eq!(get(&app, &alice, "/api/decks").await.json(), json!([]));
    assert_eq!(get(&app, &bob, "/api/decks").await.json().as_array().unwrap().len(), 1);
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn internal_routes_need_the_secret(pool: PgPool) {
    let app = app(pool);
    assert_eq!(get(&app, &Nobody, "/health").await.status, StatusCode::OK);
    let secret = "invalid internal secret";
    get(&app, &Nobody, "/internal/ping").await.is_error(StatusCode::UNAUTHORIZED, secret);
    let answer = post(&app, &Nobody, "/internal/games", json!({})).await;
    answer.is_error(StatusCode::UNAUTHORIZED, secret);
    assert_eq!(get(&app, &Login::GameServer, "/internal/ping").await.status, StatusCode::OK);
}

/// (user_id, team, rank) of every saved player
async fn saved_players(pool: &PgPool) -> Vec<(i64, i32, i32)> {
    sqlx::query_as("SELECT user_id, team, rank FROM game_players ORDER BY team, user_id")
        .fetch_all(pool)
        .await
        .unwrap()
}

const GAME: &str = "0b9f7e0c-3c55-4c0e-9f43-5b6d1a2c7e11";

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn a_game_is_saved_once(pool: PgPool) {
    let app = app(pool.clone());
    let mut ids = Vec::new();
    for name in ["alice", "bob", "carol", "dave"] {
        ids.push(user(&pool, name).await.0);
    }
    let game = json!({ "id": GAME, "duration_seconds": 754, "teams": [
        { "rank": 2, "players": [ids[0], ids[1]] },
        { "rank": 1, "players": [ids[2], ids[3]] },
    ] });

    // game-server sends it again, even at the same time, if it did not get our answer
    let send = || post(&app, &Login::GameServer, "/internal/games", game.clone());
    let (first, second) = tokio::join!(send(), send());
    let mut statuses = [first.status, second.status];
    statuses.sort();
    assert_eq!(statuses, [StatusCode::OK, StatusCode::CREATED]);
    assert_eq!(send().await.status, StatusCode::OK);

    let games = sqlx::query_as::<_, (String, i32, i32, i32)>(
        "SELECT id::text, nb_teams, team_size, duration_seconds FROM games",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(games, [(GAME.to_string(), 2, 2, 754)]);
    let expected = [(ids[0], 1, 2), (ids[1], 1, 2), (ids[2], 2, 1), (ids[3], 2, 1)];
    assert_eq!(saved_players(&pool).await, expected);
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn wrong_game_results_are_refused(pool: PgPool) {
    let app = app(pool.clone());
    let a = user(&pool, "alice").await.0;
    let b = user(&pool, "bob").await.0;
    let c = user(&pool, "carol").await.0;
    // teams: (rank, players)
    let game = |duration: i32, teams: &[(i32, &[i64])]| {
        let teams: Vec<Value> =
            teams.iter().map(|(rank, players)| json!({ "rank": rank, "players": players })).collect();
        json!({ "id": GAME, "duration_seconds": duration, "teams": teams })
    };

    for (body, message) in [
        (game(-1, &[(1, &[a]), (2, &[b])]), "duration_seconds"),
        (game(60, &[]), "teams"),
        (game(60, &[(1, &[a])]), "teams"),
        (game(60, &[(1, &[]), (2, &[])]), "players: every team"),
        (game(60, &[(1, &[a, b]), (2, &[c])]), "players: every team"),
        (game(60, &[(1, &[a]), (2, &[a])]), "players: the same account"),
        (game(60, &[(1, &[a]), (1, &[b])]), "rank"),
        (game(60, &[(0, &[a]), (2, &[b])]), "rank"),
        (game(60, &[(1, &[a]), (3, &[b])]), "rank"),
        (game(60, &[(1, &[a]), (2, &[999])]), "players: unknown account"),
    ] {
        let answer = post(&app, &Login::GameServer, "/internal/games", body).await;
        assert_eq!(answer.status, StatusCode::BAD_REQUEST);
        let error = answer.json()["error"].as_str().unwrap().to_string();
        assert!(error.starts_with(message), "{error}");
    }
    let body = json!({ "id": "42", "duration_seconds": 60, "teams": [] });
    let answer = post(&app, &Login::GameServer, "/internal/games", body).await;
    answer.is_error(StatusCode::UNPROCESSABLE_ENTITY, "missing or invalid field");

    // nothing was saved, not even the game with an unknown account: the same id still works.
    // Time over with two teams left: both lost with rank 2
    let answer = post(
        &app,
        &Login::GameServer,
        "/internal/games",
        game(1200, &[(2, &[a]), (3, &[b]), (2, &[c])]),
    )
    .await;
    assert_eq!(answer.status, StatusCode::CREATED);
    assert_eq!(saved_players(&pool).await, [(a, 1, 2), (b, 2, 3), (c, 3, 2)]);
}

/// saves games of alice against bob: (rank of alice, rank of bob)
async fn play(app: &Router, a: i64, b: i64, results: &[(i32, i32)]) {
    for (rank_a, rank_b) in results {
        let game = json!({
            "id": uuid::Uuid::from_u128(rand::random()),
            "duration_seconds": 60,
            "teams": [{ "rank": rank_a, "players": [a] }, { "rank": rank_b, "players": [b] }],
        });
        let answer = post(app, &Login::GameServer, "/internal/games", game).await;
        assert_eq!(answer.status, StatusCode::CREATED);
    }
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn stats_count_the_games_of_a_player(pool: PgPool) {
    let app = app(pool.clone());
    let (a, alice) = user(&pool, "alice").await;
    let b = user(&pool, "bob").await.0;
    let c = user(&pool, "carol").await.0;

    // alice wins 4 times, loses 3 times, then the time is over: nobody wins. carol never plays
    play(&app, a, b, &[(1, 2), (1, 2), (1, 2), (1, 2), (2, 1), (2, 1), (2, 1), (2, 2)]).await;

    for (id, games, wins, losses, xp, level) in [
        (a, 8, 4, 4, 500, 2), // exactly enough for level 2
        (b, 8, 3, 5, 425, 1),
        (c, 0, 0, 0, 0, 1),
    ] {
        let answer = get(&app, &alice, &format!("/api/users/{id}/stats")).await;
        assert_eq!(answer.status, StatusCode::OK);
        let expected = json!({ "games": games, "wins": wins, "losses": losses, "xp": xp, "level": level });
        assert_eq!(answer.json(), expected);
    }
    let answer = get(&app, &alice, "/api/users/999/stats").await;
    answer.is_error(StatusCode::NOT_FOUND, "user not found");
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn leaderboard_shows_the_best_players(pool: PgPool) {
    let app = app(pool.clone());
    let (_, visitor) = user(&pool, "visitor").await; // never plays
    assert_eq!(get(&app, &visitor, "/api/leaderboard").await.json(), json!([]));

    // 26 games: 26 winners, then 26 losers, all equal
    let mut logins = Vec::new();
    for n in 0..26 {
        let (winner, _) = user(&pool, &format!("winner{n}")).await;
        let (loser, login) = user(&pool, &format!("loser{n}")).await;
        play(&app, winner, loser, &[(1, 2)]).await;
        logins.push((loser, login));
    }

    let places = get(&app, &visitor, "/api/leaderboard").await.json();
    let places = places.as_array().unwrap();
    assert_eq!(places.len(), 50);
    assert_eq!((&places[0]["position"], &places[0]["xp"]), (&json!(1), &json!(100)));
    assert_eq!((&places[25]["position"], &places[25]["xp"]), (&json!(1), &json!(100)));
    assert_eq!((&places[26]["position"], &places[26]["xp"]), (&json!(27), &json!(25)));

    // the last player is below the 50 lines: only they see their own line
    let (last, login) = &logins[25];
    let places = get(&app, login, "/api/leaderboard").await.json();
    let expected = json!({
        "position": 27, "user_id": last, "username": "loser25", "games": 1, "wins": 0, "xp": 25, "level": 1,
    });
    assert_eq!((places.as_array().unwrap().len(), &places[50]), (51, &expected));
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn history_shows_the_past_games(pool: PgPool) {
    let app = app(pool.clone());
    let (a, alice) = user(&pool, "alice").await;
    let b = user(&pool, "bob").await.0;
    let c = user(&pool, "carol").await.0;
    let d = user(&pool, "dave").await.0;

    // alice and bob lose against carol and dave
    let game = json!({ "id": GAME, "duration_seconds": 754, "teams": [
        { "rank": 2, "players": [a, b] },
        { "rank": 1, "players": [c, d] },
    ] });
    assert_eq!(post(&app, &Login::GameServer, "/internal/games", game).await.status, StatusCode::CREATED);
    sqlx::query("UPDATE games SET ended_at = '2026-12-01 20:30:00+00'").execute(&pool).await.unwrap();

    let answer = get(&app, &alice, &format!("/api/users/{a}/games")).await;
    assert_eq!(answer.status, StatusCode::OK);
    let expected = json!([{
        "id": GAME, "ended_at": "2026-12-01T20:30:00Z", "duration_seconds": 754, "nb_teams": 2, "rank": 2,
        "teammates": [{ "id": b, "username": "bob", "rank": 2 }],
        "opponents": [
            { "id": c, "username": "carol", "rank": 1 },
            { "id": d, "username": "dave", "rank": 1 },
        ],
    }]);
    assert_eq!(answer.json(), expected);

    // the most recent first, each game with its own players, and 50 games at most
    play(&app, a, d, &[(1, 2)]).await;
    let games = get(&app, &alice, &format!("/api/users/{a}/games")).await.json();
    assert_eq!((&games[0]["rank"], &games[1]["rank"]), (&json!(1), &json!(2)));
    assert_eq!(games[0]["teammates"], json!([]));
    assert_eq!(games[0]["opponents"], json!([{ "id": d, "username": "dave", "rank": 2 }]));
    play(&app, a, d, &[(1, 2); 50]).await;
    let games = get(&app, &alice, &format!("/api/users/{a}/games")).await.json();
    assert_eq!(games.as_array().unwrap().len(), 50);

    // bob only has the first one
    let games = get(&app, &alice, &format!("/api/users/{b}/games")).await.json();
    assert_eq!((games.as_array().unwrap().len(), &games[0]["id"]), (1, &json!(GAME)));
    assert_eq!(get(&app, &alice, "/api/users/999/games").await.json(), json!([]));
}

/// (name, progress, goal) of every achievement of a player
async fn achievements(app: &Router, login: &Login, id: i64) -> Value {
    let answer = get(app, login, &format!("/api/users/{id}/achievements")).await;
    assert_eq!(answer.status, StatusCode::OK);
    let list = answer.json();
    list.as_array().unwrap().iter().map(|a| json!([a["name"], a["progress"], a["goal"]])).collect()
}

#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn achievements_follow_the_games(pool: PgPool) {
    let app = app(pool.clone());
    let (a, alice) = user(&pool, "alice").await;
    let b = user(&pool, "bob").await.0;
    let c = user(&pool, "carol").await.0;
    let d = user(&pool, "dave").await.0;
    let expected = |progress: [i64; 6]| {
        json!([
            ["First game", progress[0], 1],
            ["Regular", progress[1], 10],
            ["Veteran", progress[2], 50],
            ["First win", progress[3], 1],
            ["Champion", progress[4], 10],
            ["Team player", progress[5], 1],
        ])
    };
    assert_eq!(achievements(&app, &alice, a).await, expected([0; 6]));

    // alice wins 11 times alone: the progress stops at the goal, and it is not a team win
    play(&app, a, b, &[(1, 2); 11]).await;
    assert_eq!(achievements(&app, &alice, a).await, expected([1, 10, 11, 1, 10, 0]));
    assert_eq!(achievements(&app, &alice, b).await, expected([1, 10, 11, 0, 0, 0]));

    // a game in teams: only the winners unlock "Team player"
    let game = json!({ "id": GAME, "duration_seconds": 60, "teams": [
        { "rank": 1, "players": [a, b] },
        { "rank": 2, "players": [c, d] },
    ] });
    assert_eq!(post(&app, &Login::GameServer, "/internal/games", game).await.status, StatusCode::CREATED);
    assert_eq!(achievements(&app, &alice, a).await, expected([1, 10, 12, 1, 10, 1]));
    assert_eq!(achievements(&app, &alice, c).await, expected([1, 1, 1, 0, 0, 0]));
}

/// the details of a database error are for the logs, never for the visitor
#[sqlx::test]
#[ignore = "needs PostgreSQL"]
async fn database_errors_are_hidden(pool: PgPool) {
    let app = app(pool.clone());
    let (_, login) = user(&pool, "alice").await;
    sqlx::query("DROP TABLE decks, messages, friendships CASCADE").execute(&pool).await.unwrap();
    let answer = get(&app, &login, "/api/friends").await;
    answer.is_error(StatusCode::INTERNAL_SERVER_ERROR, "internal error");
    pool.close().await;
    for path in ["/api/auth/me", "/api/auth/game-token", "/api/users/1"] {
        let answer = get(&app, &login, path).await;
        answer.is_error(StatusCode::INTERNAL_SERVER_ERROR, "internal error");
    }
}
