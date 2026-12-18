use crate::map::{hex::{HexagonBase, TILE_SCALE}};
use crate::map::plain_decoration::SingleRock;
use crate::map::plain_decoration::SingleTree;
use bevy::prelude::*;

#[derive(Component)]
pub struct PlainInstance;

#[derive(Component)]
pub struct PlainDecoration;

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

pub fn spawn_rock_decoration(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2, rock: SingleRock) {
    commands.spawn((
        PlainDecoration,
        WorldAssetRoot(
            asset_server
                .load(GltfAssetLabel::Scene(0).from_asset(rock.asset_path())),
        ),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE)),
    ));
}

pub fn spawn_tree_decoration(commands: &mut Commands, asset_server: &AssetServer, pos: Vec2, tree: SingleTree) {
    commands.spawn((
        PlainDecoration,
        WorldAssetRoot(
            asset_server
                .load(GltfAssetLabel::Scene(0).from_asset(tree.asset_path())),
        ),
        Transform::from_xyz(pos.x, 0.0, pos.y).with_scale(Vec3::splat(TILE_SCALE)),
    ));
}
