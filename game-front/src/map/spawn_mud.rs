
use crate::map::hex::{HexagonBase, TILE_SCALE};
use bevy::prelude::*;

#[derive(Component)]
pub struct MudInstance;

pub fn spawn_mud(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2) {
    commands.spawn((
        MudInstance,
        WorldAssetRoot(
            asset_server
                .load(GltfAssetLabel::Scene(0).from_asset(HexagonBase::HexMud.asset_path())),
        ),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE)),
    ));
}
