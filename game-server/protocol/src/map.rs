use hexx::Hex;
use serde::{Deserialize, Serialize};

// Map
#[derive(Serialize, Deserialize, Debug, Clone)]
pub enum CellKind {
    Basement,
    Resource,
    Construction,
    Basic,
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellTerrain {
    Water,
    Mud,
    Desert,
    Plain,
    Forest,
    Mountain,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Cell {
    pub kind: CellKind,
    pub terrain: CellTerrain,
}

impl Cell {
    pub fn new(kind: CellKind, terrain: CellTerrain) -> Self {
        Self { kind, terrain }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Map {
    /// Stored as a Vec instead of HashMap<Hex, Cell> so serde_json can serialize it
    /// Hex: hexagon corridinates
    pub cells: Vec<(Hex, Cell)>,
    pub bases: Vec<Hex>,
    /// every resource point, even the unexplored ones (TODO: filter by vision like the bases)
    pub resources: Vec<Hex>,
    pub width: u8,
    pub height: u8,
}
