use hexx::Hex;
use serde::Serialize;

// Map
#[derive(Serialize, Debug, Clone)]
pub enum CellKind {
    Basement,
    Resource,
    Construction,
    Basic,
}

#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum CellTerrain {
    Water,
    Mud,
    Desert,
    Plain,
    Forest,
    Mountain,
}

#[derive(Serialize, Debug, Clone)]
pub struct Cell {
    pub kind: CellKind,
    pub terrain: CellTerrain,
}

impl Cell {
    pub fn new(kind: CellKind, terrain: CellTerrain) -> Self {
        Self { kind, terrain }
    }

    pub fn set_terrain(&mut self, terrain: CellTerrain) {
        self.terrain = terrain;
    }

    pub fn get_terrain(&self) -> &CellTerrain {
        &self.terrain
    }

    pub fn move_cost(&self) -> Option<u8> {
        match self.terrain {
            CellTerrain::Plain => Some(1),
            CellTerrain::Desert => Some(2),
            CellTerrain::Forest => Some(3),
            CellTerrain::Mud => Some(4),
            CellTerrain::Mountain => Some(5),
            CellTerrain::Water => None,
        }
    }
}

#[derive(Serialize, Debug, Clone)]
pub struct Map {
    /// Stored as a Vec instead of HashMap<Hex, Cell> so serde_json can serialize it
    /// Hex = axial coordinates of pointy-topped hexagons, center of a cell on screen:
    /// x = sqrt(3) * (hex.x + hex.y / 2), y = 1.5 * hex.y (unit = radius of a hexagon)
    pub cells: Vec<(Hex, Cell)>,
    pub bases: Vec<Hex>,
    /// every resource point, even the unexplored ones (TODO: filter by vision like the bases)
    pub resources: Vec<Hex>,
    pub width: u8,
    pub height: u8,
}
