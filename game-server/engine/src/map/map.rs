
use bevy_ecs::prelude::Resource;
use fastnoise_lite::*;
use hexx::{Hex, algorithms::a_star, hex};
use rand::seq::IteratorRandom;
use std::collections::HashMap;

use crate::constants::{RATIO_TERRAIN, MIN_BASE_DISTANCE};
use game_protocol::{Cell, CellKind, CellTerrain};

#[derive(Resource, Debug, Clone)]
pub struct Map {
    pub cells: HashMap<Hex, Cell>,
    pub bases: Vec<Hex>,
    pub width: u8,
    pub height: u8,
}

fn init_map(noise: FastNoiseLite, width: u8, height: u8) -> HashMap<Hex, Cell> {
    let mut cells = HashMap::new();
    for x in 0..width {
        for y in 0..height {
            // Get terrain type
            let terrain = {
                let value = noise.get_noise_2d(x as f32, y as f32) + 1.0;
                let all_terrains = [
                    CellTerrain::Water,
                    CellTerrain::Mud,
                    CellTerrain::Plain,
                    CellTerrain::Forest,
                    CellTerrain::Mountain,
                ];

                let mut limit: f32 = 0.0;
                let mut selected = all_terrains[0];

                for (ter_index, ter_ratio) in RATIO_TERRAIN.iter().enumerate() {
                    limit += ter_ratio;
                    if value < limit {
                        selected = all_terrains[ter_index];
                        break;
                    }
                }

                selected
            };

            // Insert cell inside map
            cells.insert(hex(x as i32, y as i32), Cell::new(CellKind::Basic, terrain));
        }
    }

    cells
}

fn get_cell_of_type(cells: &HashMap<Hex, Cell>, cell_type: CellTerrain) -> Hex {
    let cell = cells
        .iter()
        .filter(|(_, cell)| cell.get_terrain() == &cell_type)
        .map(|(pos, _)| *pos)
        .choose(&mut rand::rng());

    if let Some(res) = cell {
        return res;
    };

    hex(0, 0)
}

impl Map {
    pub fn new(width: u8, height: u8, nb_players: u8) -> Self {
        // Init noise
        let seed: i32 = rand::random();
        let mut noise = FastNoiseLite::with_seed(seed);
        noise.set_noise_type(Some(NoiseType::OpenSimplex2));
        noise.set_frequency(Some(0.04));
        noise.set_fractal_type(Some(FractalType::DomainWarpIndependent));
        noise.set_fractal_octaves(Some(2));

        // Setup map
        let mut cells = init_map(noise, width, height);
        let mut temp_map = Map {
            cells: cells.clone(),
            width,
            height,
            bases: Vec::new(),
        };

        temp_map.display("first_map.png");

        // Setup desert parts
        for _ in 0..3 {
            let mud_cell = get_cell_of_type(&cells, CellTerrain::Mud);
            temp_map.transform_zone_into(
                mud_cell,
                CellTerrain::Desert,
                CellTerrain::Mud,
                CellTerrain::Water,
            );
            cells = temp_map.cells.clone();
        }

        // Setup players base
        let mut bases: Vec<Hex> = Vec::new();
        for _ in 0..nb_players {
            let base = temp_map.get_player_base(&cells, &bases, MIN_BASE_DISTANCE);
            let Some(pos) = base else {
                continue;
            };
            bases.push(pos);
        }

        Map {
            cells,
            width,
            height,
            bases,
        }
    }

    fn transform_zone_into(
        &mut self,
        start_cell: Hex,
        into: CellTerrain,
        from1: CellTerrain,
        from2: CellTerrain,
    ) {
        if into == from1 || into == from2 {
            return;
        }

        // Convert start cell
        if let Some(cell) = self.cells.get_mut(&start_cell) {
            cell.set_terrain(into);
        }

        // Convert neighbours
        let neighbours: Vec<Hex> = self.neighbours(start_cell).collect();
        for neighbour in neighbours {
            let is_from = self
                .cells
                .get(&neighbour)
                .is_some_and(|c| c.get_terrain() == &from1 || c.get_terrain() == &from2);
            if is_from {
                self.transform_zone_into(neighbour, into, from1, from2);
            }
        }
    }

    fn get_player_base(
        &self,
        cells: &HashMap<Hex, Cell>,
        bases: &[Hex],
        min_distance: u8,
    ) -> Option<Hex> {
        cells
	        .iter()
	        .filter(|(pos, cell)| {
				// Keep Plain Cells
	            matches!(cell.get_terrain(), CellTerrain::Plain)
	                && bases.iter().all(|b| {
					    let dist = (**pos).unsigned_distance_to(*b);
					    dist >= min_distance as u32
					})
					// With only Plain neighbours
					&& self.neighbours(**pos).all(|n| self.get_cell(n).is_some_and(|c| matches!(c.get_terrain(), CellTerrain::Plain)))

					// Not at on a border
					&& self.neighbours(**pos).count() == 6
	        })
	        .map(|(pos, _)| *pos)
	        .choose(&mut rand::rng())
    }

    // Helpers
    pub fn neighbours(&self, hex: Hex) -> impl Iterator<Item = Hex> + '_ {
        hex.all_neighbors()
            .into_iter()
            .filter(|h| self.contains(*h))
    }

    pub fn path(&self, from: Hex, to: Hex) -> Option<Vec<Hex>> {
        a_star(from, to, |_, next| {
            self.get_cell(next).and_then(|_| Some(1))
        })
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

    pub fn to_protocol(&self) -> game_protocol::Map {
        game_protocol::Map {
            cells: self.cells.iter().map(|(&pos, cell)| (pos, cell.clone())).collect(),
            bases: self.bases.clone(),
            width: self.width,
            height: self.height,
        }
    }
}

impl From<&Map> for game_protocol::Map {
    fn from(map: &Map) -> Self {
        map.to_protocol()
    }
}
