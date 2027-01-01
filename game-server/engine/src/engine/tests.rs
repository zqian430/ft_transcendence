//! card placement and entity sync, through the Engine like the server uses it

use std::collections::HashMap;
use std::sync::Arc;

use bevy_ecs::prelude::*;
use game_protocol::{CellTerrain, Element, GameEvent, GameMsg};
use hexx::Hex;

use super::Engine;
use crate::cards::{CardDatabase, Health};
use crate::constants::{BASE_TERRITORY_RADIUS, HAND_SIZE};
use crate::exchange::{EventTarget, GameCommand, OutgoingEvent};
use crate::map::Map;
use crate::map::coords::hex_to_world;
use crate::player::{Player, PlayerId};

const P0: PlayerId = PlayerId(0);
const P1: PlayerId = PlayerId(1);

fn cards() -> Arc<CardDatabase> {
    let public = include_str!("../../cards.json");
    let private = include_str!("../../private_cards.json");
    Arc::new(CardDatabase::from_json(public, private).expect("invalid cards"))
}

/// 1v1 game where both players chose an element and have every card of their deck in hand
fn engine() -> Engine {
    let deck: Vec<String> = cards()
        .get_public_cards()
        .iter()
        .take(2 * HAND_SIZE)
        .map(|card| card.name.clone())
        .collect();
    let decks = HashMap::from([("a".to_string(), deck.clone()), ("b".to_string(), deck)]);
    let mut engine = Engine::new(&[vec!["a".into()], vec!["b".into()]], &decks, cards()).unwrap();

    let mut players = engine.world.query::<&mut Player>();
    for mut player in players.iter_mut(&mut engine.world) {
        player.deck.current_cards = player.deck.all_cards.clone();
    }
    for player in [P0, P1] {
        engine.push_command(GameCommand { player, msg: GameMsg::ChoseElement { element: Element::Fire } });
    }
    engine.tick();
    engine
}

fn map(engine: &Engine) -> &Map {
    engine.world.resource::<Map>()
}

/// a cell at exactly `distance` cells from the base of `player`, on the map and not Water
fn cell_from_base(engine: &Engine, player: PlayerId, distance: u32) -> Hex {
    let map = map(engine);
    let base = map.bases[player.0 as usize];
    base.ring(distance)
        .find(|hex| map.get_cell(*hex).is_some_and(|cell| cell.terrain != CellTerrain::Water))
        .expect("no land cell around the base")
}

fn play(engine: &mut Engine, player: PlayerId, card: &str, hex: Hex) -> Vec<OutgoingEvent> {
    let pos = hex_to_world(hex);
    engine.push_command(GameCommand {
        player,
        msg: GameMsg::PlayCard { card: card.into(), x: pos.x, y: pos.y, target_x: pos.x, target_y: pos.y },
    });
    engine.tick()
}

fn events_of(events: &[OutgoingEvent], player: PlayerId) -> Vec<&GameEvent> {
    events
        .iter()
        .filter(|e| e.target == EventTarget::Player(player) || e.target == EventTarget::All)
        .map(|e| &e.event)
        .collect()
}

fn error_of(events: &[OutgoingEvent], player: PlayerId) -> Option<String> {
    events_of(events, player).into_iter().find_map(|e| match e {
        GameEvent::Error { message } => Some(message.clone()),
        _ => None,
    })
}
