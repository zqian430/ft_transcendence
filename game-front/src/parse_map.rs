use std::fs::File;
use std::io::prelude::*;
use serde_json::{Result, Value};

use bevy::log::info;
use game_protocol::GameEvent;
use game_protocol::ServerMsg;

pub fn get_map() {
    // let map = temp_get_map_txt();
    let map = include_str!("snapshot_map.json");

    let msg: ServerMsg = serde_json::from_str(&map).expect("Getting game map from str");
    match msg {
        ServerMsg::Game(GameEvent::Snapshot { element, elixir, hand, map, .. }) => {
            info!("Snapshot: element={element:?}, elixir={elixir}, hand={hand:?}");
            match map {
                Some(map) => info!(
                    "map: {}x{}, {} cellules, {} bases, {} ressources",
                    map.width,
                    map.height,
                    map.cells.len(),
                    map.bases.len(),
                    map.resources.len()
                ),
                None => info!("map: None"),
            }
        }
        other => info!("parse OK mais autre message: {other:?}"),
    }
}
