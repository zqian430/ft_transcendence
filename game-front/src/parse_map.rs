use bevy::prelude::*;

use game_protocol::CellTerrain;
use game_protocol::GameEvent;
use game_protocol::Map;
use game_protocol::ServerMsg;
use hexx::{HexLayout, Vec2};

use crate::map::random_assets::random_moutain;
use crate::map::random_assets::random_rock;
use crate::map::random_assets::random_single_tree;
use crate::map::random_assets::random_tree;
use crate::map::random_assets::hash_hex;
use crate::map::spawn_bases;
use crate::map::spawn_forest;
use crate::map::spawn_plain;
use crate::map::spawn_moutain;
use crate::map::spawn_mud;
use crate::map::spawn_desert;
use crate::map::spawn_water;
use crate::map::spawn_water::choose_coast;
use crate::map::spawn_water::water_neighbors;

#[derive(Resource, Deref, DerefMut)]
pub struct CurrentMap(pub Map);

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
    let layout = HexLayout::pointy();

    for (hex, cell) in &map.cells {
        let pos: Vec2 = layout.hex_to_world_pos(*hex);

        if cell.terrain == CellTerrain::Plain {
            let random_number = hash_hex(*hex, 0);

            spawn_plain::spawn_plain(&mut commands, &asset_server, pos);
            if random_number < 0.15 {
                let rock = random_rock(*hex);
                spawn_plain::spawn_rock_decoration(&mut commands, &asset_server, pos, rock);
            }
            if random_number > 0.50 && random_number < 0.65 {
                let s_tree = random_single_tree(*hex);
                spawn_plain::spawn_tree_decoration(&mut commands, &asset_server, pos, s_tree);
            }
        }
        if cell.terrain == CellTerrain::Water {
            let neighbor = water_neighbors(*hex, &map.cells);
            let choose_coast = choose_coast(neighbor);
            spawn_water::spawn_water(&mut commands, &asset_server, pos, choose_coast);
        }
        if cell.terrain == CellTerrain::Forest {
            let tree = random_tree(*hex);
            spawn_forest::spawn_forest(&mut commands, &asset_server, pos, tree);
        }
        if cell.terrain == CellTerrain::Mountain {
            let mountain = random_moutain(*hex);
            spawn_moutain::spawn_mountain(&mut commands, &asset_server, pos, mountain);
        }
        if cell.terrain == CellTerrain::Mud {
            spawn_mud::spawn_mud(&mut commands, &asset_server, pos);
        }
        if cell.terrain == CellTerrain::Desert {
            spawn_desert::spawn_desert(&mut commands, &asset_server, pos);
        }
    }
    for hex in &map.bases {
        let pos: Vec2 = layout.hex_to_world_pos(*hex);
        spawn_bases::spawn_building(&mut commands, &asset_server, pos);
    }
}
