
use super::player::Player;

pub enum CellKind {
    Basement,
    Resource,
    Construction,
    Basic,
}

pub enum CellTerrain {
    Water,
    Mud,
    Plain,
    Forest,
    Mountain,
}

pub struct Cell {
    owner: Option<Player>,
    kind: CellKind,
    terrain: CellTerrain,
}

impl Cell {
    pub fn new(owner: Option<Player>, kind: CellKind, terrain: CellTerrain) -> Self {
        Cell {
            owner: owner,
            kind: kind,
            terrain: terrain,
        }
    }

    pub fn get_terrain(&self) -> &CellTerrain {
        &self.terrain
    }

    pub fn move_cost(&self) -> Option<u8> {
        match self.terrain {
            CellTerrain::Plain => Some(1),
            CellTerrain::Forest => Some(2),
            CellTerrain::Mountain => Some(4),
            CellTerrain::Mud => Some(3),
            CellTerrain::Water => None,
        }
    }
}
