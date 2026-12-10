use crate::utils::Element;
use serde::Deserialize;

// Deck
#[derive(Deserialize, Debug)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum DeckMsg {
    AddCard { name: String },
    RemoveCard { name: String },
    ReplaceCard { prev: String, new: String },
    ResetDeck,
}

// Chat
#[derive(Deserialize, Debug)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum ChatMsg {
    Global { text: String },
    Private { to: String, text: String },
}

// Matchmaking
#[derive(Deserialize, Debug, Clone, Copy)]
pub enum TeamMode {
    Solo,
    Duo,
}

impl TeamMode {
    /// number of players in each team
    pub fn team_size(self) -> usize {
        match self {
            TeamMode::Solo => 1,
            TeamMode::Duo => 2,
        }
    }
}

#[derive(Deserialize, Debug)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum MatchmakingMsg {
    JoinQueue { team_mode: TeamMode },
    LeaveQueue {},
}

// Game
#[derive(Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "payload", deny_unknown_fields)]
pub enum GameMsg {
    // Basic commands
    Surrender {},
    ChoseElement {
        element: Element,
    },
    /// `card` = card name, (`x`, `y`) = world position (unit = hex radius, origin = center of hex (0, 0))
    PlayCard {
        card: String,
        x: f32,
        y: f32,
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
