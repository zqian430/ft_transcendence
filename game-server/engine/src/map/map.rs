//! the map of a game and the questions the simulation asks about it

use std::collections::{HashMap, HashSet};

use bevy_ecs::prelude::Resource;
use hexx::{Hex, algorithms::a_star};

use game_protocol::{self, Cell, CellTerrain};

/// cost to move through a cell of this terrain, None if it cannot be crossed
pub fn move_cost(terrain: CellTerrain) -> Option<u32> {
    match terrain {
        CellTerrain::Plain => Some(1),
        CellTerrain::Desert => Some(2),
        CellTerrain::Forest => Some(3),
        CellTerrain::Mud => Some(4),
        CellTerrain::Mountain => Some(5),
        CellTerrain::Water => None,
    }
}

#[derive(Resource, Debug, Clone)]
pub struct Map {
    pub cells: HashMap<Hex, Cell>,
    pub bases: Vec<Hex>,
    pub resources: Vec<Hex>,
    pub width: u8,
    pub height: u8,
}

impl Map {
    pub fn neighbours(&self, hex: Hex) -> impl Iterator<Item = Hex> + '_ {
        hex.all_neighbors()
            .into_iter()
            .filter(|h| self.contains(*h))
    }

    /// every cell of the map at radius distance of center
    pub fn cells_around(&self, center: Hex, radius: u32) -> Vec<Hex> {
        center
            .range(radius)
            .filter(|cell| self.contains(*cell))
            .collect()
    }

    /// cheapest path from `from` to `to` (both included).
    /// `cost` = cost to enter a cell, None = impassable (ex: `move_cost` excludes Water)
    pub fn path(
        &self,
        from: Hex,
        to: Hex,
        cost: impl Fn(&Cell) -> Option<u32>,
    ) -> Option<Vec<Hex>> {
        a_star(from, to, |_, next| self.get_cell(next).and_then(&cost))
    }

    pub fn contains(&self, cell: Hex) -> bool {
        self.cells.contains_key(&cell)
    }

    pub fn get_cell(&self, cell: Hex) -> Option<&Cell> {
        self.cells.get(&cell)
    }

    pub fn get_dimensions(&self) -> (u8, u8) {
        (self.width, self.height)
    }

    /// the part of the map a player knows
    pub fn to_protocol(&self, explored: &HashSet<Hex>) -> game_protocol::Map {
        game_protocol::Map {
            cells: self
                .cells
                .iter()
                .filter(|(pos, _)| explored.contains(pos))
                .map(|(&pos, cell)| (pos, cell.clone()))
                .collect(),
            bases: self
                .bases
                .iter()
                .filter(|base| explored.contains(base))
                .copied()
                .collect(),
            resources: self
                .resources
                .iter()
                .filter(|resource| explored.contains(resource))
                .copied()
                .collect(),
            width: self.width,
            height: self.height,
        }
    }
}
