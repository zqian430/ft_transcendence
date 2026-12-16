use serde::{Deserialize, Serialize};

/// stats of a card, depending on what it deploys (its damage is in the effects of the card, engine side)
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "specs", deny_unknown_fields)]
pub enum CardType {
    Spell {
        radius: u8,
        range: u8,
        duration: u8,
    },
    Unit {
        health: u32,
        range: u8,
        radius: u8,
    },
    Building {
        health: u32,
        range: u8,
        radius: u8,
    },
}

/// card being upgraded
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CardUpgradeState {
    pub card: String,
    /// level reached at the end of the upgrade
    pub level: u8,
    pub remaining_secs: u16,
}

/// what a player knows about his card upgrades
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CardUpgradesState {
    pub unlocked: bool,
    /// level of every card of the deck
    pub levels: Vec<(String, u8)>,
    pub in_progress: Option<CardUpgradeState>,
}
