//! who holds each resource point of the map

use std::collections::HashMap;

use bevy_ecs::prelude::Resource;
use hexx::Hex;

use crate::constants::{RESOURCE_POINT_BONUS, RESOURCE_POINT_COEFF};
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

    /// number of points held by `player`
    pub fn held_by(&self, player: PlayerId) -> usize {
        self.0.values().filter(|&&holder| holder == player).count()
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

/// carbs multiplier of a player holding `held` points, his base counts as one more:
/// grows faster and faster, and stays 1.0 with the base alone
pub fn production_multiplier(held: usize) -> f32 {
    let points = (held + 1) as f32;
    1.0 + RESOURCE_POINT_BONUS * (points.powf(RESOURCE_POINT_COEFF) - 1.0)
}
