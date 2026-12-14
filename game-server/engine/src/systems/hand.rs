//! periodic new hand

use bevy_ecs::prelude::*;
use game_protocol::GameEvent;

use super::clock::{Every, GameClock};
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::player::Player;

/// rhythm of the hand refresh
#[derive(Resource)]
pub struct HandRefresh(pub Every);

/// gives a new hand to every player every HAND_REGEN_INTERVAL
pub(crate) fn refresh_hand(
    clock: Res<GameClock>,
    mut refresh: ResMut<HandRefresh>,
    mut events: ResMut<PendingEvents>,
    mut query: Query<&mut Player>,
) {
    for _ in 0..refresh.0.elapsed_count(clock.now) {
        for mut player in &mut query {
            player.deck.refresh();

            // Notify player
            let target = EventTarget::Player(player.id);
            let event = GameEvent::NewHand { player: player.name.clone(), cards: player.deck.get_hand_names() };

            events.0.push(OutgoingEvent { target, event });
        }
    }
}
