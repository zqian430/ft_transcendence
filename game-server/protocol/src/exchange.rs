use crate::events::{ChatEvent, GameEvent, MatchmakingEvent};
use crate::messages::{ChatMsg, GameMsg, MatchmakingMsg};
use serde::{Deserialize, Serialize};

/// msg sent by clients
#[derive(Deserialize, Debug)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum ClientMsg {
    Chat(ChatMsg),
    Matchmaking(MatchmakingMsg),
    Game(GameMsg),
}

/// msg sent to clients
#[derive(Serialize, Debug)]
#[serde(tag = "type", content = "payload")]
pub enum ServerMsg {
    Chat(ChatEvent),
    Matchmaking(MatchmakingEvent),
    Game(GameEvent),
    Error { message: String },
}
