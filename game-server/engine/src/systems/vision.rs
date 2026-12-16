//! reveals the map around the deployed entities

use std::collections::{HashMap, HashSet};

use bevy_ecs::prelude::*;
use hexx::Hex;

use crate::cards::{Owner, Position};
use crate::constants::UNIT_VISION_RADIUS;
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::map::Map;
use crate::player::{Player, PlayerId, Team};
use crate::vision::cells_revealed;

/// reveals the cells around every unit or building placed or moved during this tick,
/// to its owner, his teammates and his allies
pub(crate) fn update_vision(
    moved: Query<(&Position, &Owner), Changed<Position>>,
    mut players: Query<(&PlayerId, &mut Player)>,
    map: Res<Map>,
    mut events: ResMut<PendingEvents>,
) {
    if moved.is_empty() {
        return;
    }
    let vision_radius: HashMap<PlayerId, u32> = players
        .iter()
        .map(|(id, player)| (*id, player.card_vision_radius()))
        .collect();

    let mut seen_by_player: HashMap<PlayerId, HashSet<Hex>> = HashMap::new();
    for (position, owner) in &moved {
        let radius = vision_radius
            .get(&owner.0)
            .copied()
            .unwrap_or(UNIT_VISION_RADIUS);
        let cells = map.cells_around(position.hex(), radius);
        seen_by_player.entry(owner.0).or_default().extend(cells);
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
