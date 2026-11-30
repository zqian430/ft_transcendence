//! runs the game using the engine

mod id_counter;

use std::fmt;

use game_engine::Engine;
use game_protocol::TeamMode;
use tokio::{
    sync::mpsc,
    time::{MissedTickBehavior, interval, sleep},
};
use tracing::info;

use crate::{
    constants::{GAME_TEMP_DURATION, GAME_TICK},
    lobby::UserId,
};

pub use game_engine::GameCommand;
pub use id_counter::GameIdCounter;

/// given to each player's client when the game starts
pub type GameSender = mpsc::Sender<GameCommand>;

/// only used within the server, postgre sql will generate a global id when the game finishes
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct GameId(u64);

impl fmt::Display for GameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// runs a game
pub async fn run(
    id: GameId,
    team_mode: TeamMode,
    teams: [Vec<UserId>; 2],
    mut commands: mpsc::Receiver<GameCommand>,
) -> GameId {
    info!(
        "game {id} started in {team_mode:?}: {:?} vs {:?}",
        teams[0], teams[1]
    );

    let mut engine = Engine::new();

    let mut tick = interval(GAME_TICK);
    // skip missed ticks if the server is slow
    tick.set_missed_tick_behavior(MissedTickBehavior::Skip);

    // temporary
    let game_over = sleep(GAME_TEMP_DURATION);
    tokio::pin!(game_over);

    loop {
        tokio::select! {
            _ = tick.tick() => engine.tick(),

            // a player sent a command
            Some(cmd) = commands.recv() => engine.push_command(cmd),

            _ = &mut game_over => break,
        }
    }
    id
}
