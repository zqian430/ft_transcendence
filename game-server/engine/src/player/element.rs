//! bonus and malus given to the cards of a player by his element

use game_protocol::Element;

use crate::constants::{
    AIR_DAMAGE_MULTIPLIER, AIR_SPEED_MULTIPLIER, EARTH_PROTECTION_BONUS, EARTH_SPEED_MULTIPLIER,
    FIRE_COST_MULTIPLIER, FIRE_DAMAGE_MULTIPLIER, WATER_COST_MULTIPLIER, WATER_PROTECTION_BONUS,
};

/// modifiers applied to every card of a player
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementBonus {
    pub damage: f32,
    pub cost: f32,
    pub speed: f32,
    pub protection: i32,
}

impl ElementBonus {
    /// no element chosen, or neutral entities (game events)
    pub const NONE: Self = Self {
        damage: 1.0,
        cost: 1.0,
        speed: 1.0,
        protection: 0,
    };

    pub fn of(element: Option<Element>) -> Self {
        match element {
            None => Self::NONE,
            Some(Element::Fire) => Self {
                damage: FIRE_DAMAGE_MULTIPLIER,
                cost: FIRE_COST_MULTIPLIER,
                ..Self::NONE
            },
            Some(Element::Air) => Self {
                speed: AIR_SPEED_MULTIPLIER,
                damage: AIR_DAMAGE_MULTIPLIER,
                ..Self::NONE
            },
            Some(Element::Earth) => Self {
                protection: EARTH_PROTECTION_BONUS,
                speed: EARTH_SPEED_MULTIPLIER,
                ..Self::NONE
            },
            Some(Element::Water) => Self {
                cost: WATER_COST_MULTIPLIER,
                protection: WATER_PROTECTION_BONUS,
                ..Self::NONE
            },
        }
    }

    /// elixir cost of a card, rounded, at least 1 for a card that is not free
    pub fn cost_of(&self, cost: u32) -> u32 {
        if cost == 0 {
            return 0;
        }
        ((cost as f32 * self.cost).round() as u32).max(1)
    }

    /// damage dealt, before the protection of the target
    pub fn damage_of(&self, damage: u32) -> u32 {
        (damage as f32 * self.damage).round() as u32
    }
}
