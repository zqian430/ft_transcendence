//! which player owns each cell of the map

use std::collections::HashMap;

use bevy_ecs::prelude::Resource;
use hexx::Hex;

use crate::player::PlayerId;

/// owner of each claimed cell, a cell missing from the map is neutral
#[derive(Resource, Debug, Default)]
pub struct Territory(HashMap<Hex, PlayerId>);

impl Territory {
    /// owner of `hex`, None if the cell is neutral
    pub fn owner(&self, hex: Hex) -> Option<PlayerId> {
        self.0.get(&hex).copied()
    }

    pub fn is_owned_by(&self, hex: Hex, player: PlayerId) -> bool {
        self.owner(hex) == Some(player)
    }

    /// gives `hex` to `player`, returns the previous owner
    pub fn claim(&mut self, hex: Hex, player: PlayerId) -> Option<PlayerId> {
        self.0.insert(hex, player)
    }

    /// makes `hex` neutral again, returns its previous owner
    pub fn release(&mut self, hex: Hex) -> Option<PlayerId> {
        self.0.remove(&hex)
    }

    /// true if `hex` is owned by `player` or at most `distance` cells away from one of his cells
    pub fn is_near(&self, hex: Hex, player: PlayerId, distance: u32) -> bool {
        hex.range(distance).any(|cell| self.is_owned_by(cell, player))
    }

    /// every cell owned by `player`
    pub fn cells_of(&self, player: PlayerId) -> impl Iterator<Item = Hex> + '_ {
        self.0
            .iter()
            .filter(move |&(_, &owner)| owner == player)
            .map(|(&hex, _)| hex)
    }
}
