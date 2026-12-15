//! cards definitions

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::constants::{
    DAMAGE_BONUS_PER_LEVEL, HEALTH_BONUS_PER_LEVEL, RANGE_BONUS_PER_LEVEL, RARITY_COMMON,
    RARITY_EPIC, RARITY_LEGENDARY, RARITY_RARE, SPEED_BONUS_PER_LEVEL,
};

/// stats of what a card deploys, in the protocol for the CardUpgraded event
pub use game_protocol::CardType;

/// what a card does to the entities it reaches, `team_effects` on its side, `opps_effects` on the others:
/// - spell: applied once at the impact, to every entity within `radius`.
///   `damage` and `health` are instant, `protection`, `speed` and `attack_speed` last `duration` seconds
/// - unit / building: `team_effects` are its own stats (protection, speed, attack_speed),
///   `opps_effects.damage` is the damage of each of its attacks
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct CardEffect {
    /// instant damage
    pub damage: u32,
    /// percent of the damage taken that is ignored (can be negative)
    pub protection: i32,
    /// instant heal, never above the max health
    pub health: u32,
    /// movement speed multiplier
    pub speed: f32,
    /// attack speed multiplier
    pub attack_speed: f32,
}

impl Default for CardEffect {
    fn default() -> Self {
        Self { damage: 0, protection: 0, health: 0, speed: 1.0, attack_speed: 1.0 }
    }
}

impl CardEffect {
    /// true if this effect changes a stat over time (protection, speed or attack speed)
    pub fn is_lasting(&self) -> bool {
        self.protection != 0 || self.speed != 1.0 || self.attack_speed != 1.0
    }
}

fn stat_multiplier(bonus_per_level: f64, level: u8) -> f64 {
    (1.0 + bonus_per_level).powi(level as i32 - 1)
}

fn get_boosted_u32(value: u32, bonus_per_level: f64, level: u8) -> u32 {
    (value as f64 * stat_multiplier(bonus_per_level, level)).round() as u32
}

//TODO: range as float, small values barely change once rounded
fn get_boosted_u8(value: u8, bonus_per_level: f64, level: u8) -> u8 {
    (value as f64 * stat_multiplier(bonus_per_level, level)).round() as u8
}

fn get_boosted_f32(value: f32, bonus_per_level: f64, level: u8) -> f32 {
    (value as f64 * stat_multiplier(bonus_per_level, level)) as f32
}

fn boost_card_type(card_type: &CardType, level: u8) -> CardType {
    match *card_type {
        CardType::Spell { radius, range, duration } => CardType::Spell {
            radius,
            range: get_boosted_u8(range, RANGE_BONUS_PER_LEVEL, level),
            duration,
        },
        CardType::Unit { health, range, radius } => CardType::Unit {
            health: get_boosted_u32(health, HEALTH_BONUS_PER_LEVEL, level),
            range: get_boosted_u8(range, RANGE_BONUS_PER_LEVEL, level),
            radius,
        },
        CardType::Building { health, range, radius } => CardType::Building {
            health: get_boosted_u32(health, HEALTH_BONUS_PER_LEVEL, level),
            range: get_boosted_u8(range, RANGE_BONUS_PER_LEVEL, level),
            radius,
        },
    }
}

/// `card` with the stats of `level`: health and range from its type,
/// damage and heal from its effects, and the speed of a unit
pub fn boost_card(card: &Card, level: u8) -> Card {
    let mut boosted = card.clone();
    boosted.card_type = boost_card_type(&card.card_type, level);
    boosted.opps_effects.damage = get_boosted_u32(card.opps_effects.damage, DAMAGE_BONUS_PER_LEVEL, level);
    boosted.team_effects.health = get_boosted_u32(card.team_effects.health, HEALTH_BONUS_PER_LEVEL, level);
    if matches!(card.card_type, CardType::Unit { .. }) {
        boosted.team_effects.speed = get_boosted_f32(card.team_effects.speed, SPEED_BONUS_PER_LEVEL, level);
    }
    boosted
}

#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(deny_unknown_fields)]
pub enum CardRarity {
    Common,
    Rare,
    Epic,
    Legendary,
}

impl CardRarity {
    pub fn get_proba_ratio(&self) -> f64 {
        match self {
            CardRarity::Common => RARITY_COMMON,
            CardRarity::Rare => RARITY_RARE,
            CardRarity::Epic => RARITY_EPIC,
            _ => RARITY_LEGENDARY,
        }
    }
}

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(deny_unknown_fields)]
pub struct Card {
    pub name: String,
    pub cost: u32,
    pub card_type: CardType,
    pub rarity: CardRarity,

    #[serde(default)]
    pub team_effects: CardEffect,
    #[serde(default)]
    pub opps_effects: CardEffect,
}

/// index of a card in the CardDatabase
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CardId(pub u16);

/// every card of the game: the public cards (cards.json), that players put in their decks,
/// then the private cards (private_cards.json), only used by the game itself (events...)
#[derive(Debug)]
pub struct CardDatabase {
    cards: Vec<Card>,
    ids: HashMap<String, CardId>,
    /// the public cards are `cards[..nb_public]`
    nb_public: usize,
}

impl CardDatabase {
    /// parses the public and the private cards, every name must be unique across both
    pub fn from_json(public_json: &str, private_json: &str) -> Result<Self, String> {
        let parse = |json: &str, kind: &str| {
            serde_json::from_str::<Vec<Card>>(json).map_err(|err| format!("{kind} cards: {err}"))
        };
        let mut cards = parse(public_json, "public")?;
        let nb_public = cards.len();
        cards.extend(parse(private_json, "private")?);

        let mut ids = HashMap::with_capacity(cards.len());
        for (i, card) in cards.iter().enumerate() {
            let id = u16::try_from(i).map_err(|_| "too many cards".to_string())?;
            if ids.insert(card.name.clone(), CardId(id)).is_some() {
                return Err(format!("card {} is defined twice", card.name));
            }
        }
        Ok(Self { cards, ids, nb_public })
    }

    pub fn get_card(&self, id: CardId) -> Option<&Card> {
        self.cards.get(id.0 as usize)
    }

    /// id of any card, public or private: for the engine only
    pub fn get_id_of(&self, name: &str) -> Option<CardId> {
        self.ids.get(name).copied()
    }

    /// id of a card players can use, None for unknown and private cards
    pub fn get_public_id_of(&self, name: &str) -> Option<CardId> {
        self.get_id_of(name).filter(|id| self.is_public(*id))
    }

    pub fn is_public(&self, id: CardId) -> bool {
        (id.0 as usize) < self.nb_public
    }

    /// public and private cards
    pub fn get_all_cards(&self) -> &[Card] {
        &self.cards
    }

    /// cards players can put in their decks
    pub fn get_public_cards(&self) -> &[Card] {
        &self.cards[..self.nb_public]
    }

    /// cards only used by the game itself
    pub fn get_private_cards(&self) -> &[Card] {
        &self.cards[self.nb_public..]
    }
}

/// cards shared by every game
#[derive(bevy_ecs::prelude::Resource)]
pub struct Cards(pub std::sync::Arc<CardDatabase>);
