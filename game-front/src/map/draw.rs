//! draws the cells of the map: a tile, then what stands on it

use bevy::prelude::*;
use game_protocol::CellTerrain;
use hexx::{Hex, HexLayout};

use crate::game_state::FrameSet;
use crate::map::current::CurrentMap;
use crate::map::models::{TILE_SCALE, on_cell, place};
use crate::map::random::{hash_hex, pick};
use crate::map::variants::spawn_variant;
use crate::map::water::{choose_coast, spawn_water, water_neighbors};

const GRASS: &str = "tiles/base/hex_grass";
const MUD: &str = "tiles/base/hex_mud";
const DESERT: &str = "tiles/base/hex_desert";

const FORESTS: &[&str] = &[
    "decoration/nature/trees_A_small",
    "decoration/nature/trees_A_large",
    "decoration/nature/trees_B_small",
    "decoration/nature/trees_B_large",
];
const MOUNTAINS: &[&str] = &[
    "decoration/nature/mountain_A",
    "decoration/nature/mountain_A_grass",
    "decoration/nature/mountain_A_grass_trees",
    "decoration/nature/mountain_B",
    "decoration/nature/mountain_B_grass",
    "decoration/nature/mountain_B_grass_trees",
    "decoration/nature/mountain_C",
    "decoration/nature/mountain_C_grass",
    "decoration/nature/mountain_C_grass_trees",
];
const ROCKS: &[&str] = &[
    "decoration/nature/rock_single_A",
    "decoration/nature/rock_single_B",
    "decoration/nature/rock_single_C",
    "decoration/nature/rock_single_D",
    "decoration/nature/rock_single_E",
];
const SINGLE_TREES: &[&str] = &["decoration/nature/tree_single_A", "decoration/nature/tree_single_B"];

const CASTLE: &str = "buildings/blue/building_castle_blue";
const WELL: &str = "buildings/yellow/building_well_yellow";
// what is around the well: model, distance from the center, angle in degrees
const WELL_PROPS: &[(&str, f32, f32)] = &[
    ("decoration/props/barrel", 0.65, 20.0),
    ("decoration/props/bucket_water", 0.55, 80.0),
    ("decoration/props/crate_A_big", 0.7, 150.0),
    ("decoration/props/resource_stone", 0.7, 225.0),
    ("decoration/props/sack", 0.6, 300.0),
];

pub fn draw_map(mut commands: Commands, mut current: ResMut<CurrentMap>, asset_server: Res<AssetServer>) {
    if current.to_draw.is_empty() {
        return;
    }
    let layout = HexLayout::pointy();
    let map = &mut *current;
    // takes the list and leaves an empty one: each cell is drawn once
    let to_draw = std::mem::take(&mut map.to_draw);

    for hex in &to_draw {
        let pos: Vec2 = layout.hex_to_world_pos(*hex);

        // a base or a well takes the whole cell: no tree, rock or mountain on it
        if map.bases.contains(hex) {
            place(&mut commands, &asset_server, GRASS, on_cell(pos));
            let transform = on_cell(pos).with_scale(Vec3::splat(0.5 * TILE_SCALE));
            place(&mut commands, &asset_server, CASTLE, transform);
            continue;
        }
        if map.resources.contains(hex) {
            place(&mut commands, &asset_server, GRASS, on_cell(pos));
            spawn_well(&mut commands, &asset_server, pos);
            continue;
        }
        let terrain = map.cells[hex].terrain;
        match terrain {
            CellTerrain::Plain => {
                place(&mut commands, &asset_server, GRASS, on_cell(pos));
                if let Some(decoration) = plain_decoration(*hex) {
                    place(&mut commands, &asset_server, decoration, on_cell(pos));
                }
            }
            CellTerrain::Forest => {
                place(&mut commands, &asset_server, GRASS, on_cell(pos));
                place(&mut commands, &asset_server, pick(*hex, FORESTS), on_cell(pos));
            }
            CellTerrain::Mountain => {
                place(&mut commands, &asset_server, GRASS, on_cell(pos));
                place(&mut commands, &asset_server, pick(*hex, MOUNTAINS), on_cell(pos));
            }
            CellTerrain::Mud => {
                place(&mut commands, &asset_server, MUD, on_cell(pos));
                spawn_variant(&mut commands, &asset_server, pos, *hex, terrain);
            }
            CellTerrain::Desert => {
                place(&mut commands, &asset_server, DESERT, on_cell(pos));
                spawn_variant(&mut commands, &asset_server, pos, *hex, terrain);
            }
            CellTerrain::Water => {
                for old_model in map.water.remove(hex).unwrap_or_default() {
                    commands.entity(old_model).despawn();
                }
                let coast = choose_coast(water_neighbors(*hex, &map.cells));
                // the coast tiles are already different from each other
                let mut models = if coast.is_none() {
                    spawn_variant(&mut commands, &asset_server, pos, *hex, terrain)
                } else {
                    Vec::new()
                };
                models.push(spawn_water(&mut commands, &asset_server, pos, coast));
                map.water.insert(*hex, models);
            }
        }
    }
}

/// some plains have a rock or a tree
fn plain_decoration(hex: Hex) -> Option<&'static str> {
    let random_number = hash_hex(hex, 0);
    if random_number < 0.15 {
        Some(pick(hex, ROCKS))
    } else if random_number > 0.50 && random_number < 0.65 {
        Some(pick(hex, SINGLE_TREES))
    } else {
        None
    }
}

/// a resource point: a well in the middle, with things around it
fn spawn_well(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2) {
    let transform = on_cell(pos).with_scale(Vec3::splat(1.4 * TILE_SCALE));
    place(commands, asset_server, WELL, transform);
    for (path, distance, angle) in WELL_PROPS {
        let offset = Vec2::from_angle(angle.to_radians()) * *distance * TILE_SCALE;
        let transform = on_cell(pos + offset).with_scale(Vec3::splat(1.5 * TILE_SCALE));
        place(commands, asset_server, path, transform);
    }
}

pub struct DrawPlugin;

impl Plugin for DrawPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_map.in_set(FrameSet::Show));
    }
}
