//! all connected players are stored here, even the ones in a game

mod chat;
mod deck;
mod matchmaking;

use std::{
    collections::{HashMap, HashSet, hash_map::Entry},
    fmt,
    hash::{Hash, Hasher},
    sync::Arc,
};

use game_engine::{CardDatabase, constants::HAND_SIZE};
use game_protocol::{ClientMsg, MatchmakingEvent, MatchmakingMsg, PassiveTree, ServerMsg};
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

/// a player: recognized by the id of his account only, his name can change
#[derive(Debug, Clone)]
pub struct UserId {
    pub account_id: i64,
    pub name: String,
}

impl PartialEq for UserId {
    fn eq(&self, other: &Self) -> bool {
        self.account_id == other.account_id
    }
}

impl Eq for UserId {}

impl Hash for UserId {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.account_id.hash(state);
    }
}

impl fmt::Display for UserId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (account {})", self.name, self.account_id)
    }
}

type Players = HashMap<UserId, ClientMsgSender>;
type InGame = HashMap<UserId, GameId>;
type Games = HashMap<GameId, GameSender>;
type Decks = HashMap<UserId, Vec<String>>;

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
    /// an eliminated player left his game, he can queue again
    LeftGame {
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
    passive_tree: Arc<PassiveTree>,
    decks: Decks,
}

impl Lobby {
    pub fn new(
        msg_receiver: mpsc::Receiver<InnerCommand>,
        cards: Arc<CardDatabase>,
        passive_tree: Arc<PassiveTree>,
    ) -> Self {
        Self {
            msg_receiver,
            players: Players::new(),
            matchmaking: Matchmaking::new(),
            in_game: InGame::new(),
            games: Games::new(),
            game_ids: GameIdCounter::new(),
            running_games: JoinSet::new(),
            cards,
            passive_tree,
            decks: Decks::new(),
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
            InnerCommand::LeftGame { user } => {
                self.in_game.remove(&user);
                info!("player {user} left his game");
            }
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
            ClientMsg::Deck(cmd) => {
                if self.matchmaking.is_in_queue(&from) || self.in_game.contains_key(&from) {
                    if let Some(sender) = self.players.get(&from) {
                        sender.send_error("can't edit deck while in queue or in game");
                    }
                    return;
                }

                deck::handle(&self.players, &mut self.decks, &self.cards, from, cmd)
            }
            ClientMsg::Chat(msg) => chat::handle(&self.players, &self.in_game, from, msg),
            ClientMsg::Matchmaking(msg) => {
                if matches!(msg, MatchmakingMsg::JoinQueue { .. }) && !self.has_valid_deck(&from) {
                    if let Some(sender) = self.players.get(&from) {
                        sender.send_error(format!("deck must contain {} cards", 2 * HAND_SIZE));
                    }
                    return;
                }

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

    fn start_game(&mut self, mut match_info: MatchInfo) {
        // two players have the same name if one changed it since he connected
        let mut names = HashSet::new();
        for user in match_info.teams.iter_mut().flatten() {
            while !names.insert(user.name.clone()) {
                user.name.push_str("(2)");
            }
        }

        let game_id = self.game_ids.next_id();
        let (game_sender, game_receiver) = mpsc::channel(GAME_CHANNEL_SIZE);
        //flatten: [[a][b][c][d][e]] to [abcde]
        for user in match_info.teams.iter().flatten() {
            self.in_game.insert(user.clone(), game_id);
        }
        for (i, team) in match_info.teams.iter().enumerate() {
            let opponents: Vec<String> = match_info
                .teams
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != i)
                .flat_map(|(_, other)| other.iter().map(|user| user.name.clone()))
                .collect();
            self.notify_match_found(team, &opponents, &game_sender);
        }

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

        // each game gets its own copy of the decks, by name for the engine
        let decks: HashMap<String, Vec<String>> = match_info
            .teams
            .iter()
            .flatten()
            .filter_map(|user| {
                self.decks
                    .get(user)
                    .map(|deck| (user.name.clone(), deck.clone()))
            })
            .collect();

        self.running_games.spawn(game::run(
            game_id,
            match_info.team_mode,
            match_info.teams,
            player_senders,
            decks,
            game_receiver,
            Arc::clone(&self.cards),
            Arc::clone(&self.passive_tree),
        ));
        self.games.insert(game_id, game_sender);
    }

    /// sends MatchFound and the game sender to every player of the team
    fn notify_match_found(&self, team: &[UserId], opponents: &[String], game: &GameSender) {
        for user in team {
            let Some(msg_sender) = self.players.get(user) else {
                continue;
            };
            let teammates = team
                .iter()
                .filter(|u| *u != user)
                .map(|u| u.name.clone())
                .collect();
            let match_found = ServerMsg::Matchmaking(MatchmakingEvent::MatchFound {
                teammates,
                opponents: opponents.to_vec(),
            });
            msg_sender.send_game_started(game.clone(), match_found);
        }
    }

    fn has_valid_deck(&self, user: &UserId) -> bool {
        self.decks
            .get(user)
            .is_some_and(|deck| deck.len() == 2 * HAND_SIZE)
    }
}
