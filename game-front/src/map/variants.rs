//! small models on the water, mud and desert tiles, so that a large area does not look repetitive
//! (forest, mountain and plain already have random models)

use std::f32::consts::TAU;

use bevy::prelude::*;
use game_protocol::CellTerrain;
use hexx::Hex;

use crate::map::hex::TILE_SCALE;
use crate::map::random_assets::hash_hex;

const MAX_MODELS: u32 = 3;

// the surface of the water tile is lower than the other tiles
const WATER_LEVEL: f32 = -0.2 * TILE_SCALE;

const WATER: &[&str] = &["waterlily_A", "waterlily_B", "waterplant_A", "waterplant_B", "waterplant_C"];
const MUD: &[&str] = &["tree_single_A_cut", "tree_single_B_cut", "waterplant_A", "waterplant_C"];
const DESERT: &[&str] = &["rock_single_A", "rock_single_B", "rock_single_C", "rock_single_D", "rock_single_E"];

#[derive(Component)]
pub struct TileVariant;

/// adds 0 to 3 small models: everything comes from the cell, so a cell always looks the same
pub fn spawn_variant(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2, hex: Hex, terrain: CellTerrain) -> Vec<Entity> {
    let (models, height, scale) = match terrain {
        CellTerrain::Water => (WATER, WATER_LEVEL, 2.5),
        CellTerrain::Mud => (MUD, 0.0, 2.0),
        CellTerrain::Desert => (DESERT, 0.0, 1.5),
        _ => return Vec::new(),
    };
    let count = (hash_hex(hex, 1) * (MAX_MODELS + 1) as f32) as u32;
    let mut spawned = Vec::new();
    let first_angle = hash_hex(hex, 2) * TAU;

    for i in 0..count {
        let model = models[(hash_hex(hex, 10 + i) * models.len() as f32) as usize];
        // around the center of the tile, far from each other
        let angle = first_angle + i as f32 * TAU / MAX_MODELS as f32;
        let offset = Vec2::from_angle(angle) * 0.5 * TILE_SCALE;
        let path = format!("KayKit_Medieval/Assets/gltf/decoration/nature/{model}.gltf");

        let entity = commands.spawn((
            TileVariant,
            WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
            Transform::from_xyz(pos.x + offset.x, height, pos.y + offset.y)
                .with_rotation(Quat::from_rotation_y(angle))
                .with_scale(Vec3::splat(scale * TILE_SCALE)),
        ));
        spawned.push(entity.id());
    }
    spawned
}
