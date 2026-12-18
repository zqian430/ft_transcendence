use crate::map::hex::{HexagonBase, TILE_SCALE};
use bevy::prelude::*;

#[derive(Component)]
pub struct PlainInstance;

pub fn spawn_plain(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2) {
    commands.spawn((
        PlainInstance,
        WorldAssetRoot(
            asset_server
                .load(GltfAssetLabel::Scene(0).from_asset(HexagonBase::HexGrass.asset_path())),
        ),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE)),
    ));
}
