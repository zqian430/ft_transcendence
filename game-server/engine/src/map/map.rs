use bevy_ecs::prelude::Resource;
use fastnoise_lite::*;
use hexx::{Hex, algorithms::a_star, hex};
use rand::seq::{IndexedRandom, IteratorRandom};
use std::collections::{HashMap, HashSet};

use super::coords::hex_at_grid;
use crate::constants::{MIN_BASE_DISTANCE, MAX_MAP_GENERATIONS, RATIO_TERRAIN};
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
            cells.insert(hex_at_grid(x as i32, y as i32), Cell::new(CellKind::Basic, terrain));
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
    /// generates terrains until every player can get a base
    pub fn new(width: u8, height: u8, nb_players: u8) -> Result<Self, String> {
        for _ in 0..MAX_MAP_GENERATIONS {
            let mut map = Self::generate_terrain(width, height);
            if let Some(bases) = Self::place_bases(&map.get_base_candidates(), nb_players as usize) {
                map.bases = bases;
                return Ok(map);
            }
        }
        Err(format!(
            "could not place {nb_players} bases after {MAX_MAP_GENERATIONS} map generations"
        ))
    }

    /// random terrain, without bases
    fn generate_terrain(width: u8, height: u8) -> Self {
        // Init noise
        let seed: i32 = rand::random();
        let mut noise = FastNoiseLite::with_seed(seed);
        noise.set_noise_type(Some(NoiseType::OpenSimplex2));
        noise.set_frequency(Some(0.04));
        noise.set_fractal_type(Some(FractalType::DomainWarpIndependent));
        noise.set_fractal_octaves(Some(2));

        // Setup map
        let mut map = Map {
            cells: init_map(noise, width, height),
            width,
            height,
            bases: Vec::new(),
        };

        // Setup desert parts
        for _ in 0..3 {
            let mud_cell = get_cell_of_type(&map.cells, CellTerrain::Mud);
            map.transform_zone_into(
                mud_cell,
                CellTerrain::Desert,
                CellTerrain::Mud,
                CellTerrain::Water,
            );
        }

        map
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

    /// Plain cells, not on a border, whose neighbours are all Plain
    fn get_base_candidates(&self) -> Vec<Hex> {
        self.cells
            .iter()
            .filter(|(pos, cell)| {
                matches!(cell.get_terrain(), CellTerrain::Plain)
                    && self.neighbours(**pos).count() == 6
                    && self.neighbours(**pos).all(|n| {
                        self.get_cell(n)
                            .is_some_and(|c| matches!(c.get_terrain(), CellTerrain::Plain))
                    })
            })
            .map(|(pos, _)| *pos)
            .collect()
    }

    /// Farthest point sampling: the first base is random, each next one is the
    /// candidate farthest from the bases already placed.
    /// None if there are not enough candidates or if two bases are closer than MIN_BASE_DISTANCE
    fn place_bases(candidates: &[Hex], nb_players: usize) -> Option<Vec<Hex>> {
        if candidates.len() < nb_players {
            return None;
        }
        let mut bases = vec![*candidates.choose(&mut rand::rng())?];
        while bases.len() < nb_players {
            let next = candidates
                .iter()
                .filter(|c| !bases.contains(c))
                .max_by_key(|c| bases.iter().map(|b| c.unsigned_distance_to(*b)).min().unwrap_or(0))?;
            bases.push(*next);
        }

        let far_enough = bases.iter().enumerate().all(|(i, a)| {
            bases[i + 1..]
                .iter()
                .all(|b| a.unsigned_distance_to(*b) >= MIN_BASE_DISTANCE as u32)
        });
        far_enough.then_some(bases)
    }

    // Helpers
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
            width: self.width,
            height: self.height,
        }
    }
}
