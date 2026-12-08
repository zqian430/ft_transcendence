//! all connected players are stored here, even the ones in a game

mod chat;
mod matchmaking;

use std::{
    collections::{HashMap, hash_map::Entry},
    sync::Arc,
};

use game_engine::CardDatabase;
use game_protocol::{ClientMsg, MatchmakingEvent, ServerMsg};
use tokio::{
    sync::{mpsc, oneshot},
    task::{JoinError, JoinSet},
};
use tracing::{error, info};

use crate::{
    client::ClientMsgSender,
    constants::GAME_CHANNEL_SIZE,
    game::{self, GameId, GameIdCounter, GameSender},
    lobby::matchmaking::{MatchInfo, Matchmaking},
};

pub type UserId = String;
type Players = HashMap<UserId, ClientMsgSender>;
type InGame = HashMap<UserId, GameId>;
type Games = HashMap<GameId, GameSender>;

// sent to the client when he connects
pub enum JoinResult {
    Refused,
    Accepted { game: Option<GameSender> },
}

/// commands sent to the lobby
pub enum InnerCommand {
    Connect {
        user: UserId,
        msg_sender: ClientMsgSender,
        join_result_sender: oneshot::Sender<JoinResult>,
    },
    Disconnect {
        user: UserId,
    },

    /// a message sent by a client (protocol commands)
    FromClient {
        from: UserId,
        msg: ClientMsg,
    },
}

/// state of the lobby, owned by its task
pub struct Lobby {
    msg_receiver: mpsc::Receiver<InnerCommand>,
    players: Players,
    matchmaking: Matchmaking,
    in_game: InGame,
    games: Games, // keeps the senders of every game in case a player reconnects
    game_ids: GameIdCounter,
    running_games: JoinSet<GameId>,
    cards: Arc<CardDatabase>,
}

impl Lobby {
    pub fn new(msg_receiver: mpsc::Receiver<InnerCommand>, cards: Arc<CardDatabase>) -> Self {
        Self {
            msg_receiver,
            players: Players::new(),
            matchmaking: Matchmaking::new(),
            in_game: InGame::new(),
            games: Games::new(),
            game_ids: GameIdCounter::new(),
            running_games: JoinSet::new(),
            cards,
        }
    }

    /// the lobby loop
    pub async fn run(mut self) {
        loop {
            tokio::select! {
                // a client sent a command
                cmd = self.msg_receiver.recv() => {
                    let Some(cmd) = cmd else { break };
                    self.on_command(cmd);
                }

                // a game task is finished
                Some(finished) = self.running_games.join_next() => self.on_game_finished(finished),
            }
        }
    }

    fn on_command(&mut self, cmd: InnerCommand) {
        match cmd {
            InnerCommand::Connect {
                user,
                msg_sender,
                join_result_sender,
            } => {
                let join_result = self.on_connect(user, msg_sender);
                let _ = join_result_sender.send(join_result);
            }
            InnerCommand::Disconnect { user } => self.on_disconnect(user),
            InnerCommand::FromClient { from, msg } => self.on_client_msg(from, msg),
        }
    }

    fn on_connect(&mut self, user: UserId, msg_sender: ClientMsgSender) -> JoinResult {
        match self.players.entry(user) {
            Entry::Vacant(entry) => {
                let game_id = self.in_game.get(entry.key());
                let game_msg_sender = game_id.and_then(|id| self.games.get(id)).cloned();
                match game_id {
                    Some(id) if game_msg_sender.is_some() => {
                        info!("player {} reconnected to game {id}", entry.key())
                    }
                    _ => info!("player {} connected", entry.key()),
                }
                entry.insert(msg_sender);
                JoinResult::Accepted {
                    game: game_msg_sender,
                }
            }
            Entry::Occupied(entry) => {
                info!(
                    "connection to user {} refused: player already connected",
                    entry.key()
                );
                JoinResult::Refused
            }
        }
    }

    fn on_disconnect(&mut self, user: UserId) {
        self.players.remove(&user);
        self.matchmaking.remove(&user);
        info!("player {user} disconnected");
    }

    fn on_client_msg(&mut self, from: UserId, msg: ClientMsg) {
        match msg {
            ClientMsg::Chat(msg) => chat::handle(&self.players, from, msg),
            ClientMsg::Matchmaking(msg) => {
                if let Some(match_info) =
                    self.matchmaking
                        .handle(&self.players, &self.in_game, from, msg)
                {
                    self.start_game(match_info);
                }
            }
            // game commands are sent directly to the game by the client task
            ClientMsg::Game(_) => {}
        }
    }

    fn on_game_finished(&mut self, finished: Result<GameId, JoinError>) {
        match finished {
            Ok(game_id) => {
                info!("game {game_id} ended");
                self.in_game.retain(|_, id| *id != game_id);
                self.games.remove(&game_id);
            }
            Err(err) => error!("a game crashed, its players are stuck in game: {err}"),
        }
    }

    fn start_game(&mut self, match_info: MatchInfo) {
        let game_id = self.game_ids.next_id();
        let (game_sender, game_receiver) = mpsc::channel(GAME_CHANNEL_SIZE);
        //flatten: [[a][b][c][d][e]] to [abcde]
        for user in match_info.teams.iter().flatten() {
            self.in_game.insert(user.clone(), game_id);
        }
        let [team_a, team_b] = &match_info.teams;
        self.notify_match_found(team_a, team_b, &game_sender);
        self.notify_match_found(team_b, team_a, &game_sender);

        let player_senders: HashMap<UserId, ClientMsgSender> = match_info
            .teams
            .iter()
            .flatten()
            .filter_map(|user| {
                self.players
                    .get(user)
                    .map(|sender| (user.clone(), sender.clone()))
            })
            .collect();

        self.running_games.spawn(game::run(
            game_id,
            match_info.team_mode,
            match_info.teams,
            player_senders,
            game_receiver,
            Arc::clone(&self.cards),
        ));
        self.games.insert(game_id, game_sender);
    }

    /// sends MatchFound and the game sender to every player of the team
    fn notify_match_found(&self, team: &[UserId], opponents: &[UserId], game: &GameSender) {
        for user in team {
            let Some(msg_sender) = self.players.get(user) else {
                continue;
            };
            let teammates = team.iter().filter(|u| *u != user).cloned().collect();
            let match_found = ServerMsg::Matchmaking(MatchmakingEvent::MatchFound {
                teammates,
                opponents: opponents.to_vec(),
            });
            msg_sender.send_game_started(game.clone(), match_found);
        }
    }
}
