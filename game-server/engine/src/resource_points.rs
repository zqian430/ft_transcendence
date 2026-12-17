//! who holds each resource point of the map

use std::collections::HashMap;

use bevy_ecs::prelude::Resource;
use hexx::Hex;

use crate::player::PlayerId;

/// holder of each resource point, a point missing from the map is neutral
#[derive(Resource, Debug, Default)]
pub struct ResourcePoints(HashMap<Hex, PlayerId>);

impl ResourcePoints {
    pub fn owner(&self, hex: Hex) -> Option<PlayerId> {
        self.0.get(&hex).copied()
    }

    /// gives `hex` to `player`, returns the previous holder
    pub fn claim(&mut self, hex: Hex, player: PlayerId) -> Option<PlayerId> {
        self.0.insert(hex, player)
    }

    /// holders of the points among `cells`
    pub fn owners_in<'a>(&'a self, cells: &'a [Hex]) -> impl Iterator<Item = (Hex, PlayerId)> + 'a {
        cells
            .iter()
            .filter_map(|&cell| self.owner(cell).map(|owner| (cell, owner)))
    }
}

/// new holder of a point held by `current`, with `present` the players that have a card on it:
/// the holder (or a friend) there keeps it, else the point goes to the visitors if they agree
pub fn next_holder(
    current: Option<PlayerId>,
    present: &[PlayerId],
    are_enemies: impl Fn(PlayerId, PlayerId) -> bool,
) -> Option<PlayerId> {
    let first = *present.iter().min_by_key(|player| player.0)?;
    if let Some(holder) = current {
        if present.iter().any(|&player| !are_enemies(player, holder)) {
            return None;
        }
    }
    present
        .iter()
        .all(|&player| !are_enemies(first, player))
        .then_some(first)
}
