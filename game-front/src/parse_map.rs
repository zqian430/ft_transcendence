use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use game_protocol::Cell;
use game_protocol::CellTerrain;
use game_protocol::GameEvent;
use game_protocol::ServerMsg;
use hexx::{Hex, HexLayout, Vec2};

use crate::game_state::AppState;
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
use crate::map::variants::spawn_variant;
use crate::network::FromServer;

/// the part of the map the player knows
#[derive(Resource, Default)]
pub struct CurrentMap {
    pub cells: HashMap<Hex, Cell>,
    bases: HashSet<Hex>,
    resources: HashSet<Hex>,
    /// position of the player's own base
    pub home: Vec2,
    // cells that draw_map has to draw, or to draw again
    to_draw: HashSet<Hex>,
    // models of each water cell: a coast changes when the land next to it is discovered
    water: HashMap<Hex, Vec<Entity>>,
}

impl CurrentMap {
    /// adds the cells the player did not know: only these ones are drawn, not the whole map again
    fn add(&mut self, cells: &[(Hex, Cell)], bases: &[Hex], resources: &[Hex]) {
        self.bases.extend(bases);
        self.resources.extend(resources);
        for (hex, cell) in cells {
            if self.cells.insert(*hex, cell.clone()).is_some() {
                continue;
            }
            self.to_draw.insert(*hex);
            if cell.terrain != CellTerrain::Water {
                let coasts = hex.all_neighbors().into_iter().filter(|next| self.water.contains_key(next));
                self.to_draw.extend(coasts);
            }
        }
    }
}

#[derive(Resource)]
pub struct CurrentHand {
    pub cards: Vec<String>,
    pub costs: Vec<u32>,
}

/// reads the map sent by game-server: the known cells at the start, then the new ones
pub fn receive_map(
    mut commands: Commands,
    mut messages: MessageReader<FromServer>,
    mut map: ResMut<CurrentMap>,
    mut next: ResMut<NextState<AppState>>,
) {
    for FromServer(message) in messages.read() {
        match message {
            // there is no map in the snapshot until the player has chosen an element
            ServerMsg::Game(event @ GameEvent::Snapshot { map: Some(_), .. }) => {
                read_snapshot(event, &mut commands, &mut map);
                next.set_if_different(AppState::InGame);
            }
            ServerMsg::Game(GameEvent::CellsRevealed { cells, bases, resources }) => {
                map.add(cells, bases, resources);
            }
            _ => {}
        }
    }
}

fn read_snapshot(event: &GameEvent, commands: &mut Commands, current: &mut CurrentMap) {
    let GameEvent::Snapshot { map: Some(map), hand, hand_costs, entities, teammates, opponents, .. } = event else {
        return;
    };
    current.add(&map.cells, &map.bases, &map.resources);

    // the player's own base is the one that belongs to none of the others
    let is_other = |name: &String| teammates.iter().chain(opponents).any(|player| player.name == *name);
    let own_base = entities
        .iter()
        .find(|entity| entity.card == "Base" && entity.owner.as_ref().is_some_and(|name| !is_other(name)));
    if let Some(base) = own_base {
        current.home = Vec2::new(base.x, base.y);
    } else if let Some(base) = map.bases.first() {
        current.home = HexLayout::pointy().hex_to_world_pos(*base);
    }

    commands.insert_resource(CurrentHand {
        cards: hand.clone(),
        costs: hand_costs.clone(),
    });
}

/// a map to work on the game without game-server ("make web")
pub fn load_test_map(mut commands: Commands, mut map: ResMut<CurrentMap>) {
    // game-server has already sent the real one
    if !map.cells.is_empty() {
        return;
    }
    let msg: ServerMsg = serde_json::from_str(include_str!("snapshot_map.json"))
        .expect("snapshot json");
    if let ServerMsg::Game(event) = &msg {
        read_snapshot(event, &mut commands, &mut map);
    }
}

pub fn draw_map(mut commands: Commands, mut current: ResMut<CurrentMap>, asset_server: Res<AssetServer>) {
    if current.to_draw.is_empty() {
        return;
    }
    let layout = HexLayout::pointy();
    let map = &mut *current;

    for hex in &std::mem::take(&mut map.to_draw) {
        let cell = &map.cells[hex];
        let pos: Vec2 = layout.hex_to_world_pos(*hex);

        // a base or a well takes the whole cell: no tree, rock or mountain on it
        if map.bases.contains(hex) || map.resources.contains(hex) {
            spawn_plain::spawn_plain(&mut commands, &asset_server, pos);
            if map.bases.contains(hex) {
                spawn_bases::spawn_building(&mut commands, &asset_server, pos);
            } else {
                spawn_bases::spawn_well(&mut commands, &asset_server, pos);
            }
            continue;
        }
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
            for old_model in map.water.remove(hex).unwrap_or_default() {
                commands.entity(old_model).despawn();
            }
            let neighbor = water_neighbors(*hex, &map.cells);
            let choose_coast = choose_coast(neighbor);
            // the coast tiles are already different from each other
            let mut models = if choose_coast.is_none() {
                spawn_variant(&mut commands, &asset_server, pos, *hex, cell.terrain)
            } else {
                Vec::new()
            };
            models.push(spawn_water::spawn_water(&mut commands, &asset_server, pos, choose_coast));
            map.water.insert(*hex, models);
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
            spawn_variant(&mut commands, &asset_server, pos, *hex, cell.terrain);
        }
        if cell.terrain == CellTerrain::Desert {
            spawn_desert::spawn_desert(&mut commands, &asset_server, pos);
            spawn_variant(&mut commands, &asset_server, pos, *hex, cell.terrain);
        }
    }
}
