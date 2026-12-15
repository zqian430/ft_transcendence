use serde::{Deserialize, Serialize};

/// stats of a card, depending on what it deploys (its damage is in the effects of the card, engine side)
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "specs", deny_unknown_fields)]
pub enum CardType {
    Spell {
        radius: u8,
        range: u8,
    },
    Unit {
        health: u32,
        range: u8,
        radius: u8,
        speed: u8,
    },
    Building {
        health: u32,
        range: u8,
        radius: u8,
        speed: u8,
    },
}
