
use fastnoise_lite::*;
use hexx::{hex, Hex, algorithms::a_star};
use std::collections::HashMap;
use rand::seq::IteratorRandom;

use crate::constants::{RATIO_TERRAIN, MIN_BASE_DISTANCE};
use super::cell::{Cell, CellKind, CellTerrain};

pub struct Map {
    pub cells: HashMap<Hex, Cell>,
	pub bases: Vec<Hex>,
    pub width: u8,
    pub height: u8,
}

impl Map {
    pub fn new(width: u8, height: u8, nb_players: u8) -> Self {
        // Init noise
        let seed: i32 = rand::random();
        let mut noise = FastNoiseLite::with_seed(seed);
        noise.set_noise_type(Some(NoiseType::OpenSimplex2));
        noise.set_frequency(Some(0.02));
        noise.set_fractal_type(Some(FractalType::DomainWarpIndependent));
        noise.set_fractal_octaves(Some(2));

        // Setup map
        let mut cells = HashMap::new();
        for x in 0..width {
            for y in 0..height {
				// Get terrain type
                let terrain = {
					let value = noise.get_noise_2d(x as f32, y as f32) + 1.0;
					let all_terrains = [
						CellTerrain::Water, CellTerrain::Mud,
						CellTerrain::Plain, CellTerrain::Forest,
						CellTerrain::Mountain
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

		let temp_map = Map { cells: cells.clone(), width, height, bases: Vec::new() };

		// Setup players base
		let mut bases: Vec<Hex> = Vec::new();
		for _ in 0..nb_players {
		    let mut base = None;
		
		    for attempt in 0..15u8 {
		        let dist = MIN_BASE_DISTANCE.saturating_sub(attempt);
		        base = temp_map.get_player_base(&cells, &bases, dist);
		        if base.is_some() {
		            break;
		        }
		    }
		
		    let Some(pos) = base else { break; };
		    bases.push(pos);
		}

        Map { cells, width, height, bases }
    }

	fn offset_distance(&self, a: Hex, b: Hex) -> u32 {
	    self.path(a, b).iter().count() as u32
	}

	fn get_player_base(&self, cells: &HashMap<Hex, Cell>, bases: &[Hex], min_distance: u8) -> Option<Hex> {
	    cells
	        .iter()
	        .filter(|(pos, cell)| {
	            matches!(cell.get_terrain(), CellTerrain::Plain)
	                && bases.iter().all(|b| self.offset_distance(**pos, *b) >= min_distance as u32)
					&& self.neighbors(**pos).all(|n| self.get_cell(n).is_some_and(|c| matches!(c.get_terrain(), CellTerrain::Plain)))
	        })
	        .map(|(pos, _)| *pos)
	        .choose(&mut rand::rng())
	}

	// Helpers
	pub fn neighbors(&self, hex: Hex) -> impl Iterator<Item = Hex> + '_ {
        hex.all_neighbors().into_iter().filter(|h| self.contains(*h))
    }

	pub fn path(&self, from: Hex, to: Hex) -> Option<Vec<Hex>> {
        a_star(from, to, |_, next| {
            self.get_cell(next).and_then(|c| c.move_cost()).map(u32::from)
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
}

