//! end of the timed card upgrades

use bevy_ecs::prelude::*;
use game_protocol::GameEvent;

use super::clock::GameClock;
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::player::Player;

/// ends the card upgrades whose time is over, and sends the new stats of the card
pub(crate) fn finish_card_upgrade(
    clock: Res<GameClock>,
    mut events: ResMut<PendingEvents>,
    mut query: Query<&mut Player>,
) {
    for mut player in &mut query {
        let finished = player
            .deck
            .upgrade_in_progress
            .as_ref()
            .is_some_and(|(_, ends_at)| clock.now >= *ends_at);
        if !finished {
            continue;
        }
        let Some((card, _)) = player.deck.upgrade_in_progress.take() else {
            continue;
        };

        let level = player.deck.level_up_card(&card);
        let Some(boosted) = player.deck.boosted_card(&card) else {
            continue;
        };
        events.0.push(OutgoingEvent {
            target: EventTarget::Player(player.id),
            event: GameEvent::CardUpgraded {
                card,
                level,
                card_info: boosted.card_type,
            },
        });
    }
}
