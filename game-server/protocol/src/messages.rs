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

/// what a player sends a unit to do: walk to a world position, or hunt an enemy unit or building
#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum Target {
    Cell { x: f32, y: f32 },
    Entity { id: EntityId },
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
pub struct UpdateCardTarget {
    pub id: EntityId,
    pub target: Target,
}

// Game
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum GameMsg {
    // Basic commands
    Surrender {},
    /// an eliminated player stops watching the game and goes back to the lobby
    LeaveGame {},
    ChoseElement {
        element: Element,
    },
    PlayCard {
        card: String,
        x: f32,
        y: f32,
        target: Target,
    },
    /// gives a new target to one of the player's units (`id` from EntitiesAppeared)
    UpdateCardsTargets {
        updates: Vec<UpdateCardTarget>,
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
