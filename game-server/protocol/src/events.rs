use crate::card::CardType;
use crate::map::{Cell, Map};
use crate::utils::Element;
use hexx::Hex;
use serde::{Deserialize, Serialize};

// Chat
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", content = "payload")]
pub enum ChatEvent {
    Global { from: String, text: String },
    Private { from: String, text: String },
}

// Matchmaking
#[derive(Serialize, Deserialize, Debug)]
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
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "payload")]
pub enum SpecialGameEvent {
    RobberGoblin,
    PicoloDeleteCard(u8),
    ElixirBoost(u8),
}

/// which special event is coming, without its datas (computed when it happens)
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
#[serde(tag = "type", content = "payload")]
pub enum SpecialGameEventKind {
    RobberGoblin,
    PicoloDeleteCard,
    ElixirBoost,
}

/// what a player knows about another player
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PlayerState {
    pub name: String,
    pub element: Option<Element>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "payload")]
pub enum GameEvent {
    // Basic events
    ElementChosen {
        player: String,
        element: Element,
    },
    CellsRevealed {
        cells: Vec<(Hex, Cell)>,
        bases: Vec<Hex>,
    },
    Error {
        message: String,
    },

    Snapshot {
        element: Option<Element>,
        elixir: u32,
        /// names of the playable cards
        hand: Vec<String>,
        teammates: Vec<PlayerState>,
        opponents: Vec<PlayerState>,
        invitations: Vec<String>,
        alliances: Vec<String>,
        map: Option<Map>,
    },

    // Alliance events
    AllianceRequest {
        from: String,
    },
    AllianceAccepted {
        with: String,
    },
    AllianceRejected {
        with: String,
    },
    AllianceBroke {
        from: String,
    },

    // Deck
    CardPlayed {
        player: String,
        card: String,
        x: f32,
        y: f32,
    },
    NewHand {
        player: String,
        cards: Vec<String>,
    },


    CardUpgradeUnlocked {},
    CardUpgradeStarted {
        card: String,
        level: u8,
        duration: u16,
    },
    CardUpgraded {
        card: String,
        level: u8,
        card_info: CardType,
    },

    // Special events
    SpecialGameEvent(SpecialGameEvent),
    /// a special event will happen in `in_secs` seconds
    SpecialGameEventIncoming {
        event: SpecialGameEventKind,
        in_secs: u8,
    },
}
