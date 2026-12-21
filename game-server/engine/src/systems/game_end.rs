//! the end of the game when the time is over

use bevy_ecs::prelude::*;

use super::clock::GameClock;
use super::combat::PlayersToEliminate;
use crate::constants::GAME_DURATION;
use crate::player::Player;

/// once GAME_DURATION is over, every player still playing loses unless only one team is left
/// (that team won), the players are then eliminated like the others
pub(crate) fn end_game_on_timeout(
    clock: Res<GameClock>,
    players: Query<&Player>,
    mut to_eliminate: ResMut<PlayersToEliminate>,
) {
    if clock.elapsed() < GAME_DURATION {
        return;
    }
    let alive: Vec<&Player> = players.iter().filter(|player| !player.eliminated).collect();
    let has_winner = alive.iter().all(|player| player.team == alive[0].team);
    if has_winner {
        return;
    }
    to_eliminate
        .0
        .extend(alive.iter().map(|player| (player.id, None)));
}
