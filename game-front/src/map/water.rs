//! the water tiles: their coast depends on the land around them

use std::collections::HashMap;

use bevy::prelude::*;
use game_protocol::{Cell, CellTerrain};
use hexx::{EdgeDirection, Hex};

use crate::map::models::{on_cell, place};

const WATER: &str = "tiles/base/hex_water";

pub struct CoastChoice {
    pub tile: &'static str,
    pub rotation_steps: u32, // 0..5, * 60°
}

pub fn water_neighbors(hex: Hex, cells: &HashMap<Hex, Cell>) -> [bool; 6] {
    let mut water = [true; 6];

    for (i, dir) in EdgeDirection::ALL_DIRECTIONS.into_iter().enumerate() {
        let neighbor = hex.neighbor(dir);
        let is_land = cells
            .get(&neighbor)
            .is_some_and(|cell| cell.terrain != CellTerrain::Water);

        water[i] = !is_land;
    }

    water
}

pub fn choose_coast(water: [bool; 6]) -> Option<CoastChoice> {
    let count = water.iter().filter(|&&is_water| is_water).count();

    if count == 0 {
        return Some(CoastChoice {
            tile: "tiles/coast/hex_coast_E",
            rotation_steps: 0,
        });
    }

    if count == 6 {
        return None;
    }

    let start = (0..6).find(|&i| water[i] && !water[(i + 5) % 6])?;

    let mut len = 0;
    while len < 6 && water[(start + len) % 6] {
        len += 1;
    }

    if len != count {
        return None;
    }

    // shit thing because the mesh are not align in the same way
    let (tile, base_start) = match len {
        1 => ("tiles/coast/hex_coast_A", 1),
        2 => ("tiles/coast/hex_coast_B", 1),
        3 => ("tiles/coast/hex_coast_C", 0),
        4 => ("tiles/coast/hex_coast_D", 5),
        _ => return None,
    };
    let rotation_steps = (base_start + 6 - start) % 6;

    Some(CoastChoice {
        tile,
        rotation_steps: rotation_steps as u32,
    })
}

/// the tile of a water cell: open water, or a coast turned towards the land
pub fn spawn_water(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2, coast: Option<CoastChoice>) -> Entity {
    let (path, rotation_steps) = coast.map_or((WATER, 0), |coast| (coast.tile, coast.rotation_steps));
    let angle = 60_f32.to_radians() * rotation_steps as f32;
    place(commands, asset_server, path, on_cell(pos).with_rotation(Quat::from_rotation_y(angle)))
}
