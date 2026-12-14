use std::time::Duration;

// Map creation
pub const EASY_MODE: bool = false;
pub const RATIO_TERRAIN: [f32; 5] = [0.3, 0.2, 1.0, 0.3, 0.2];
pub const MIN_BASE_DISTANCE: u8 = 25;
pub const MAX_MAP_GENERATIONS: usize = 20;
pub const MANDATORY_AIR_PER_PLAYER: u16 = 500;

// Map usage
/// number of cells seen around a base at the start of the game
pub const BASE_VISION_RADIUS: u32 = 2;
/// number of cells seen around a deployed unit or building
pub const UNIT_VISION_RADIUS: u32 = 1;

// Cards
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

// Events
const GAME_DURATION_TIME: u64 = 20 * 60; // 20 min
const START_EVENT_RATIO: f64 = 0.25;

pub const GAME_DURATION: Duration = Duration::from_secs(GAME_DURATION_TIME);
pub const START_GAME_EVENTS_AT: Duration = Duration::from_secs((START_EVENT_RATIO * GAME_DURATION_TIME as f64) as u64);
pub const CHECK_EVENT_INTERVAL: Duration = Duration::from_mins(4);
pub const EVENT_PROBA: f64 = 0.15; // percent of chance to have an event at each event interval
pub const EVENT_PREVENT_NOISE_SECS: u8 = 120;
pub const EVENT_WARNING_DELAY: Duration = Duration::from_secs(30);

// Elixir boost event
pub const ELIXIR_BOOST_COEFF: f64 = 2.0;
pub const ELIXIR_BOOST_DURATION: Duration = Duration::from_secs(2 * 60); // 2 min
