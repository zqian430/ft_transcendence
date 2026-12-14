use crate::events::{ChatEvent, GameEvent, MatchmakingEvent};
use crate::messages::{DeckMsg, ChatMsg, GameMsg, MatchmakingMsg};
use serde::{Deserialize, Serialize};

/// msg sent by clients
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum ClientMsg {
    Deck(DeckMsg),
    Chat(ChatMsg),
    Matchmaking(MatchmakingMsg),
    Game(GameMsg),
}

/// msg sent to clients
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", content = "payload")]
pub enum ServerMsg {
    Chat(ChatEvent),
    Matchmaking(MatchmakingEvent),
    Game(GameEvent),
    Error { message: String },
}
