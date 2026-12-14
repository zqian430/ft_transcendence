//! cards definitions

use crate::constants::{
    DAMAGE_BONUS_PER_LEVEL, HEALTH_BONUS_PER_LEVEL, RANGE_BONUS_PER_LEVEL, RARITY_COMMON,
    RARITY_EPIC, RARITY_LEGENDARY, RARITY_RARE, SPEED_BONUS_PER_LEVEL,
};
pub use game_protocol::CardType;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;


fn stat_multiplier(bonus_per_level: f64, level: u8) -> f64 {
    (1.0 + bonus_per_level).powi(level as i32 - 1)
}

fn get_boosted_u32(value: u32, bonus_per_level: f64, level: u8) -> u32 {
    (value as f64 * stat_multiplier(bonus_per_level, level)).round() as u32
}

//TODO: speed and range as float, small values barely change once rounded
fn get_boosted_u8(value: u8, bonus_per_level: f64, level: u8) -> u8 {
    (value as f64 * stat_multiplier(bonus_per_level, level)).round() as u8
}

pub fn boost_card(card_type: &CardType, level: u8) -> CardType {
    match *card_type {
        CardType::Spell {
            damage,
            radius,
            range,
        } => CardType::Spell {
            damage: get_boosted_u32(damage, DAMAGE_BONUS_PER_LEVEL, level),
            radius,
            range: get_boosted_u8(range, RANGE_BONUS_PER_LEVEL, level),
        },
        CardType::Unit {
            health,
            damage,
            range,
            speed,
        } => CardType::Unit {
            health: get_boosted_u32(health, HEALTH_BONUS_PER_LEVEL, level),
            damage: get_boosted_u32(damage, DAMAGE_BONUS_PER_LEVEL, level),
            range: get_boosted_u8(range, RANGE_BONUS_PER_LEVEL, level),
            speed: get_boosted_u8(speed, SPEED_BONUS_PER_LEVEL, level),
        },
        CardType::Building {
            health,
            damage,
            range,
        } => CardType::Building {
            health: get_boosted_u32(health, HEALTH_BONUS_PER_LEVEL, level),
            damage: get_boosted_u32(damage, DAMAGE_BONUS_PER_LEVEL, level),
            range: get_boosted_u8(range, RANGE_BONUS_PER_LEVEL, level),
        },
    }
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
}

/// index of a card in the CardDatabase
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CardId(pub u16);

/// every card of the game
#[derive(Debug)]
pub struct CardDatabase {
    cards: Vec<Card>,
    ids: HashMap<String, CardId>,
}

impl CardDatabase {
    /// parses and adds one card to the database
    pub fn from_json(json: &str) -> Result<Self, String> {
        let cards: Vec<Card> = serde_json::from_str(json).map_err(|err| err.to_string())?;

        let mut ids = HashMap::with_capacity(cards.len());
        for (i, card) in cards.iter().enumerate() {
            let id = u16::try_from(i).map_err(|_| "too many cards".to_string())?;
            if ids.insert(card.name.clone(), CardId(id)).is_some() {
                return Err(format!("card {} is defined twice", card.name));
            }
        }
        Ok(Self { cards, ids })
    }

    pub fn get_card(&self, id: CardId) -> Option<&Card> {
        self.cards.get(id.0 as usize)
    }

    pub fn get_id_of(&self, name: &str) -> Option<CardId> {
        self.ids.get(name).copied()
    }

    pub fn get_all_cards(&self) -> &[Card] {
        &self.cards
    }
}

/// cards shared by every game
#[derive(bevy_ecs::prelude::Resource)]
pub struct Cards(pub std::sync::Arc<CardDatabase>);
