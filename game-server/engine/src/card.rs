//! cards definitions

use crate::constants::{RARITY_COMMON, RARITY_EPIC, RARITY_LEGENDARY, RARITY_RARE};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Deserialize, Serialize, Debug, Clone)]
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
