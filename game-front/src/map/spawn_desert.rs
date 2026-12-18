

use crate::map::hex::{HexagonBase, TILE_SCALE};
use bevy::prelude::*;

#[derive(Component)]
pub struct DesertInstance;

pub fn spawn_desert(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2) {
    commands.spawn((
        DesertInstance,
        WorldAssetRoot(
            asset_server
                .load(GltfAssetLabel::Scene(0).from_asset(HexagonBase::HexDesert.asset_path())),
        ),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE)),
    ));
}
