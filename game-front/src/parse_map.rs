use bevy::prelude::*;

use game_protocol::GameEvent;
use game_protocol::Map;
use game_protocol::ServerMsg;
use hexx::{HexLayout, Vec2};

#[derive(Resource, Deref, DerefMut)]
pub struct CurrentMap(pub Map);

#[derive(Component)]
pub struct HexInstance;

// need to be change, no api call to get the map
pub fn get_map(mut commands: Commands) {
    let map = include_str!("snapshot_map.json");

    let msg: ServerMsg = serde_json::from_str(&map).expect("Getting game map from str");
    let map = match msg {
        ServerMsg::Game(GameEvent::Snapshot { map: Some(map), .. }) => map,
        _ => panic!("Snapshot without map"),
    };
    commands.insert_resource(CurrentMap(map));
}

pub fn draw_map(mut commands: Commands, map: Res<CurrentMap>, asset_server: Res<AssetServer>) {
    // map.cells, map.bases, map.width, etc.
    let layout = HexLayout::pointy();
    for (hex, cell) in &map.cells {
        let pos: Vec2 = layout.hex_to_world_pos(*hex);
        commands.spawn((
            HexInstance,
            WorldAssetRoot(
                asset_server.load(GltfAssetLabel::Scene(0).from_asset("hexa_temp.gltf")),
            ),
            Transform::from_xyz(pos.x, 0.0, pos.y),
        ));
    }
}
