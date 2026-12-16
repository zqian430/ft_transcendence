//! end of the timed passive upgrades

use bevy_ecs::prelude::*;
use game_protocol::GameEvent;

use super::clock::GameClock;
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::passives::{Passives, find_passive, passive_modifier};
use crate::player::Player;

/// ends the passive upgrades whose time is over and applies their bonus
pub(crate) fn finish_passive_upgrade(
    clock: Res<GameClock>,
    passives: Res<Passives>,
    mut events: ResMut<PendingEvents>,
    mut query: Query<&mut Player>,
) {
    for mut player in &mut query {
        let finished = player
            .passives
            .in_progress
            .as_ref()
            .is_some_and(|(_, ends_at)| clock.now >= *ends_at);
        if !finished {
            continue;
        }
        let Some((node_name, _)) = player.passives.in_progress.take() else {
            continue;
        };
        let Some((node, _)) = find_passive(&passives.0, &node_name) else {
            continue;
        };

        player.stats.add_modifier(passive_modifier(node));
        player.passives.completed.push(node_name.clone());
        events.0.push(OutgoingEvent {
            target: EventTarget::Player(player.id),
            event: GameEvent::PassiveUpgradeFinished { node: node_name },
        });
    }
}
