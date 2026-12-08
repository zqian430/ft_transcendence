use std::sync::{Arc, LazyLock};

use axum::{
    Router,
    extract::{Query, State, ws::WebSocketUpgrade},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use game_engine::CardDatabase;
use game_server::{
    auth, client,
    constants::{
        CARDS_PATH_ENV, CLIENT_MAX_MSG_SIZE, DEFAULT_CARDS_PATH, LOBBY_CHANNEL_SIZE,
        SERVER_LISTEN_HOST, SERVER_PORT_ENV,
    },
    lobby::{InnerCommand, Lobby},
};
use serde::Deserialize;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let port: u16 = std::env::var(SERVER_PORT_ENV)
        .unwrap_or_else(|_| panic!("environment variable {SERVER_PORT_ENV} is not set"))
        .parse()
        .unwrap_or_else(|_| panic!("{SERVER_PORT_ENV} must be a valid port number (0-65535)"));
    let address = format!("{SERVER_LISTEN_HOST}:{port}");

    // loaded once, shared by every game
    let cards_path =
        std::env::var(CARDS_PATH_ENV).unwrap_or_else(|_| DEFAULT_CARDS_PATH.to_string());
    let cards_json = std::fs::read_to_string(&cards_path)
        .unwrap_or_else(|err| panic!("failed to read cards from {cards_path}: {err}"));
    let cards = CardDatabase::from_json(&cards_json)
        .unwrap_or_else(|err| panic!("invalid cards in {cards_path}: {err}"));
    tracing::info!(
        "{} cards loaded from {cards_path}",
        cards.get_all_cards().len()
    );
    let cards = Arc::new(cards);

    // load the public key from env
    LazyLock::force(&auth::PUBLIC_KEY);
    tracing::info!("JWT public key loaded");

    let (lobby_msg_sender, lobby_msg_receiver) = mpsc::channel(LOBBY_CHANNEL_SIZE);
    // start the lobby
    tokio::spawn(Lobby::new(lobby_msg_receiver, cards).run());

    let app = Router::new()
        .route("/health", get(|| async { "ok\n" }))
        .route("/ws/game", get(websocket_upgrade))
        .with_state(lobby_msg_sender);

    let listener = tokio::net::TcpListener::bind(&address)
        .await
        .unwrap_or_else(|_| panic!("failed to bind server to {address}"));
    tracing::info!(
        "game-server listens on {}",
        listener.local_addr().expect("failed to get local address")
    );

    axum::serve(listener, app).await.expect("server closed");
}

// ?token=
#[derive(Deserialize)]
struct ConnectParams {
    token: String,
}

/// received an http upgrade to websocket
async fn websocket_upgrade(
    ws: WebSocketUpgrade,
    Query(params): Query<ConnectParams>, // ?token=
    State(lobby): State<mpsc::Sender<InnerCommand>>, // given by the server
) -> Response {
    let Some(user) = auth::verify(&params.token) else {
        return StatusCode::UNAUTHORIZED.into_response(); // bad signature or expired
    };
    ws.max_message_size(CLIENT_MAX_MSG_SIZE)
        .on_upgrade(move |socket| client::handle_client(socket, user, lobby))
}
