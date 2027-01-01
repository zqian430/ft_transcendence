//! the map as game-server sends it: the cells the player knows

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;

use game_protocol::{Cell, CellTerrain, GameEvent, ServerMsg};
use hexx::{Hex, HexLayout, Vec2};

use crate::game_state::{AppState, FrameSet};
use crate::network::FromServer;

/// card name of the main base, the same as in game-server (BASE_CARD)
const BASE_CARD: &str = "Base";

/// the part of the map the player knows
#[derive(Resource, Default)]
pub struct CurrentMap {
    pub cells: HashMap<Hex, Cell>,
    pub bases: HashSet<Hex>,
    pub resources: HashSet<Hex>,
    /// width and height of the whole map, in cells
    pub size: UVec2,
    /// position of the player's own base
    pub home: Vec2,
    // cells that draw_map has to draw, or to draw again
    pub to_draw: HashSet<Hex>,
    // models of each water cell: a coast changes when the land next to it is discovered
    pub water: HashMap<Hex, Vec<Entity>>,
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

/// reads the map sent by game-server: the known cells at the start, then the new ones
pub fn receive_map(
    mut messages: MessageReader<FromServer>,
    mut map: ResMut<CurrentMap>,
    mut next: ResMut<NextState<AppState>>,
) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Game(GameEvent::CellsRevealed { cells, bases, resources }) => {
                map.add(cells, bases, resources);
            }
            // there is no map before the player has chosen an element
            ServerMsg::Game(event @ GameEvent::Snapshot { map: Some(_), .. }) => {
                read_snapshot(event, &mut map);
                next.set_if_different(AppState::InGame);
            }
            _ => {}
        }
    }
}

/// does nothing when there is no map in this event
fn read_snapshot(event: &GameEvent, current: &mut CurrentMap) {
    let GameEvent::Snapshot { map: Some(map), entities, teammates, opponents, .. } = event else {
        return;
    };
    current.add(&map.cells, &map.bases, &map.resources);
    current.size = UVec2::new(map.width.into(), map.height.into());

    // the player's own base: its owner is not one of the other players
    let others: Vec<&String> = teammates.iter().chain(opponents).map(|player| &player.name).collect();
    let own_base = entities.iter().find(|entity| {
        entity.card == BASE_CARD && entity.owner.as_ref().is_some_and(|owner| !others.contains(&owner))
    });
    if let Some(base) = own_base {
        current.home = Vec2::new(base.x, base.y);
    } else if let Some(base) = map.bases.first() {
        // the test map has no entities
        current.home = HexLayout::pointy().hex_to_world_pos(*base);
    }
}

/// a map to work on the game without game-server ("make web")
pub fn load_test_map(
    mut map: ResMut<CurrentMap>,
    mut messages: MessageWriter<FromServer>,
) {
    // game-server has already sent the real one
    if !map.cells.is_empty() {
        return;
    }
    let msg: ServerMsg = serde_json::from_str(include_str!("test_map.json"))
        .expect("snapshot json");
    if let ServerMsg::Game(event) = &msg {
        read_snapshot(event, &mut map);
    }
    // the units and the hand are read from the messages, like the ones of game-server
    messages.write(FromServer(msg));
}

pub struct CurrentMapPlugin;

impl Plugin for CurrentMapPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CurrentMap>()
            .add_systems(Update, receive_map.in_set(FrameSet::Receive))
            .add_systems(OnEnter(AppState::InGame), load_test_map);
    }
}
