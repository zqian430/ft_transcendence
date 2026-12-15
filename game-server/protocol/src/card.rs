use serde::{Deserialize, Serialize};

/// stats of a card, depending on what it deploys
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "specs", deny_unknown_fields)]
pub enum CardType {
    Spell {
        damage: u32,
        radius: u8,
        range: u8,
    },
    Unit {
        health: u32,
        damage: u32,
        range: u8,
        speed: u8,
    },
    Building {
        health: u32,
        damage: u32,
        range: u8,
    },
}
