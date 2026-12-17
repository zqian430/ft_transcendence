//! carbs regeneration

use std::time::Instant;

use bevy_ecs::prelude::*;

use super::clock::{Every, GameClock};
use crate::constants::{CARBS_BOOST_COEFF, CARBS_REGEN_AMOUNT, CARBS_REGEN_INTERVAL};
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::player::Player;

/// rhythm of the carbs regeneration
#[derive(Resource)]
pub struct CarbsRegen(pub Every);

/// end of the current carbs boost, if any
#[derive(Resource, Default)]
pub struct CarbsBoostEnd(pub Option<Instant>);

/// removes the temporary stat modifiers that are over
pub(crate) fn remove_expired_modifiers(clock: Res<GameClock>, mut query: Query<&mut Player>) {
    for mut player in &mut query {
        player.stats.remove_expired(clock.now);
    }
}

/// gives carbs to every player every CARBS_REGEN_INTERVAL
pub(crate) fn regen_carbs(
    clock: Res<GameClock>,
    mut regen: ResMut<CarbsRegen>,
    boost_end: Res<CarbsBoostEnd>,
    mut events: ResMut<PendingEvents>,
    mut query: Query<&mut Player>,
) {
    // Faster regen during a carbs boost
    let boosted = boost_end.0.is_some_and(|end| clock.now < end);
    regen.0.interval = if boosted {
        CARBS_REGEN_INTERVAL.div_f64(CARBS_BOOST_COEFF)
    } else {
        CARBS_REGEN_INTERVAL
    };

    for _ in 0..regen.0.elapsed_count(clock.now) {
        for mut player in &mut query {
            // rounded up when the multiplier gives a non integer amount
            let base_amount = CARBS_REGEN_AMOUNT + player.stats.carbs_flat_bonus();
            let amount = (base_amount as f32 * player.stats.carbs_multiplier()).ceil() as u32;
            let max_carbs = player.max_carbs();
            let carbs_before = player.carbs;
            player.carbs = player.carbs.saturating_add(amount).min(max_carbs);

            // nothing sent at max carbs, or before the element is chosen
            if player.carbs != carbs_before && player.element.is_some() {
                events.0.push(OutgoingEvent {
                    target: EventTarget::Player(player.id),
                    event: player.carbs_changed_event(),
                });
            }
        }
    }
}
