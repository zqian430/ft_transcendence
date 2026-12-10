//! what each player has seen of the map

use std::collections::{HashMap, HashSet};

use bevy_ecs::prelude::*;
use game_protocol::GameEvent;
use hexx::Hex;

use crate::constants::UNIT_VISION_RADIUS;
use crate::deployed::{Owner, Position};
use crate::engine_struct::{EventTarget, OutgoingEvent, PendingEvents};
use crate::map::Map;
use crate::player::{Player, PlayerId, Team};

/// reveals the cells around every unit or building placed or moved during this tick,
/// to its owner, his teammates and his allies
pub(crate) fn update_vision(
    moved: Query<(&Position, &Owner), Changed<Position>>,
    mut players: Query<(&PlayerId, &mut Player)>,
    map: Res<Map>,
    mut events: ResMut<PendingEvents>,
) {
    let mut seen_by_player: HashMap<PlayerId, HashSet<Hex>> = HashMap::new();
    for (position, player) in &moved {
        let cells = map.cells_around(position.hex(), UNIT_VISION_RADIUS);
        seen_by_player.entry(player.0).or_default().extend(cells);
    }
    if seen_by_player.is_empty() {
        return;
    }

    // Team and allies of each owner
    let mut shared_vision_players: HashMap<PlayerId, (Team, Vec<PlayerId>)> = HashMap::new();
    for (player_id, player) in &players {
        if seen_by_player.contains_key(player_id) {
            shared_vision_players.insert(*player_id, (player.team, player.alliances.clone()));
        }
    }

    for (id, mut player) in &mut players {
        let mut new_seen_cells = Vec::new();
        for (seen_by, cells) in &seen_by_player {
            let Some((seen_by_team, seen_by_allies)) = shared_vision_players.get(seen_by) else {
                continue;
            };
            if player.team != *seen_by_team && !seen_by_allies.contains(id) {
                continue;
            }
            for &cell in cells {
                if player.explored.insert(cell) {
                    new_seen_cells.push(cell);
                }
            }
        }

        // dont send anything in those cases
        if new_seen_cells.is_empty() || player.element.is_none() {
            continue;
        }
        events.0.push(OutgoingEvent {
            target: EventTarget::Player(*id),
            event: cells_revealed(&map, &new_seen_cells),
        });
    }
}

/// gives to receiver the cells explored by giver
pub(crate) fn share_explored(
    map: &Map,
    receiver_id: PlayerId,
    receiver: &mut Player,
    giver: &Player,
) -> Option<(EventTarget, GameEvent)> {
    let new_cells: Vec<Hex> = giver
        .explored
        .difference(&receiver.explored)
        .copied()
        .collect();
    receiver.explored.extend(&new_cells);

    // dont send anything in those cases
    if new_cells.is_empty() || receiver.element.is_none() {
        return None;
    }
    Some((
        EventTarget::Player(receiver_id),
        cells_revealed(map, &new_cells),
    ))
}

/// event sent to a player who just discovered new cells
pub(crate) fn cells_revealed(map: &Map, new_cells: &[Hex]) -> GameEvent {
    GameEvent::CellsRevealed {
        cells: new_cells
            .iter()
            .filter_map(|&cell| map.get_cell(cell).map(|info| (cell, info.clone())))
            .collect(),
        bases: map
            .bases
            .iter()
            .filter(|base| new_cells.contains(base))
            .copied()
            .collect(),
    }
}
