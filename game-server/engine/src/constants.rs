use std::time::Duration;

pub const RATIO_TERRAIN: [f32; 5] = [0.3, 0.2, 1.0, 0.3, 0.2];
pub const MIN_BASE_DISTANCE: u8 = 25;
/// number of playable cards: the first ones of the deck
pub const HAND_SIZE: usize = 5;
pub const CARDS_JSON: &str = "../cards.json";

// Elixir
pub const STARTING_ELIXIR: u32 = 10;
pub const MAX_ELIXIR: u32 = 10;
pub const ELIXIR_REGEN_AMOUNT: u32 = 1;
pub const ELIXIR_REGEN_INTERVAL: Duration = Duration::from_secs(1);

// Deck
pub const HAND_REGEN_INTERVAL: Duration = Duration::from_secs(45);

// Rarities
pub const RARITY_COMMON: f64 = 0.78;
pub const RARITY_RARE: f64 = 0.17;
pub const RARITY_EPIC: f64 = 0.04;
pub const RARITY_LEGENDARY: f64 = 0.01;
