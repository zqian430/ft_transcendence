//! who is online, and the WebSocket that tells a page when its friends list or a conversation has changed.
//! Online = at least one open connection
use axum::{
    body::Bytes,
    extract::{
        State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use axum_extra::extract::cookie::CookieJar;
use sqlx::PgPool;
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
    time::Duration,
};
use tokio::sync::watch;

use crate::error::ApiError;
use crate::friends;
use crate::session;

/// how often we check that the browser is still there
const PING_EVERY: Duration = Duration::from_secs(30);

/// time to come back before being shown offline: changing page closes the connection too
const GRACE: Duration = Duration::from_secs(3);

/// one bell per online user: every open tab of this user listens to it.
/// In memory only: after a restart, the browsers connect again
static BELLS: LazyLock<Mutex<HashMap<i64, watch::Sender<()>>>> = LazyLock::new(Mutex::default);

pub fn is_online(user_id: i64) -> bool {
    BELLS.lock().unwrap().contains_key(&user_id)
}

/// tells every open tab of this user that their friends list or a conversation has changed
pub fn ring(user_id: i64) {
    if let Some(bell) = BELLS.lock().unwrap().get(&user_id) {
        bell.send_replace(());
    }
}

/// one more connection for this user; true if it is the first one
fn add_connection(user_id: i64) -> (watch::Receiver<()>, bool) {
    let mut bells = BELLS.lock().unwrap();
    let first = !bells.contains_key(&user_id);
    let bell = bells.entry(user_id).or_default();
    (bell.subscribe(), first)
}

/// one connection less for this user; true if it was the last one
fn remove_connection(user_id: i64, listener: watch::Receiver<()>) -> bool {
    let mut bells = BELLS.lock().unwrap();
    // dropped while we hold the lock: nobody can connect between the two lines
    drop(listener);
    let last = bells.get(&user_id).is_some_and(|bell| bell.receiver_count() == 0);
    if last {
        bells.remove(&user_id);
    }
    last
}

/// this user is now online, or offline: their friends must see it
async fn ring_friends(pool: &PgPool, user_id: i64) {
    match friends::friend_ids(pool, user_id).await {
        Ok(ids) => ids.into_iter().for_each(ring),
        Err(e) => tracing::error!(error = %e, "cannot tell the friends"),
    }
}

/// GET /ws/friends: opens the connection, for logged-in users only
pub async fn connect(
    State(pool): State<PgPool>,
    jar: CookieJar,
    ws: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    let me = friends::require_user(&pool, &jar).await?;

    // the page never sends us anything: refuse big messages
    Ok(ws.max_message_size(1024).on_upgrade(move |socket| serve(socket, pool, jar, me)))
}

/// the life of one connection, from its opening to its end
async fn serve(socket: WebSocket, pool: PgPool, jar: CookieJar, me: i64) {
    let (mut listener, first) = add_connection(me);
    if first {
        ring_friends(&pool, me).await;
    }

    talk(socket, &mut listener, &pool, &jar).await;

    tokio::time::sleep(GRACE).await;
    if remove_connection(me, listener) {
        ring_friends(&pool, me).await;
    }
}

/// sends "changed" each time the bell rings; returns when the connection is over
async fn talk(mut socket: WebSocket, listener: &mut watch::Receiver<()>, pool: &PgPool, jar: &CookieJar) {
    let mut timer = tokio::time::interval(PING_EVERY);
    // the browser answers each ping by itself, the page has nothing to do
    let mut answered = true;

    loop {
        // waits for the first of these three events
        let message = tokio::select! {
            Ok(()) = listener.changed() => Message::text("changed"),
            _ = timer.tick() => {
                // no answer since the last ping: the network was cut without a goodbye
                if !answered {
                    return;
                }
                // logged out (maybe in another tab), or the session has expired
                if matches!(session::current_user(pool, jar).await, Ok(None)) {
                    return;
                }
                answered = false;
                Message::Ping(Bytes::new())
            }
            received = socket.recv() => match received {
                Some(Ok(_)) => {
                    answered = true;
                    continue;
                }
                // closed by the browser, or broken
                _ => return,
            },
        };
        if socket.send(message).await.is_err() {
            return;
        }
    }
}
