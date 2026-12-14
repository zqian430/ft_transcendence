use bevy_ecs::prelude::Resource;
use fastnoise_lite::*;
use hexx::{Hex, Vec2, algorithms::a_star, hex};
use rand::seq::{IndexedRandom, IteratorRandom};
use std::collections::{HashMap, HashSet};

use super::coords::hex_at_grid;
use crate::constants::{MIN_BASE_DISTANCE, MAX_MAP_GENERATIONS, RATIO_TERRAIN, MANDATORY_AIR_PER_PLAYER, EASY_MODE};
use game_protocol::{Cell, CellKind, CellTerrain};

#[derive(Resource, Debug, Clone)]
pub struct Map {
    pub cells: HashMap<Hex, Cell>,
    pub bases: Vec<Hex>,
    pub resources: Vec<Hex>,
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

/// cost to move through a cell of this terrain, None if it cannot be crossed
pub fn move_cost(terrain: CellTerrain) -> Option<u8> {
    match terrain {
        CellTerrain::Plain => Some(1),
        CellTerrain::Desert => Some(2),
        CellTerrain::Forest => Some(3),
        CellTerrain::Mud => Some(4),
        CellTerrain::Mountain => Some(5),
        CellTerrain::Water => None,
    }
}

fn get_cell_of_type(cells: &HashMap<Hex, Cell>, cell_type: CellTerrain) -> Hex {
    let cell = cells
        .iter()
        .filter(|(_, cell)| cell.terrain == cell_type)
        .map(|(pos, _)| *pos)
        .choose(&mut rand::rng());

    if let Some(res) = cell {
        return res;
    };

    hex(0, 0)
}

/// reorders bases by team: bases[0..team_size] = team 0, then team 1...
/// teammates are as close as possible
fn assign_teams(bases: &mut Vec<Hex>, team_size: u8) {
    let mut best = None;
    search_teams(bases, team_size as usize, &mut Vec::new(), &mut vec![false; bases.len()], 0, &mut best);

    if let Some((_, order)) = best {
        *bases = order.iter().map(|&i| bases[i]).collect();
    }
}

/// adds bases one by one to `order`, team by team, keeps the cheapest complete order in `best`
/// cost = sum of the distances between teammates
fn search_teams(
    bases: &[Hex],
    team_size: usize,
    order: &mut Vec<usize>,
    used: &mut Vec<bool>,
    cost: u32,
    best: &mut Option<(u32, Vec<usize>)>,
) {
    // Already worse than the best solution
    if best.as_ref().is_some_and(|(best_cost, _)| cost >= *best_cost) {
        return;
    }
    if order.len() == bases.len() {
        *best = Some((cost, order.clone()));
        return;
    }

    // Teammates already placed in the team being filled
    let team_start = order.len() / team_size * team_size;
    let teammates: Vec<usize> = order[team_start..].to_vec();
    // Increasing indices inside a team: each team is tried only once
    let first = teammates.last().map_or(0, |&last| last + 1);

    for i in first..bases.len() {
        if used[i] {
            continue;
        }
        let added: u32 = teammates.iter().map(|&t| bases[i].unsigned_distance_to(bases[t])).sum();
        used[i] = true;
        order.push(i);
        search_teams(bases, team_size, order, used, cost + added, best);
        order.pop();
        used[i] = false;
    }
}

impl Map {
    /// generates terrains until every player can get a base
    pub fn new(nb_players: u8, team_size: u8) -> Result<Self, String> {
        let mandatory_air = nb_players as u16 * MANDATORY_AIR_PER_PLAYER;
        let size = {
            let s = mandatory_air.isqrt();
            (if s * s == mandatory_air { s } else { s + 1 }) as u8
        };

        for _ in 0..MAX_MAP_GENERATIONS {
            let mut map = Self::generate_terrain(size, size);
            if let Some(mut bases) = Self::place_bases(&map.get_base_candidates(), nb_players as usize) {
                if EASY_MODE {
                    assign_teams(&mut bases, team_size);
                }
                map.bases = bases;

                let resources = map.place_resources(nb_players, team_size);
                map.resources = resources;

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
            resources: Vec::new(),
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
            cell.terrain = into;
        }

        // Convert neighbours
        let neighbours: Vec<Hex> = self.neighbours(start_cell).collect();
        for neighbour in neighbours {
            let is_from = self
                .cells
                .get(&neighbour)
                .is_some_and(|c| c.terrain == from1 || c.terrain == from2);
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
                cell.terrain == CellTerrain::Plain
                    && self.neighbours(**pos).count() == 6
                    && self.neighbours(**pos).all(|n| {
                        self.get_cell(n)
                            .is_some_and(|c| c.terrain == CellTerrain::Plain)
                    })
            })
            .map(|(pos, _)| *pos)
            .collect()
    }

    fn place_bases(candidates: &[Hex], nb_players: usize) -> Option<Vec<Hex>> {
        if candidates.len() < nb_players {
            return None;
        }
        let bases: Vec<Hex> = candidates
            .sample(&mut rand::rng(), nb_players)
            .copied()
            .collect();

        let far_enough = bases.iter().enumerate().all(|(i, a)| {
            bases[i + 1..]
                .iter()
                .all(|b| a.unsigned_distance_to(*b) >= MIN_BASE_DISTANCE as u32)
        });
        far_enough.then_some(bases)
    }

    /// EASY_MODE: resources between the teams, else on random cells
    fn place_resources(&self, nb_players: u8, team_size: u8) -> Vec<Hex> {
        // Choose the number of resources to keep
        let nb_teams = nb_players / team_size;
        let nb_resources = rand::random_range(nb_teams - 1..nb_teams + 2) as usize;

        if EASY_MODE {
            self.place_resources_between_teams(team_size, nb_resources)
        } else {
            self.place_resources_randomly(nb_resources)
        }
    }

    /// `nb_resources` random cells, neither Water nor a base
    fn place_resources_randomly(&self, nb_resources: usize) -> Vec<Hex> {
        let candidates: Vec<Hex> = self
            .cells
            .iter()
            .filter(|(pos, cell)| cell.terrain != CellTerrain::Water && !self.bases.contains(pos))
            .map(|(pos, _)| *pos)
            .collect();

        candidates
            .sample(&mut rand::rng(), nb_resources)
            .copied()
            .collect()
    }

    /// one resource in the middle of each pair of teams, then keep `nb_resources` of them
    fn place_resources_between_teams(&self, team_size: u8, nb_resources: usize) -> Vec<Hex> {
        let mut res = Vec::new();

        // Get team bases: center of each team (bases are ordered by team)
        let team_bases: Vec<Hex> = self
            .bases
            .chunks(team_size as usize)
            .map(|team| Hex::round((team.iter().map(|base| base.as_vec2()).sum::<Vec2>() / team.len() as f32).to_array()))
            .collect();

        // Get resources candidates
        for (i, team_base1) in team_bases.iter().enumerate() {
            for (j, team_base2) in team_bases.iter().enumerate() {
                // Skip same starting bases, and pairs already done (j-i = i-j)
                if j <= i {
                    continue;
                }

                // Get middle point
                let pos_1 = team_base1.as_vec2();
                let pos_2 = team_base2.as_vec2();
                let middle = Hex::round(((pos_1 + pos_2) / 2.0).to_array());
                res.push(self.nearest_non_water(middle));
            }
        }

        // Delete some candidates
        while res.len() > nb_resources {
            let index = rand::random_range(0..res.len());
            res.remove(index);
        }

        res
    }

    /// `cell` if it is not Water, else the closest cell that is not Water
    fn nearest_non_water(&self, cell: Hex) -> Hex {
        let is_water = self
            .get_cell(cell)
            .is_some_and(|c| c.terrain == CellTerrain::Water);
        if !is_water {
            return cell;
        }

        self.cells
            .iter()
            .filter(|(_, c)| c.terrain != CellTerrain::Water)
            .map(|(pos, _)| *pos)
            .min_by_key(|pos| pos.unsigned_distance_to(cell))
            .unwrap_or(cell)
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
            resources: self.resources.clone(),
            width: self.width,
            height: self.height,
        }
    }
}
