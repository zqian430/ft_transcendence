use crate::events::EntityId;
use crate::utils::Element;
use serde::{Deserialize, Serialize};

// Deck
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum DeckMsg {
    AddCard { name: String },
    RemoveCard { name: String },
    ReplaceCard { prev: String, new: String },
    ResetDeck,
}

// Chat
#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum ChatMsg {
    Global { text: String },
    Private { to: String, text: String },
}

// Matchmaking
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TeamMode {
    Solo,
    Duo,
}

#[derive(Serialize, Deserialize, Debug)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum MatchmakingMsg {
    JoinQueue { team_mode: TeamMode, nb_teams: u8 },
    LeaveQueue {},
}

// Game
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum GameMsg {
    // Basic commands
    Surrender {},
    ChoseElement {
        element: Element,
    },
    PlayCard {
        card: String,
        x: f32,
        y: f32,
        target_x: f32,
        target_y: f32,
    },
    /// sends one of the player's units (`id` from EntitiesAppeared) to a new world position
    UpdateCardTarget {
        id: EntityId,
        new_target_x: f32,
        new_target_y: f32,
    },

    UnlockCardUpgrade {},
    UpgradeCard {
        card: String,
    },

    UnlockPassiveTree {},
    UpgradePassive {
        node: String,
    },

    // Alliance commands
    RequestAlliance {
        to_player: String,
    },
    AcceptAlliance {
        from_player: String,
    },
    RejectAlliance {
        from_player: String,
    },
    BreakAlliance {
        with_player: String,
    },
}
