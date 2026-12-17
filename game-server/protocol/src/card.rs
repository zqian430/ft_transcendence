use serde::{Deserialize, Serialize};

/// default of the multipliers (`speed`, `attack_speed`) missing in the card data
fn one() -> f32 {
    1.0
}

/// stats of a card, depending on what it deploys (its damage is in the effects of the card, engine side).
/// optional fields of a spell:
/// - `reveal`: its caster (and his friends) sees its zone from the cast until the end of its effect (default false)
/// - `delay`: seconds between the cast and the effect, every player is warned at the cast (default 0)
#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(tag = "type", content = "specs", deny_unknown_fields)]
pub enum CardType {
    Spell {
        radius: u8,
        duration: u8,
        #[serde(default)]
        reveal: bool,
        #[serde(default)]
        delay: u8,
    },
    Unit {
        health: u32,
        #[serde(alias = "range")]
        attack_range: u8,
        /// cells at which it notices an enemy (default: attack_range + 2)
        #[serde(default)]
        vision_range: Option<u8>,
        radius: u8,
        #[serde(default = "one")]
        speed: f32,
        #[serde(default = "one")]
        attack_speed: f32,
        #[serde(default)]
        protection: i32,
    },
    Building {
        health: u32,
        range: u8,
        radius: u8,
        #[serde(default = "one")]
        attack_speed: f32,
        #[serde(default)]
        protection: i32,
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
