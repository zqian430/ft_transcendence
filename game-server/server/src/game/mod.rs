//! runs the game using the engine

mod id_counter;

use std::{collections::HashMap, fmt, sync::Arc};

use game_engine::{CardDatabase, Engine, GameCommand, PlayerId, EventTarget, OutgoingEvent};
use game_protocol::{GameMsg, ServerMsg, TeamMode};
use tokio::{
    sync::mpsc,
    time::{MissedTickBehavior, interval, sleep},
};
use tracing::{info, warn};

use crate::{
    client::ClientMsgSender,
    constants::{GAME_TEMP_DURATION, GAME_TICK},
    lobby::UserId,
};

pub use id_counter::GameIdCounter;

/// a game command sent by a client to its game
#[derive(Debug)]
pub struct GameInput {
    pub from: UserId,
    pub msg: GameMsg,
}

pub type GameSender = mpsc::Sender<GameInput>;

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
    user_senders: HashMap<UserId, ClientMsgSender>,
    mut inputs: mpsc::Receiver<GameInput>,
    cards: Arc<CardDatabase>,
) -> GameId {
    info!(
        "game {id} started in {team_mode:?}: {:?} vs {:?}",
        teams[0], teams[1]
    );

    let (player_ids, player_teams_as_player_ids) = get_player_ids_from_match(&teams);
    let mut engine = Engine::new(&player_teams_as_player_ids, cards);
    let player_senders: HashMap<PlayerId, ClientMsgSender> = player_ids
        .iter()
        .filter_map(|(user, &pid)| user_senders.get(user).map(|s| (pid, s.clone())))
        .collect();

    let mut tick = interval(GAME_TICK);
    // skip missed ticks if the server is slow
    tick.set_missed_tick_behavior(MissedTickBehavior::Skip);

    // temporary
    let game_over = sleep(GAME_TEMP_DURATION);
    tokio::pin!(game_over);

    loop {
        tokio::select! {
            _ = tick.tick() => dispatch_events(&player_senders, engine.tick()),

            // a player sent a command
            Some(input) = inputs.recv() => match player_ids.get(&input.from) {
                Some(&player) => engine.push_command(GameCommand { player, msg: input.msg }),
                None => warn!("game {id}: command from {} who is not a player", input.from),
            },

            _ = &mut game_over => break,
        }
    }
    id
}

fn dispatch_events(
    player_senders: &HashMap<PlayerId, ClientMsgSender>,
    events: Vec<OutgoingEvent>,
) {
    for out in events {
        match out.target {
            EventTarget::All => {
                for sender in player_senders.values() {
                    sender.send(ServerMsg::Game(out.event.clone()));
                }
            }
            EventTarget::Player(pid) => {
                if let Some(sender) = player_senders.get(&pid) {
                    sender.send(ServerMsg::Game(out.event));
                }
            }
        }
    }
}

fn get_player_ids_from_match(
    teams: &[Vec<UserId>; 2],
) -> (HashMap<UserId, PlayerId>, [Vec<PlayerId>; 2]) {
    let mut cur_player_id: u8 = 0;
    let mut player_ids = HashMap::new();
    let mut teams_as_ids: [Vec<PlayerId>; 2] = Default::default();
    for (team, users) in teams.iter().enumerate() {
        for user in users {
            let id = PlayerId(cur_player_id);
            player_ids.insert(user.clone(), id);
            teams_as_ids[team].push(id);
            cur_player_id += 1;
        }
    }
    (player_ids, teams_as_ids)
}
