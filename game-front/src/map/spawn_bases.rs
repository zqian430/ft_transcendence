use crate::map::buildings::Buildings;
use crate::map::hex::TILE_SCALE;
use bevy::prelude::*;

#[derive(Component)]
pub struct BuildingsInstance;

pub fn spawn_building(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2) {
    commands.spawn((
        BuildingsInstance,
        WorldAssetRoot(
            asset_server.load(GltfAssetLabel::Scene(0).from_asset(Buildings::Bases.asset_path())),
        ),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(0.5 * TILE_SCALE)),
    ));
}
