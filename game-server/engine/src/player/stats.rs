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
    pub elixir_multiplier: f32,
    pub damage_reduction: f32,
    /// elixir added to each regeneration, before the multiplier
    pub elixir_flat_bonus: u32,
    pub max_elixir_bonus: u32,
    /// cells of vision added around the deployed units and buildings
    pub vision_bonus: u32,
    pub expires_at: Option<Instant>,
}

#[derive(Debug, Clone, Default)]
pub struct PlayerStats {
    modifiers: Vec<StatModifier>,
}

impl PlayerStats {
    /// product of every elixir multiplier, 1.0 without modifiers
    pub fn elixir_multiplier(&self) -> f32 {
        self.modifiers
            .iter()
            .map(|modifier| modifier.elixir_multiplier)
            .product()
    }

    pub fn elixir_flat_bonus(&self) -> u32 {
        self.modifiers
            .iter()
            .map(|modifier| modifier.elixir_flat_bonus)
            .sum()
    }

    pub fn max_elixir_bonus(&self) -> u32 {
        self.modifiers
            .iter()
            .map(|modifier| modifier.max_elixir_bonus)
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
