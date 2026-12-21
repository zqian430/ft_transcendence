//! runs the game using the engine

mod id_counter;

use std::{collections::HashMap, fmt, sync::Arc};

use game_engine::{
    CardDatabase, Engine, EventTarget, GameCommand, OutgoingEvent, PlayerId, PlayerNames,
};
use game_protocol::{GameEvent, GameMsg, PassiveTree, ServerMsg, TeamMode};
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

/// sent by a client task to its game
pub enum GameInput {
    // similar to the lobby FromClient command
    FromClient {
        from: UserId,
        msg: GameMsg,
    },
    Reconnected {
        user: UserId,
        msg_sender: ClientMsgSender,
    },
    Disconnected {
        user: UserId,
    },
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
    teams: Vec<Vec<UserId>>,
    user_senders: HashMap<UserId, ClientMsgSender>,
    decks: HashMap<UserId, Vec<String>>,
    mut inputs: mpsc::Receiver<GameInput>,
    cards: Arc<CardDatabase>,
    passive_tree: Arc<PassiveTree>,
) -> GameId {
    info!("game {id} started in {team_mode:?}: {teams:?}");

    let mut engine = match Engine::new(&teams, &decks, cards, passive_tree) {
        Ok(engine) => engine,
        Err(err) => {
            warn!("game {id} could not start: {err}");
            // the lobby frees the players in on_game_finished
            return id;
        }
    };
    let names = engine.player_names();
    let mut player_senders: HashMap<PlayerId, ClientMsgSender> = user_senders
        .into_iter()
        .filter_map(|(user, sender)| names.id_of(&user).map(|player| (player, sender)))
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

            // a player sent a message
            Some(input) = inputs.recv() => {
                handle_input(id, input, &names, &mut player_senders, &mut engine)
            }

            _ = &mut game_over => break,
        }
    }
    id
}

fn send_snapshot(engine: &Engine, player: PlayerId, sender: &ClientMsgSender) {
    if let Some(snapshot) = engine.get_snapshot(player) {
        sender.send(ServerMsg::Game(snapshot));
    }
}

fn handle_input(
    id: GameId,
    input: GameInput,
    names: &PlayerNames,
    player_senders: &mut HashMap<PlayerId, ClientMsgSender>,
    engine: &mut Engine,
) {
    let user = match &input {
        GameInput::FromClient { from, .. } => from,
        GameInput::Reconnected { user, .. } | GameInput::Disconnected { user } => user,
    };
    let Some(player) = names.id_of(user) else {
        warn!("game {id}: input from {user} who is not a player");
        return;
    };
    match input {
        GameInput::FromClient { msg, .. } => engine.push_command(GameCommand { player, msg }),
        GameInput::Reconnected { user, msg_sender } => {
            info!("game {id}: player {user} reconnected");
            send_snapshot(engine, player, &msg_sender);
            if engine.is_eliminated(player) {
                msg_sender.send_eliminated();
            }
            player_senders.insert(player, msg_sender);
        }
        GameInput::Disconnected { user } => {
            info!("game {id}: player {user} disconnected");
            player_senders.remove(&player);
        }
    }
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
                    if matches!(out.event, GameEvent::Eliminated) {
                        sender.send_eliminated();
                    }
                    sender.send(ServerMsg::Game(out.event));
                }
            }
        }
    }
}
