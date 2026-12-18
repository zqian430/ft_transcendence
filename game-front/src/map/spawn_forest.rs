use bevy::prelude::*;

use crate::map::tree::Tree;
use crate::map::hex::{HexagonBase, TILE_SCALE};

#[derive(Component)]
pub struct ForestInstance;

pub fn spawn_forest(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2, tree: Tree) {
    commands.spawn((
        ForestInstance,
        WorldAssetRoot(
            asset_server.load(
                GltfAssetLabel::Scene(0)
                    .from_asset(HexagonBase::HexGrass.asset_path()),
            ),
        ),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE)),
    ));
    commands.spawn((
        ForestInstance,
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(tree.asset_path()))),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE)),
    ));
}
