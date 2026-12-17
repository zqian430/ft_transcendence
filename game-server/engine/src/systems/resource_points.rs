//! the holder of a resource point changes when only one side has cards on it,
//! each point held gives carbs to its holder

use std::collections::HashMap;

use bevy_ecs::prelude::*;
use hexx::Hex;

use crate::cards::{Owner, Position};
use crate::combat::Relations;
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::map::Map;
use crate::player::{ModifierType, Names, Player, PlayerId};
use crate::resource_points::{ResourcePoints, holder_modifier, next_holder};
use game_protocol::GameEvent;

/// gives each point to the player whose cards are alone on it,
/// tells the players who see the point
pub(crate) fn update_resource_points(
    map: Res<Map>,
    names: Res<Names>,
    mut points: ResMut<ResourcePoints>,
    deployed: Query<(&Position, &Owner)>,
    mut players: Query<&mut Player>,
    mut events: ResMut<PendingEvents>,
) {
    let mut present: HashMap<Hex, Vec<PlayerId>> = HashMap::new();
    for (position, owner) in &deployed {
        if map.resources.contains(&position.hex()) {
            let on_point = present.entry(position.hex()).or_default();
            if !on_point.contains(&owner.0) {
                on_point.push(owner.0);
            }
        }
    }
    let relations = Relations::new(players.iter().map(|player| &*player));

    for (hex, on_point) in present {
        let enemies = |a, b| relations.are_enemies(Some(a), Some(b));
        let Some(holder) = next_holder(points.owner(hex), &on_point, enemies) else {
            continue;
        };
        let previous = points.claim(hex, holder);
        for mut player in &mut players {
            if Some(player.id) == previous {
                player.stats.remove_modifier(&ModifierType::Resources(hex));
            }
            if player.id == holder {
                player.stats.add_modifier(holder_modifier(hex));
            }
        }
        let Some(name) = names.0.name_of(holder) else {
            continue;
        };
        for player in players
            .iter()
            .filter(|player| player.visible.contains(&hex))
        {
            events.0.push(OutgoingEvent {
                target: EventTarget::Player(player.id),
                event: GameEvent::ResourcePointTaken {
                    cell: hex,
                    owner: name.to_string(),
                },
            });
        }
    }
}
