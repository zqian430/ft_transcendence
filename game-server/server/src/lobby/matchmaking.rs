use std::collections::{HashMap, VecDeque};

use game_protocol::{MatchmakingEvent, MatchmakingMsg, ServerMsg, TeamMode};
use tracing::info;

use crate::lobby::{InGame, Players, UserId};

/// number of players in each team
fn team_size(team_mode: TeamMode) -> usize {
    match team_mode {
        TeamMode::Solo => 1,
        TeamMode::Duo => 2,
    }
}

/// maximum number of players in a game
pub const MAX_PLAYERS: usize = 6;

/// returned to the lobby when enough players were found to start a game
pub struct MatchInfo {
    pub team_mode: TeamMode,
    pub teams: Vec<Vec<UserId>>,
}

#[derive(Default)]
pub struct Matchmaking {
    /// one queue per (team mode, number of teams)
    queues: HashMap<(TeamMode, u8), VecDeque<UserId>>,
}

impl Matchmaking {
    pub fn new() -> Self {
        Self::default()
    }

    /// handles a matchmaking command from a client
    pub fn handle(
        &mut self,
        players: &Players,
        in_game: &InGame,
        from: UserId,
        msg: MatchmakingMsg,
    ) -> Option<MatchInfo> {
        let msg_sender = players.get(&from)?;

        match msg {
            MatchmakingMsg::JoinQueue {
                team_mode,
                nb_teams,
            } => {
                if let Some(game_id) = in_game.get(&from) {
                    msg_sender.send_error(format!("already in game {game_id}"));
                    return None;
                }
                if self.is_in_queue(&from) {
                    msg_sender.send_error("already in queue");
                    return None;
                }
                let nb_players = team_size(team_mode) * nb_teams as usize;
                if nb_teams < 2 || nb_players > MAX_PLAYERS {
                    msg_sender.send_error(format!(
                        "invalid number of teams: {nb_teams} (max {MAX_PLAYERS} players)"
                    ));
                    return None;
                }
                info!("player {from} joined the {team_mode:?} x{nb_teams} queue");
                self.queue_mut(team_mode, nb_teams).push_back(from);
                msg_sender.send(ServerMsg::Matchmaking(MatchmakingEvent::Joined {}));
                self.get_match(team_mode, nb_teams)
            }
            MatchmakingMsg::LeaveQueue {} => {
                if self.remove(&from) {
                    info!("player {from} left the queue");
                    msg_sender.send(ServerMsg::Matchmaking(MatchmakingEvent::Left {}));
                } else {
                    msg_sender.send_error("not in queue");
                }
                None
            }
        }
    }

    ///removes the user from all queues, returns whether the user was removed
    pub fn remove(&mut self, to_remove: &UserId) -> bool {
        let mut removed = false;
        for queue in self.queues.values_mut() {
            let before = queue.len();
            queue.retain(|user| user != to_remove);
            removed |= queue.len() != before;
        }
        removed
    }

    pub fn is_in_queue(&self, user: &UserId) -> bool {
        self.queues.values().any(|queue| queue.contains(user))
    }

    fn queue_mut(&mut self, team_mode: TeamMode, nb_teams: u8) -> &mut VecDeque<UserId> {
        self.queues.entry((team_mode, nb_teams)).or_default()
    }

    /// takes the first players of the queue if there are enough to fill every team
    fn get_match(&mut self, team_mode: TeamMode, nb_teams: u8) -> Option<MatchInfo> {
        let team_size = team_size(team_mode);
        let queue = self.queue_mut(team_mode, nb_teams);

        if queue.len() < team_size * nb_teams as usize {
            return None;
        }
        let teams: Vec<Vec<UserId>> = (0..nb_teams)
            .map(|_| queue.drain(..team_size).collect())
            .collect();
        info!("match found between teams: {teams:?}");

        Some(MatchInfo { team_mode, teams })
    }
}
