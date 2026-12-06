
use serde::{Serialize};
use crate::utils::Element;
use crate::map::Map;

// Chat
#[derive(Serialize, Debug)]
#[serde(tag = "type", content = "payload")]
pub enum ChatEvent {
    Global { from: String, text: String },
    Private { from: String, text: String },
}

// Matchmaking
#[derive(Serialize, Debug)]
#[serde(tag = "type", content = "payload")]
pub enum MatchmakingEvent {
    Joined {},
    Left {},
    MatchFound {
        teammates: Vec<String>,
        opponents: Vec<String>,
    },
}

// Game
#[derive(Serialize, Debug, Clone)]
#[serde(tag = "type", content = "payload")]
pub enum GameEvent {
    // Basic events
    ElementChosen { player: u8, element: Element},
    MapData { map: Map },
    Error { message: String },

    // Alliance events
    AllianceRequest { from: String },
    AllianceAccepted { with: String },
    AllianceRejected { with: String },
    AllianceBroke { from: String },
}
