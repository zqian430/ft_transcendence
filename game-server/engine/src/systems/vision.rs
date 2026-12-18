//! computes what each player sees, every VISION_REFRESH_INTERVAL
//!
//! a player sees (state visible) the cells seen by himself, his teammates and his allies:
//! - their territory
//! - the cells around their units and buildings (UNIT_VISION_RADIUS + vision passives)
//! - their temporary visions (reveal spells, attacks...)
//!
//! an eliminated player watches the game: he sees the whole map
//!
//! every visible cell becomes explored for good: its terrain stays known once the vision is lost

use std::collections::{HashMap, HashSet};

use bevy_ecs::prelude::*;
use hexx::Hex;

use super::clock::{Every, GameClock};
use crate::cards::{Owner, Position};
use crate::constants::UNIT_VISION_RADIUS;
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::map::Map;
use crate::player::{Names, Player, PlayerId, Team};
use crate::resource_points::ResourcePoints;
use crate::territory::Territory;
use crate::vision::{TemporaryVisions, cells_revealed};
use game_protocol::GameEvent;

/// when the vision of the players is computed again
#[derive(Resource, Debug)]
pub struct VisionRefresh(pub Every);

/// cells of the map at most `radius` cells away from `center`;
/// a zone bigger than the map (ex: a nuke) goes through the map cells instead of the whole hexagon
fn zone_cells(map: &Map, center: Hex, radius: u32) -> Vec<Hex> {
    let hexagon_size = 3 * radius as usize * (radius as usize + 1) + 1;
    if hexagon_size <= map.cells.len() {
        return map.cells_around(center, radius);
    }
    map.cells
        .keys()
        .filter(|cell| cell.unsigned_distance_to(center) <= radius)
        .copied()
        .collect()
}

/// updates the visible and explored cells of every player,
/// sends him the cells he explored for the first time and the changes of his vision
pub(crate) fn update_vision(
    clock: Res<GameClock>,
    mut refresh: ResMut<VisionRefresh>,
    mut temporary: ResMut<TemporaryVisions>,
    deployed: Query<(&Position, &Owner)>,
    mut players: Query<(&PlayerId, &mut Player)>,
    territory: Res<Territory>,
    map: Res<Map>,
    points: Res<ResourcePoints>,
    names: Res<Names>,
    mut events: ResMut<PendingEvents>,
) {
    if refresh.0.elapsed_count(clock.now) == 0 {
        return;
    }
    temporary.remove_expired(clock.now);

    // Cells seen by each player alone
    let vision_radius: HashMap<PlayerId, u32> = players
        .iter()
        .map(|(id, player)| (*id, player.card_vision_radius()))
        .collect();
    let mut seen_by: HashMap<PlayerId, HashSet<Hex>> = HashMap::new();
    for &id in vision_radius.keys() {
        seen_by
            .entry(id)
            .or_default()
            .extend(territory.cells_of(id));
    }
    for (position, owner) in &deployed {
        let radius = vision_radius
            .get(&owner.0)
            .copied()
            .unwrap_or(UNIT_VISION_RADIUS);
        seen_by
            .entry(owner.0)
            .or_default()
            .extend(map.cells_around(position.hex(), radius));
    }
    for vision in &temporary.0 {
        seen_by.entry(vision.player).or_default().extend(zone_cells(
            &map,
            vision.center,
            vision.radius,
        ));
    }

    // Who shares his vision with whom: teammates and allies,
    // an eliminated player shares nothing anymore (territory, temporary visions...)
    let relations: Vec<(PlayerId, Team, Vec<PlayerId>)> = players
        .iter()
        .filter(|(_, player)| !player.eliminated)
        .map(|(id, player)| (*id, player.team, player.alliances.clone()))
        .collect();

    for (id, mut player) in &mut players {
        let friends = relations
            .iter()
            .filter(|(other_id, team, _)| {
                *team == player.team || player.alliances.contains(other_id)
            })
            .map(|(other_id, _, _)| *other_id);

        let mut visible: HashSet<Hex> = HashSet::new();
        if player.eliminated {
            // already sees the whole map: nothing can change anymore
            if player.visible.len() == map.cells.len() {
                continue;
            }
            visible.extend(map.cells.keys());
        } else {
            for friend in friends {
                if let Some(cells) = seen_by.get(&friend) {
                    visible.extend(cells);
                }
            }
        }
        if visible == player.visible {
            continue;
        }

        let new_explored: Vec<Hex> = visible.difference(&player.explored).copied().collect();
        let now_visible: Vec<Hex> = visible.difference(&player.visible).copied().collect();
        let now_hidden: Vec<Hex> = player.visible.difference(&visible).copied().collect();
        player.explored.extend(&new_explored);
        player.visible = visible;

        // the client does not display the game before the element is chosen (the snapshot sends it)
        if player.element.is_none() {
            continue;
        }
        let target = EventTarget::Player(*id);
        // terrain first, so the client knows the cells that become visible
        if !new_explored.is_empty() {
            events.0.push(OutgoingEvent {
                target,
                event: cells_revealed(&map, &new_explored),
            });
        }
        let taken: Vec<(Hex, PlayerId)> = points.owners_in(&now_visible).collect();
        events.0.push(OutgoingEvent {
            target,
            event: GameEvent::VisionChanged {
                visible: now_visible,
                hidden: now_hidden,
            },
        });
        for (cell, owner) in taken {
            if let Some(name) = names.0.name_of(owner) {
                events.0.push(OutgoingEvent {
                    target,
                    event: GameEvent::ResourcePointTaken {
                        cell,
                        owner: name.to_string(),
                    },
                });
            }
        }
    }
}
