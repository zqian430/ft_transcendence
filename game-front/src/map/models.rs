//! the 3D models of the KayKit pack: how to load one and put it on a cell

use bevy::prelude::*;

use crate::game_state::AppState;

/// makes a tile as large as a cell of `HexLayout::pointy()`: sqrt(3) / 2
pub const TILE_SCALE: f32 = 0.866_025_4;

/// a model to spawn, from its path in the gltf folder of the pack, without the extension
pub fn model(asset_server: &AssetServer, path: &str, transform: Transform) -> impl Bundle + use<> {
    let path = format!("KayKit_Medieval/Assets/gltf/{path}.gltf");
    (
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
        transform,
    )
}

/// in the middle of a cell, at the size of a tile
pub fn on_cell(pos: Vec2) -> Transform {
    Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE))
}

/// spawns a model of the map, removed at the end of the match
pub fn place(commands: &mut Commands, asset_server: &AssetServer, path: &str, transform: Transform) -> Entity {
    commands.spawn((DespawnOnExit(AppState::InGame), model(asset_server, path, transform))).id()
}
