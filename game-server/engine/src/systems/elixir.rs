//! elixir regeneration

use std::time::Instant;

use bevy_ecs::prelude::*;

use super::clock::{Every, GameClock};
use crate::constants::{ELIXIR_BOOST_COEFF, ELIXIR_REGEN_AMOUNT, ELIXIR_REGEN_INTERVAL};
use crate::player::Player;

/// rhythm of the elixir regeneration
#[derive(Resource)]
pub struct ElixirRegen(pub Every);

/// end of the current elixir boost, if any
#[derive(Resource, Default)]
pub struct ElixirBoostEnd(pub Option<Instant>);

/// removes the temporary stat modifiers that are over
pub(crate) fn remove_expired_modifiers(clock: Res<GameClock>, mut query: Query<&mut Player>) {
    for mut player in &mut query {
        player.stats.remove_expired(clock.now);
    }
}

/// gives elixir to every player every ELIXIR_REGEN_INTERVAL (faster during an elixir boost),
/// amount = (ELIXIR_REGEN_AMOUNT + player flat bonus) * player multiplier, up to the player max elixir
pub(crate) fn regen_elixir(
    clock: Res<GameClock>,
    mut regen: ResMut<ElixirRegen>,
    boost_end: Res<ElixirBoostEnd>,
    mut query: Query<&mut Player>,
) {
    // Faster regen during an elixir boost
    let boosted = boost_end.0.is_some_and(|end| clock.now < end);
    regen.0.interval = if boosted {
        ELIXIR_REGEN_INTERVAL.div_f64(ELIXIR_BOOST_COEFF)
    } else {
        ELIXIR_REGEN_INTERVAL
    };

    for _ in 0..regen.0.elapsed_count(clock.now) {
        for mut player in &mut query {
            // rounded up when the multiplier gives a non integer amount
            let base_amount = ELIXIR_REGEN_AMOUNT + player.stats.elixir_flat_bonus();
            let amount = (base_amount as f32 * player.stats.elixir_multiplier()).ceil() as u32;
            let max_elixir = player.max_elixir();
            player.elixir = player
                .elixir
                .saturating_add(amount)
                .min(max_elixir);
        }
    }
}
