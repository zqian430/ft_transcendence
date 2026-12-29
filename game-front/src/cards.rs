//! what a card is: game-server only sends its name

use crate::units::models::BUILDINGS;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardKind {
    Unit,
    Building,
    Spell {
        /// the spell touches every cell at most this far from where it is cast
        radius: u32,
        /// it can be cast outside the territory of the player
        anywhere: bool,
    },
}

/// name, radius, can be cast anywhere: the same as in game-server/engine/cards.json
const SPELLS: [(&str, u32, bool); 6] = [
    ("Fireball", 1, false),
    ("Shield", 2, false),
    ("War drum", 2, false),
    ("Freeze", 2, false),
    ("Heal", 2, false),
    ("Vision", 4, true),
];

pub fn kind_of(card: &str) -> CardKind {
    if BUILDINGS.contains(&card) {
        return CardKind::Building;
    }
    match SPELLS.iter().find(|(name, ..)| *name == card) {
        Some((_, radius, anywhere)) => CardKind::Spell { radius: *radius, anywhere: *anywhere },
        None => CardKind::Unit,
    }
}
