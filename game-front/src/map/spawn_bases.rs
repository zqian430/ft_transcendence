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

// what is around the well: model, distance from the center, angle in degrees
const WELL_PROPS: &[(&str, f32, f32)] = &[
    ("barrel", 0.65, 20.0),
    ("bucket_water", 0.55, 80.0),
    ("crate_A_big", 0.7, 150.0),
    ("resource_stone", 0.7, 225.0),
    ("sack", 0.6, 300.0),
];

/// a resource point: a well in the middle, with things around it
pub fn spawn_well(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2) {
    commands.spawn((
        BuildingsInstance,
        WorldAssetRoot(
            asset_server.load(GltfAssetLabel::Scene(0).from_asset(Buildings::Well.asset_path())),
        ),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(1.4 * TILE_SCALE)),
    ));
    for (model, distance, angle) in WELL_PROPS {
        let offset = Vec2::from_angle(angle.to_radians()) * *distance * TILE_SCALE;
        let path = format!("KayKit_Medieval/Assets/gltf/decoration/props/{model}.gltf");
        commands.spawn((
            BuildingsInstance,
            WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset(path))),
            Transform::from_xyz(pos.x + offset.x, 0.0, pos.y + offset.y)
                .with_scale(Vec3::splat(1.5 * TILE_SCALE)),
        ));
    }
}
