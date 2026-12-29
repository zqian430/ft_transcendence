//! what a card is: game-server only sends its name

use crate::units::models::BUILDINGS;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CardKind {
    Unit,
    Building,
    Spell {
        /// the spell touches every cell at most this far from where it is cast
        radius: u32,
    },
}

/// name, radius: the same as in game-server/engine/cards.json
const SPELLS: [(&str, u32); 6] = [
    ("Fireball", 1),
    ("Shield", 2),
    ("War drum", 2),
    ("Freeze", 2),
    ("Heal", 2),
    ("Vision", 4),
];

pub fn kind_of(card: &str) -> CardKind {
    if BUILDINGS.contains(&card) {
        return CardKind::Building;
    }
    match SPELLS.iter().find(|(name, _)| *name == card) {
        Some((_, radius)) => CardKind::Spell { radius: *radius },
        None => CardKind::Unit,
    }
}
