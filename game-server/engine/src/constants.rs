use std::time::Duration;

// Map creation
pub const EASY_MODE: bool = false;
pub const RATIO_TERRAIN: [f32; 5] = [0.3, 0.2, 1.0, 0.3, 0.2];
pub const MIN_BASE_DISTANCE: u8 = 25;
pub const MAX_MAP_GENERATIONS: usize = 20;
/// shuffles tried on one generated map to place the bases
pub const BASE_PLACEMENT_ATTEMPTS: usize = 50;
pub const MANDATORY_AIR_PER_PLAYER: u16 = 500;

// Map usage
/// cells around a base explored by its team at the start
pub const BASE_VISION_RADIUS: u32 = 2;
/// cells fully seen around each unit and building (+ the vision passives)
pub const UNIT_VISION_RADIUS: u32 = 2;
/// interval between two computations of what each player sees
pub const VISION_REFRESH_INTERVAL: Duration = Duration::from_millis(100);
pub const BASE_TERRITORY_RADIUS: u32 = 2;

// Movement
pub const UNIT_SPEED_SCALE: f32 = 1.0;

// Combat
pub const BASE_ATTACK_PERIOD: Duration = Duration::from_secs(1);
pub const UNIT_DETECTION_EXTRA_RANGE: u32 = 2;
pub const HIT_EFFECT_DURATION: Duration = Duration::from_secs(3);
/// how long the owner of an attacker sees the zone it hits (then its terrain stays explored)
pub const ATTACK_REVEAL_DURATION: Duration = Duration::from_secs(3);
pub const MIN_ATTACK_SPEED: f32 = 0.1;
pub const MAX_PROTECTION: i32 = 80;
pub const MIN_PROTECTION: i32 = -100;

// Elements: bonus and malus of the cards of a player, depending on his element
/// Fire: more damage, but more cost
pub const FIRE_DAMAGE_MULTIPLIER: f32 = 1.25;
pub const FIRE_COST_MULTIPLIER: f32 = 1.25;
/// Air: faster movement, but less damage
pub const AIR_SPEED_MULTIPLIER: f32 = 1.25;
pub const AIR_DAMAGE_MULTIPLIER: f32 = 0.8;
/// Earth: more protection, but slower movement
pub const EARTH_PROTECTION_BONUS: i32 = 20;
pub const EARTH_SPEED_MULTIPLIER: f32 = 0.8;
/// Water: less cost, but less protection
pub const WATER_COST_MULTIPLIER: f32 = 0.8;
pub const WATER_PROTECTION_BONUS: i32 = -20;

// Cards
/// number of playable cards: the first ones of the deck
pub const HAND_SIZE: usize = 4;
pub const CARDS_JSON: &str = "../cards.json";
pub const PRIVATE_CARDS_JSON: &str = "../private_cards.json";
/// private card deployed on the base of every player at the start of the game
pub const BASE_CARD: &str = "Base";

// Carbs
pub const STARTING_CARBS: f32 = 10.0;
pub const MAX_CARBS: u32 = 100000;
pub const CARBS_REGEN_AMOUNT: f32 = 1.0;
pub const CARBS_REGEN_INTERVAL: Duration = Duration::from_secs(1);
/// tolerance for the float errors on the carbs (ex: 0.1 added 3 times gives 0.29999998)
pub const CARBS_EPSILON: f32 = 0.001;
/// carbs multiplier = RESOURCE_POINT_COEFF ^ number of resource points held (x2 per point)
pub const RESOURCE_POINT_COEFF: f32 = 2.0;
/// carbs multiplier of the player who destroys an opponent base, for BASE_DESTROYED_BOOST_DURATION
pub const BASE_DESTROYED_BOOST_COEFF: f32 = 3.0;
pub const BASE_DESTROYED_BOOST_DURATION: Duration = Duration::from_secs(30);

// Deck
pub const HAND_REGEN_INTERVAL: Duration = Duration::from_secs(45);

// Card upgrade
pub const CARD_UPGRADE_UNLOCK_COST: u32 = 8;
pub const CARD_UPGRADE_BASE_COST: u32 = 3;
/// cost of an upgrade = CARD_UPGRADE_BASE_COST * CARD_UPGRADE_COST_MULTIPLIER ^ level - 1
pub const CARD_UPGRADE_COST_MULTIPLIER: u32 = 2;
/// duration = level * CARD_UPGRADE_DURATION_PER_LEVEL
pub const CARD_UPGRADE_DURATION_PER_LEVEL: Duration = Duration::from_secs(10);
pub const MAX_CARD_LEVEL: u8 = 5;
/// a spell gets 1 more radius every SPELL_LEVELS_PER_RADIUS levels (a percentage barely changes a small radius)
pub const SPELL_LEVELS_PER_RADIUS: u8 = 2;
/// stat bonus per level per stat (it is a multiplier)
pub const HEALTH_BONUS_PER_LEVEL: f64 = 0.20;
pub const DAMAGE_BONUS_PER_LEVEL: f64 = 0.20;
pub const RANGE_BONUS_PER_LEVEL: f64 = 0.10;
pub const SPEED_BONUS_PER_LEVEL: f64 = 0.05;
/// spell effects: bonus per level of the protection, and of the gap to 1.0 of speed and attack_speed
pub const PROTECTION_BONUS_PER_LEVEL: f64 = 0.20;
pub const EFFECT_BONUS_PER_LEVEL: f64 = 0.20;

// Rarities
pub const RARITY_COMMON: f64 = 0.78;
pub const RARITY_RARE: f64 = 0.17;
pub const RARITY_EPIC: f64 = 0.04;
pub const RARITY_LEGENDARY: f64 = 0.01;

// Events
const GAME_DURATION_TIME: u64 = 20 * 60; // 20 min
const START_EVENT_RATIO: f64 = 0.25;

pub const GAME_DURATION: Duration = Duration::from_secs(GAME_DURATION_TIME);
/// time between the end of the game (one team left, or time over) and the GameOver event
pub const GAME_OVER_DELAY: Duration = Duration::from_secs(5);
pub const START_GAME_EVENTS_AT: Duration =
    Duration::from_secs((START_EVENT_RATIO * GAME_DURATION_TIME as f64) as u64);
pub const CHECK_EVENT_INTERVAL: Duration = Duration::from_mins(4);
pub const EVENT_PROBA: f64 = 0.15; // percent of chance to have an event at each event interval
pub const EVENT_PREVENT_NOISE_SECS: u8 = 120;
pub const EVENT_WARNING_DELAY: Duration = Duration::from_secs(30);

// Carbs boost event
pub const CARBS_BOOST_COEFF: f64 = 2.0;
pub const CARBS_BOOST_DURATION: Duration = Duration::from_secs(2 * 60); // 2 min
