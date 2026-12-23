//! the end of the game: time over, then the winners are announced

use bevy_ecs::prelude::*;

use std::time::Instant;

use game_protocol::GameEvent;

use super::clock::GameClock;
use super::combat::PlayersToEliminate;
use crate::constants::{GAME_DURATION, GAME_OVER_DELAY};
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::player::{Names, Player};

/// when the game ended (one team left or none), who won and if the winners were announced
#[derive(Resource, Debug, Default)]
pub struct GameOver {
    pub(crate) ended_at: Option<Instant>,
    /// names of the winners, fixed when the game ends (empty if everybody lost)
    pub(crate) winners: Vec<String>,
    pub(crate) announced: bool,
}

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

/// fixes the winners as soon as the game ends (at most one team still plays): the players of
/// the team left, nobody if all lost; sends them to everybody after GAME_OVER_DELAY
pub(crate) fn announce_game_over(
    clock: Res<GameClock>,
    players: Query<&Player>,
    names: Res<Names>,
    mut state: ResMut<GameOver>,
    mut events: ResMut<PendingEvents>,
) {
    if state.announced {
        return;
    }
    if let Some(ended_at) = state.ended_at {
        if clock.now >= ended_at + GAME_OVER_DELAY {
            events.0.push(OutgoingEvent {
                target: EventTarget::All,
                event: GameEvent::GameOver {
                    winners: state.winners.clone(),
                },
            });
            state.announced = true;
        }
        return;
    }

    let alive: Vec<&Player> = players.iter().filter(|player| !player.eliminated).collect();
    if alive.iter().any(|player| player.team != alive[0].team) {
        return;
    }
    state.ended_at = Some(clock.now);
    state.winners = match alive.first() {
        Some(survivor) => players
            .iter()
            .filter(|player| player.team == survivor.team)
            .filter_map(|player| names.0.name_of(player.id).map(str::to_string))
            .collect(),
        None => Vec::new(),
    };
}
