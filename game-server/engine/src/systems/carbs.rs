//! carbs regeneration

use std::time::Instant;

use bevy_ecs::prelude::*;

use super::clock::{Every, GameClock};
use crate::constants::{CARBS_BOOST_COEFF, CARBS_REGEN_AMOUNT, CARBS_REGEN_INTERVAL};
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::player::Player;
use crate::resource_points::{ResourcePoints, production_multiplier};
use game_protocol::GameEvent;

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

/// gives carbs to every player every CARBS_REGEN_INTERVAL (`production`),
/// tells him when his production per second changes
pub(crate) fn regen_carbs(
    clock: Res<GameClock>,
    mut regen: ResMut<CarbsRegen>,
    boost_end: Res<CarbsBoostEnd>,
    points: Res<ResourcePoints>,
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

    let interval = regen.0.interval.as_secs_f32();
    for mut player in &mut query {
        let per_sec = production(&player, &points) / interval;
        if player.carbs_per_sec != per_sec {
            player.carbs_per_sec = per_sec;
            if player.element.is_some() {
                events.0.push(OutgoingEvent {
                    target: EventTarget::Player(player.id),
                    event: GameEvent::CarbsProduction {
                        carbs_per_sec: per_sec,
                    },
                });
            }
        }
    }

    for _ in 0..regen.0.elapsed_count(clock.now) {
        for mut player in &mut query {
            let amount = production(&player, &points);
            let max_carbs = player.max_carbs();
            let shown_before = player.convert_carbs_for_client();
            player.carbs = (player.carbs + amount).min(max_carbs);

            // nothing sent if the value shown to the client did not change (ex: at max carbs),
            // or before the element is chosen
            if player.convert_carbs_for_client() != shown_before && player.element.is_some() {
                events.0.push(OutgoingEvent {
                    target: EventTarget::Player(player.id),
                    event: player.carbs_changed_event(),
                });
            }
        }
    }
}

/// carbs a player gains at each regeneration: (CARBS_REGEN_AMOUNT + flat bonus) * his multipliers
fn production(player: &Player, points: &ResourcePoints) -> f32 {
    let base_amount = CARBS_REGEN_AMOUNT + player.stats.carbs_flat_bonus();
    let multiplier =
        player.stats.carbs_multiplier() * production_multiplier(points.held_by(player.id));
    base_amount * multiplier
}
