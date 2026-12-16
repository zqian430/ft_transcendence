use serde::{Deserialize, Serialize};

/// default of the multipliers (`speed`, `attack_speed`) missing in the card data
fn one() -> f32 {
    1.0
}

/// stats of a card, depending on what it deploys (its damage is in the effects of the card, engine side).
/// own stats of a unit or building, optional in the card data:
/// - `speed`: base movement speed of a unit (default 1.0)
/// - `attack_speed`: base attacks per BASE_ATTACK_PERIOD (default 1.0)
/// - `protection`: percent of the damage taken that is ignored, can be negative (default 0)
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
