//! cards definitions

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::constants::{
    DAMAGE_BONUS_PER_LEVEL, EFFECT_BONUS_PER_LEVEL, HEALTH_BONUS_PER_LEVEL,
    PROTECTION_BONUS_PER_LEVEL, RANGE_BONUS_PER_LEVEL, RARITY_COMMON, RARITY_EPIC,
    RARITY_LEGENDARY, RARITY_RARE, SPEED_BONUS_PER_LEVEL, SPELL_LEVELS_PER_RADIUS,
};

/// stats of what a card deploys, in the protocol for the CardUpgraded event
pub use game_protocol::CardType;

/// what a card does to the entities it reaches, `team_effects` on its side, `opps_effects` on the others:
#[derive(Deserialize, Serialize, Debug, Clone, PartialEq)]
#[serde(default, deny_unknown_fields)]
pub struct CardEffect {
    pub damage: u32,
    pub protection: i32,
    pub health: u32,
    pub speed: f32,
    pub attack_speed: f32,
}

impl Default for CardEffect {
    fn default() -> Self {
        Self {
            damage: 0,
            protection: 0,
            health: 0,
            speed: 1.0,
            attack_speed: 1.0,
        }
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
        CardType::Spell {
            radius,
            duration,
            reveal,
            delay,
        } => CardType::Spell {
            radius: radius.saturating_add((level - 1) / SPELL_LEVELS_PER_RADIUS),
            duration,
            reveal,
            delay,
        },
        CardType::Unit {
            health,
            attack_range,
            vision_range,
            radius,
            speed,
            attack_speed,
            protection,
        } => CardType::Unit {
            health: get_boosted_u32(health, HEALTH_BONUS_PER_LEVEL, level),
            attack_range: get_boosted_u8(attack_range, RANGE_BONUS_PER_LEVEL, level),
            vision_range,
            radius,
            speed: get_boosted_f32(speed, SPEED_BONUS_PER_LEVEL, level),
            attack_speed,
            protection,
        },
        CardType::Building {
            health,
            range,
            radius,
            attack_speed,
            protection,
        } => CardType::Building {
            health: get_boosted_u32(health, HEALTH_BONUS_PER_LEVEL, level),
            range: get_boosted_u8(range, RANGE_BONUS_PER_LEVEL, level),
            radius,
            attack_speed,
            protection,
        },
    }
}

/// boosts a multiplier (speed, attack_speed) by growing its gap to 1.0, the neutral value:
/// 1.5 -> 1.6 (faster), 0.5 -> 0.4 (slower), 1.0 stays 1.0 (no effect), never under 0.0 (frozen)
fn get_boosted_multiplier(value: f32, bonus_per_level: f64, level: u8) -> f32 {
    (1.0 + (value as f64 - 1.0) * stat_multiplier(bonus_per_level, level)).max(0.0) as f32
}

/// the lasting effects of a spell (protection, speed, attack speed) get stronger with its level
fn boost_lasting_effects(effect: &mut CardEffect, level: u8) {
    effect.protection = (effect.protection as f64
        * stat_multiplier(PROTECTION_BONUS_PER_LEVEL, level))
    .round() as i32;
    effect.speed = get_boosted_multiplier(effect.speed, EFFECT_BONUS_PER_LEVEL, level);
    effect.attack_speed =
        get_boosted_multiplier(effect.attack_speed, EFFECT_BONUS_PER_LEVEL, level);
}

/// `card` with the stats of `level`: health, range and unit speed from its type,
/// damage and heal from its effects, and for a spell its radius and lasting effects
pub fn boost_card(card: &Card, level: u8) -> Card {
    let mut boosted = card.clone();
    boosted.card_type = boost_card_type(&card.card_type, level);
    boosted.opps_effects.damage =
        get_boosted_u32(card.opps_effects.damage, DAMAGE_BONUS_PER_LEVEL, level);
    boosted.team_effects.health =
        get_boosted_u32(card.team_effects.health, HEALTH_BONUS_PER_LEVEL, level);
    if matches!(card.card_type, CardType::Spell { .. }) {
        boost_lasting_effects(&mut boosted.team_effects, level);
        boost_lasting_effects(&mut boosted.opps_effects, level);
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
        Ok(Self {
            cards,
            ids,
            nb_public,
        })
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
