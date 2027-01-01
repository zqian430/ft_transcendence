use std::time::Instant;

use hexx::Hex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModifierType {
    Passive(String),
    Temporary(String),
    //TODO: remove this bonus when the ressource is taken by the enemy
    Resources(Hex), // position of the ressource point
}

#[derive(Debug, Clone)]
pub struct StatModifier {
    pub source: ModifierType,
    pub carbs_multiplier: f32,
    pub damage_reduction: f32,
    /// carbs added to each regeneration, before the multiplier
    pub carbs_flat_bonus: f32,
    pub max_carbs_bonus: f32,
    /// cells of vision added around the deployed units and buildings
    pub vision_bonus: u32,
    pub expires_at: Option<Instant>,
}

#[derive(Debug, Clone, Default)]
pub struct PlayerStats {
    modifiers: Vec<StatModifier>,
}

impl PlayerStats {
    /// product of every carbs multiplier, 1.0 without modifiers
    pub fn carbs_multiplier(&self) -> f32 {
        self.modifiers
            .iter()
            .map(|modifier| modifier.carbs_multiplier)
            .product()
    }

    /// the carbs multipliers that do not last, with their end
    pub fn temporary_carbs_multipliers(&self) -> impl Iterator<Item = (f32, Instant)> {
        self.modifiers
            .iter()
            .filter(|modifier| modifier.carbs_multiplier != 1.0)
            .filter_map(|modifier| Some((modifier.carbs_multiplier, modifier.expires_at?)))
    }

    pub fn carbs_flat_bonus(&self) -> f32 {
        self.modifiers
            .iter()
            .map(|modifier| modifier.carbs_flat_bonus)
            .sum()
    }

    pub fn max_carbs_bonus(&self) -> f32 {
        self.modifiers
            .iter()
            .map(|modifier| modifier.max_carbs_bonus)
            .sum()
    }

    pub fn vision_bonus(&self) -> u32 {
        self.modifiers
            .iter()
            .map(|modifier| modifier.vision_bonus)
            .sum()
    }

    pub fn add_modifier(&mut self, modifier: StatModifier) {
        self.modifiers.push(modifier);
    }

    pub fn remove_modifier(&mut self, source: &ModifierType) {
        self.modifiers.retain(|modifier| &modifier.source != source);
    }

    /// removes the temporary modifiers that are over
    pub fn remove_expired(&mut self, now: Instant) {
        self.modifiers
            .retain(|modifier| modifier.expires_at.is_none_or(|end| now < end));
    }
}
