use crate::map::moutain::Mountain;
use crate::map::hex::{HexagonBase, TILE_SCALE};
use bevy::prelude::*;

#[derive(Component)]
pub struct MountainInstance;

pub fn spawn_mountain(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2, mountain: Mountain) {
    commands.spawn((
        MountainInstance,
        WorldAssetRoot(
            asset_server.load(
                GltfAssetLabel::Scene(0)
                    .from_asset(HexagonBase::HexGrass.asset_path()),
            ),
        ),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE)),
    ));
    commands.spawn((
        MountainInstance,
        WorldAssetRoot(
            asset_server
                .load(GltfAssetLabel::Scene(0).from_asset(mountain.asset_path())),
        ),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE)),
    ));
}
