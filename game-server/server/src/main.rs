use std::sync::{Arc, LazyLock};

use axum::{
    Router,
    extract::{Query, State, ws::WebSocketUpgrade},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
};
use game_engine::{CardDatabase, parse_passive_tree};
use game_server::{
    admin_api, auth, client,
    constants::{
        CARDS_PATH_ENV, CLIENT_MAX_MSG_SIZE, DEFAULT_CARDS_PATH, DEFAULT_PASSIVE_TREE_PATH,
        DEFAULT_PRIVATE_CARDS_PATH, LOBBY_CHANNEL_SIZE, PASSIVE_TREE_PATH_ENV,
        PRIVATE_CARDS_PATH_ENV, SERVER_LISTEN_HOST, SERVER_PORT_ENV,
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

    // loaded once, shared by every game: public cards (decks) then private cards (events...)
    let read = |env: &str, default: &str| {
        let path = std::env::var(env).unwrap_or_else(|_| default.to_string());
        let json = std::fs::read_to_string(&path)
            .unwrap_or_else(|err| panic!("failed to read cards from {path}: {err}"));
        (path, json)
    };
    let (cards_path, cards_json) = read(CARDS_PATH_ENV, DEFAULT_CARDS_PATH);
    let (private_path, private_json) = read(PRIVATE_CARDS_PATH_ENV, DEFAULT_PRIVATE_CARDS_PATH);
    let cards = CardDatabase::from_json(&cards_json, &private_json)
        .unwrap_or_else(|err| panic!("invalid cards in {cards_path} or {private_path}: {err}"));
    tracing::info!(
        "{} public cards loaded from {cards_path}, {} private cards from {private_path}",
        cards.get_public_cards().len(),
        cards.get_private_cards().len()
    );
    let cards = Arc::new(cards);

    // passive tree, same for every player of every game
    let (passive_tree_path, passive_tree_json) =
        read(PASSIVE_TREE_PATH_ENV, DEFAULT_PASSIVE_TREE_PATH);
    let passive_tree = parse_passive_tree(&passive_tree_json)
        .unwrap_or_else(|err| panic!("invalid passive tree in {passive_tree_path}: {err}"));
    tracing::info!("passive tree loaded from {passive_tree_path}");
    let passive_tree = Arc::new(passive_tree);

    // load the public key from env
    LazyLock::force(&auth::PUBLIC_KEY);
    tracing::info!("JWT public key loaded");
    admin_api::check().await;

    let (lobby_msg_sender, lobby_msg_receiver) = mpsc::channel(LOBBY_CHANNEL_SIZE);
    // start the lobby
    tokio::spawn(Lobby::new(lobby_msg_receiver, cards, passive_tree).run());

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
    Query(params): Query<ConnectParams>,             // ?token=
    State(lobby): State<mpsc::Sender<InnerCommand>>, // given by the server
) -> Response {
    let Some((user, account_id)) = auth::verify(&params.token) else {
        return StatusCode::UNAUTHORIZED.into_response(); // bad signature or expired
    };
    ws.max_message_size(CLIENT_MAX_MSG_SIZE)
        .on_upgrade(move |socket| client::handle_client(socket, user, account_id, lobby))
}
