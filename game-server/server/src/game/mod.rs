//! runs the game using the engine

mod id_counter;

use std::{collections::HashMap, fmt, sync::Arc};

use game_engine::{CardDatabase, Engine, EventTarget, GameCommand, OutgoingEvent, PlayerId};
use game_protocol::{GameEvent, GameMsg, PassiveTree, ServerMsg, TeamMode};
use tokio::{
    sync::mpsc,
    time::{MissedTickBehavior, interval},
};
use tracing::{info, warn};

use crate::{client::ClientMsgSender, constants::GAME_TICK, lobby::UserId};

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
    decks: HashMap<String, Vec<String>>,
    mut inputs: mpsc::Receiver<GameInput>,
    cards: Arc<CardDatabase>,
    passive_tree: Arc<PassiveTree>,
) -> GameId {
    info!("game {id} started in {team_mode:?}: {teams:?}");

    let team_names: Vec<Vec<String>> = teams
        .iter()
        .map(|team| team.iter().map(|user| user.name.clone()).collect())
        .collect();
    let mut engine = match Engine::new(&team_names, &decks, cards, passive_tree) {
        Ok(engine) => engine,
        Err(err) => {
            warn!("game {id} could not start: {err}");
            // the lobby frees the players in on_game_finished
            return id;
        }
    };
    // the engine gives the ids in the same order
    let players: HashMap<UserId, PlayerId> = teams
        .into_iter()
        .flatten()
        .zip((0..).map(PlayerId))
        .collect();
    let mut player_senders: HashMap<PlayerId, ClientMsgSender> = user_senders
        .into_iter()
        .filter_map(|(user, sender)| players.get(&user).map(|&player| (player, sender)))
        .collect();

    let mut tick = interval(GAME_TICK);
    // skip missed ticks if the server is slow
    tick.set_missed_tick_behavior(MissedTickBehavior::Skip);

    loop {
        tokio::select! {
            _ = tick.tick() => {
                let events = engine.tick();
                dispatch_events(&engine, &player_senders, events);
                // the winners were just sent to everybody
                if engine.is_over() {
                    break;
                }
            }

            // a player sent a message
            Some(input) = inputs.recv() => {
                handle_input(id, input, &players, &mut player_senders, &mut engine)
            }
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
    players: &HashMap<UserId, PlayerId>,
    player_senders: &mut HashMap<PlayerId, ClientMsgSender>,
    engine: &mut Engine,
) {
    let user = match &input {
        GameInput::FromClient { from, .. } => from,
        GameInput::Reconnected { user, .. } | GameInput::Disconnected { user } => user,
    };
    let Some(&player) = players.get(user) else {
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
    engine: &Engine,
    player_senders: &HashMap<PlayerId, ClientMsgSender>,
    events: Vec<OutgoingEvent>,
) {
    for out in events {
        match out.target {
            EventTarget::All => {
                for (player, sender) in player_senders {
                    if matches!(out.event, GameEvent::PlayerEliminated { .. })
                        && engine.is_eliminated(*player)
                    {
                        sender.send_eliminated();
                    }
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
