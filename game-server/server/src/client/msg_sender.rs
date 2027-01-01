use std::sync::Arc;

use game_protocol::ServerMsg;
use tokio::sync::{Notify, mpsc, mpsc::error::TrySendError};

use super::ToClient;
use crate::{constants::CLIENT_RESERVED_SLOTS, game::GameSender};

#[derive(Clone)]
pub struct ClientMsgSender {
    sender: mpsc::Sender<ToClient>,
    overflow: Arc<Notify>,
}

impl ClientMsgSender {
    pub(super) fn new(sender: mpsc::Sender<ToClient>) -> Self {
        Self {
            sender,
            overflow: Arc::new(Notify::new()),
        }
    }

    /// does not wait to not penalize everyone.
    /// if the client's queue is full it is too slow and gets disconnected
    pub fn send(&self, msg: ServerMsg) {
        self.send_inner(ToClient::Msg(msg));
    }

    /// sends a message. to use with messages that can be lost (ex chat)
    pub fn send_lossy(&self, msg: ServerMsg) {
        if self.sender.capacity() > CLIENT_RESERVED_SLOTS {
            let _ = self.sender.try_send(ToClient::Msg(msg));
        }
    }

    /// gives the game sender to the client, then MatchFound is forwarded to the browser
    pub fn send_game_started(&self, game: GameSender, match_found: ServerMsg) {
        self.send_inner(ToClient::GameStarted { game, match_found });
    }

    /// tells the client task its player is eliminated (blocks the chat, allows leaving the game)
    pub fn send_eliminated(&self) {
        self.send_inner(ToClient::Eliminated);
    }

    /// same as send, notifies an overflow if the queue is full
    fn send_inner(&self, msg: ToClient) {
        if let Err(TrySendError::Full(_)) = self.sender.try_send(msg) {
            //notify that the client is too slow
            self.overflow.notify_one();
        }
    }

    ///finishes if the try_send failed (because the client is too slow to read)
    pub async fn overflowed(&self) {
        self.overflow.notified().await;
    }

    pub fn send_error(&self, message: impl Into<String>) {
        self.send(ServerMsg::Error {
            message: message.into(),
        });
    }
}
