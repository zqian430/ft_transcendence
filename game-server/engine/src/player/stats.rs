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
