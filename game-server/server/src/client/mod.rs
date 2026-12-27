mod heartbeat;
mod msg_sender;
mod tokens;

pub use msg_sender::ClientMsgSender;

use std::ops::ControlFlow;

use axum::{
    body::Bytes,
    extract::ws::{CloseFrame, Message, WebSocket},
};
use game_protocol::{ClientMsg, GameEvent, GameMsg, ServerMsg};
use tokio::{
    sync::{mpsc, oneshot},
    time::timeout,
};
use tracing::warn;

use crate::{
    client::{heartbeat::Heartbeat, tokens::Tokens},
    constants::{CLIENT_CHANNEL_SIZE, CLIENT_SEND_TIMEOUT, ERR_ALREADY_CONNECTED},
    game::{GameInput, GameSender},
    lobby::{InnerCommand, JoinResult, UserId},
};

enum ToClient {
    Msg(ServerMsg),
    GameStarted {
        game: GameSender,
        match_found: ServerMsg,
    },
    Eliminated,
}

/// all client logic
pub async fn handle_client(
    socket: WebSocket,
    user: UserId,
    account_id: i64,
    lobby: mpsc::Sender<InnerCommand>,
) {
    Client::new(socket, user, account_id, lobby).run().await;
}

/// a connected client, owned by its task
struct Client {
    socket: WebSocket,
    user: UserId,
    account_id: i64,
    lobby: mpsc::Sender<InnerCommand>,
    msg_sender: ClientMsgSender,
    msg_receiver: mpsc::Receiver<ToClient>,
    heartbeat: Heartbeat,
    tokens: Tokens,
    game: Option<GameSender>,
    /// true if his player is eliminated in his game
    eliminated: bool,
}

impl Client {
    fn new(
        socket: WebSocket,
        user: UserId,
        account_id: i64,
        lobby: mpsc::Sender<InnerCommand>,
    ) -> Self {
        let (sender, msg_receiver) = mpsc::channel(CLIENT_CHANNEL_SIZE); // all messages sent to clients
        Self {
            socket,
            user,
            account_id,
            lobby,
            msg_sender: ClientMsgSender::new(sender), // to send messages to clients directly from the client task
            msg_receiver,
            heartbeat: Heartbeat::new(),
            tokens: Tokens::new(),
            game: None,
            eliminated: false,
        }
    }

    /// joins the lobby, handles the client until it leaves, then notifies the lobby
    async fn run(mut self) {
        if !self.join_lobby().await {
            return;
        }
        self.rejoin_game().await;

        self.event_loop().await;

        self.leave_game().await;
        self.leave_lobby().await;
    }

    /// returns whether the lobby accepted the client,
    async fn join_lobby(&mut self) -> bool {
        let (join_result_sender, join_result_receiver) = oneshot::channel();
        let connect = InnerCommand::Connect {
            user: self.user.clone(),
            account_id: self.account_id,
            msg_sender: self.msg_sender.clone(),
            join_result_sender,
        };
        if self.lobby.send(connect).await.is_err() {
            return false; // lobby is dead
        }

        match join_result_receiver.await {
            Ok(JoinResult::Accepted { game }) => {
                self.game = game;
                true
            }
            Ok(JoinResult::Refused) => {
                let close = Message::Close(Some(CloseFrame {
                    code: ERR_ALREADY_CONNECTED,
                    reason: "user already connected".into(),
                }));
                send_websocket_msg(&mut self.socket, close).await;
                false
            }
            Err(_) => false, // lobby is dead
        }
    }

    async fn rejoin_game(&mut self) {
        let Some(game) = &self.game else {
            return;
        };
        let reconnected = GameInput::Reconnected {
            user: self.user.clone(),
            msg_sender: self.msg_sender.clone(),
        };

        //if the game ended
        if game.send(reconnected).await.is_err() {
            self.game = None;
        }
    }

    async fn leave_game(&mut self) {
        let Some(game) = self.game.take() else {
            return;
        };
        let disconnected = GameInput::Disconnected {
            user: self.user.clone(),
        };
        let _ = game.send(disconnected).await;
    }

    async fn leave_lobby(self) {
        let _ = self
            .lobby
            .send(InnerCommand::Disconnect { user: self.user })
            .await;
    }

    /// the client loop, returns when the client must stop
    async fn event_loop(&mut self) {
        loop {
            let flow = tokio::select! {
                // the client sent us a message
                incoming = self.socket.recv() => self.on_incoming(incoming).await,

                // check that the client is still alive and ping it
                _ = self.heartbeat.wait_tick() => self.on_heartbeat_tick().await,

                // checks if the client is not slow to read messages
                _ = self.msg_sender.overflowed() => self.on_overflow(),

                // a part of the server wants to send a message to a client
                outgoing = self.msg_receiver.recv() => self.on_outgoing(outgoing).await,
            };
            if flow.is_break() {
                break;
            }
        }
    }

    async fn on_incoming(
        &mut self,
        incoming: Option<Result<Message, axum::Error>>,
    ) -> ControlFlow<()> {
        let Some(Ok(client_msg)) = incoming else {
            return ControlFlow::Break(());
        };
        self.heartbeat.seen();
        match client_msg {
            Message::Text(text) => self.on_text(text.as_str()).await,
            Message::Close(_) => ControlFlow::Break(()),
            _ => ControlFlow::Continue(()),
        }
    }

    async fn on_text(&mut self, text: &str) -> ControlFlow<()> {
        let msg = match serde_json::from_str::<ClientMsg>(text) {
            Ok(msg) => msg,
            Err(e) => {
                warn!(user = %self.user, %e, "invalid command");
                self.msg_sender
                    .send_error(format!("invalid command: {text}"));
                return ControlFlow::Continue(());
            }
        };
        if !self.tokens.try_consume_token(&msg) {
            self.msg_sender.send_error("too many messages, slow down");
            return ControlFlow::Continue(());
        }
        if matches!(msg, ClientMsg::Chat(_)) && self.eliminated {
            self.msg_sender
                .send_error("you are eliminated, you can't chat");
            return ControlFlow::Continue(());
        }
        if let ClientMsg::Game(msg) = msg {
            if matches!(msg, GameMsg::LeaveGame {}) {
                return self.leave_eliminated_game().await;
            }
            self.send_to_game(msg).await;
            return ControlFlow::Continue(());
        }
        let cmd = InnerCommand::FromClient {
            from: self.user.clone(),
            msg,
        };
        if self.lobby.send(cmd).await.is_err() {
            return ControlFlow::Break(()); // lobby is dead
        }
        ControlFlow::Continue(())
    }

    /// an eliminated player leaves his game: the lobby frees him, the game forgets his connection
    async fn leave_eliminated_game(&mut self) -> ControlFlow<()> {
        if !self.eliminated || self.game.is_none() {
            self.msg_sender
                .send_error("you can only leave a game once eliminated");
            return ControlFlow::Continue(());
        }
        self.leave_game().await;
        self.eliminated = false;
        let left = InnerCommand::LeftGame {
            user: self.user.clone(),
        };
        if self.lobby.send(left).await.is_err() {
            return ControlFlow::Break(()); // lobby is dead
        }
        ControlFlow::Continue(())
    }

    /// sends a command to the game
    async fn send_to_game(&mut self, msg: GameMsg) {
        let Some(game) = &self.game else {
            self.msg_sender.send_error("not in game");
            return;
        };
        let input = GameInput::FromClient {
            from: self.user.clone(),
            msg,
        };
        if game.send(input).await.is_err() {
            // the game is over
            self.game = None;
            self.msg_sender.send_error("not in game");
        }
    }

    async fn on_heartbeat_tick(&mut self) -> ControlFlow<()> {
        if !self.heartbeat.is_alive() {
            warn!(user = %self.user, "heartbeat timeout");
            return ControlFlow::Break(());
        }
        self.send_to_socket(Message::Ping(Bytes::new())).await
    }

    fn on_overflow(&self) -> ControlFlow<()> {
        warn!(user = %self.user, "exiting because client is too slow");
        ControlFlow::Break(())
    }

    async fn on_outgoing(&mut self, outgoing: Option<ToClient>) -> ControlFlow<()> {
        let Some(outgoing) = outgoing else {
            return ControlFlow::Break(());
        };
        let msg = match outgoing {
            ToClient::Msg(msg) => {
                match &msg {
                    ServerMsg::Game(GameEvent::PlayerEliminated { player })
                        if *player == self.user =>
                    {
                        self.eliminated = true;
                    }
                    // the client can still chat
                    ServerMsg::Game(GameEvent::GameOver { .. }) => self.eliminated = false,
                    _ => {}
                }
                msg
            }
            ToClient::GameStarted { game, match_found } => {
                self.game = Some(game);
                self.eliminated = false;
                match_found
            }
            ToClient::Eliminated => {
                self.eliminated = true;
                return ControlFlow::Continue(());
            }
        };
        let json = serde_json::to_string(&msg).expect("ServerMsg is always serializable");
        self.send_to_socket(Message::Text(json.into())).await
    }

    /// stops the client if the socket is closed or blocked for too long
    async fn send_to_socket(&mut self, msg: Message) -> ControlFlow<()> {
        if send_websocket_msg(&mut self.socket, msg).await {
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(())
        }
    }
}

/// sends a websocket message, returns false if the socket is closed or blocked for too long
async fn send_websocket_msg(socket: &mut WebSocket, msg: Message) -> bool {
    let result = timeout(CLIENT_SEND_TIMEOUT, socket.send(msg)).await;
    matches!(result, Ok(Ok(())))
}
