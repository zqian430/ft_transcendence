//! the other players of the match, as last sent by game-server.
//! In 2v2v2, game-server does not say which opponents play together

use bevy::prelude::*;
use game_protocol::{GameEvent, GameMsg, MatchmakingEvent, PlayerState, ServerMsg};

use crate::game_state::FrameSet;
use crate::network::FromServer;
use crate::units::models::Side;

/// replaced when a match starts: it stays as it is between two matches
#[derive(Resource, Default)]
pub struct OtherPlayers {
    pub teammates: Vec<PlayerState>,
    pub opponents: Vec<PlayerState>,
    /// names of the opponents in an alliance with the player
    allies: Vec<String>,
    /// names of the opponents who wait for the player's answer
    invitations: Vec<String>,
    /// names of the opponents the player waits for
    asked: Vec<String>,
}

/// where the player and an opponent are with an alliance
#[derive(Debug, PartialEq)]
pub enum Alliance {
    None,
    Asked,
    Invited,
    Allied,
}

impl OtherPlayers {
    pub fn contains(&self, name: &str) -> bool {
        self.is_opponent(name) || has(&self.teammates, name)
    }

    pub fn is_opponent(&self, name: &str) -> bool {
        has(&self.opponents, name)
    }

    /// true for what belongs to a teammate, or to an opponent in an alliance with the player
    pub fn is_ally(&self, side: Side, owner: Option<&String>) -> bool {
        side == Side::Teammate || owner.is_some_and(|owner| self.allies.contains(owner))
    }

    /// which team a player belongs to, None for what belongs to nobody
    pub fn side_of(&self, owner: Option<&str>) -> Side {
        match owner {
            None => Side::Neutral,
            Some(name) if self.is_opponent(name) => Side::Opponent,
            Some(name) if has(&self.teammates, name) => Side::Teammate,
            // the server never sends the player their own name:
            // whoever is not another player is the player
            Some(_) => Side::Mine,
        }
    }

    pub fn alliance_with(&self, name: &str) -> Alliance {
        let is_in = |names: &[String]| names.iter().any(|other| other == name);
        if is_in(&self.allies) {
            Alliance::Allied
        } else if is_in(&self.invitations) {
            Alliance::Invited
        } else if is_in(&self.asked) {
            Alliance::Asked
        } else {
            Alliance::None
        }
    }

    /// alliances are for the free-for-all, and the player must keep an enemy (rule of game-server)
    pub fn can_ask(&self, name: &str) -> bool {
        self.teammates.is_empty()
            && self.opponents.iter().any(|other| {
                other.name != name && !other.eliminated && !self.allies.contains(&other.name)
            })
    }

    /// what the player's own order changes: game-server only tells the other player
    pub fn apply_order(&mut self, order: &GameMsg) {
        match order {
            GameMsg::RequestAlliance { to_player } => self.asked.push(to_player.clone()),
            GameMsg::AcceptAlliance { from_player } => self.set_ally(from_player),
            GameMsg::RejectAlliance { from_player: name } | GameMsg::BreakAlliance { with_player: name } => {
                self.forget_alliance(name);
            }
            _ => {}
        }
    }

    fn set_ally(&mut self, name: &str) {
        self.forget_alliance(name);
        self.allies.push(name.to_string());
    }

    /// no alliance with this player, and no request either
    fn forget_alliance(&mut self, name: &str) {
        for names in [&mut self.allies, &mut self.invitations, &mut self.asked] {
            names.retain(|other| other != name);
        }
    }

    fn find(&mut self, name: &str) -> Option<&mut PlayerState> {
        self.teammates.iter_mut().chain(&mut self.opponents).find(|player| player.name == name)
    }
}

fn has(team: &[PlayerState], name: &str) -> bool {
    team.iter().any(|player| player.name == name)
}

/// a player of whom only the name is known
fn unknown(name: &str) -> PlayerState {
    PlayerState { name: name.to_string(), element: None, eliminated: false }
}

/// keeps the players the same as what the server says. Runs before what needs to know who is who
pub fn receive_players(mut messages: MessageReader<FromServer>, mut players: ResMut<OtherPlayers>) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Matchmaking(MatchmakingEvent::MatchFound { teammates, opponents }) => {
                players.teammates = teammates.iter().map(|name| unknown(name)).collect();
                players.opponents = opponents.iter().map(|name| unknown(name)).collect();
                players.allies.clear();
                players.invitations.clear();
                players.asked.clear();
            }
            // at the start, and after a reload of the page
            ServerMsg::Game(GameEvent::Snapshot {
                teammates, opponents, alliances, invitations, ..
            }) => {
                players.teammates = teammates.clone();
                players.opponents = opponents.clone();
                players.allies = alliances.clone();
                players.invitations = invitations.clone();
                // not in the snapshot: the player can ask again
                players.asked.clear();
            }
            // both are also sent for the player, who is not in the list
            ServerMsg::Game(GameEvent::ElementChosen { player, element }) => {
                if let Some(player) = players.find(player) {
                    player.element = Some(*element);
                }
            }
            ServerMsg::Game(GameEvent::PlayerEliminated { player }) => {
                if let Some(player) = players.find(player) {
                    player.eliminated = true;
                }
            }
            ServerMsg::Game(GameEvent::AllianceRequest { from }) => {
                players.invitations.push(from.clone());
            }
            ServerMsg::Game(GameEvent::AllianceAccepted { with }) => players.set_ally(with),
            ServerMsg::Game(
                GameEvent::AllianceRejected { with: name }
                | GameEvent::AllianceBroke { from: name }
                | GameEvent::AllianceCancelled { with: name, .. },
            ) => {
                players.forget_alliance(name);
            }
            // one of the two is the player, who is in none of the lists
            ServerMsg::Game(GameEvent::InvitationCancelled { from, to, .. }) => {
                players.forget_alliance(from);
                players.forget_alliance(to);
            }
            // a refused request: the other player would have no enemy left, only game-server knows it
            ServerMsg::Game(GameEvent::Error { message }) => {
                let refused = |name: &String| message.starts_with(&format!("cannot ally with player {name}:"));
                if players.asked.iter().any(refused) {
                    players.asked.retain(|name| !refused(name));
                }
            }
            _ => {}
        }
    }
}

pub struct PlayersPlugin;

impl Plugin for PlayersPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<OtherPlayers>()
            .add_systems(Update, receive_players.in_set(FrameSet::Receive));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn players() -> OtherPlayers {
        OtherPlayers {
            teammates: vec![unknown("tom")],
            opponents: vec![unknown("bob"), unknown("eve")],
            allies: vec!["eve".to_string()],
            ..default()
        }
    }

    #[test]
    fn everybody_has_a_side() {
        let players = players();
        assert_eq!(players.side_of(None), Side::Neutral);
        assert_eq!(players.side_of(Some("tom")), Side::Teammate);
        assert_eq!(players.side_of(Some("bob")), Side::Opponent);
        assert_eq!(players.side_of(Some("me")), Side::Mine);
    }

    #[test]
    fn an_ally_is_a_teammate_or_an_opponent_in_an_alliance() {
        let players = players();
        let is_ally = |name: &str| players.is_ally(players.side_of(Some(name)), Some(&name.to_string()));
        assert!(is_ally("tom") && is_ally("eve"));
        assert!(!is_ally("bob") && !is_ally("me"));
    }

    #[test]
    fn an_alliance_is_asked_accepted_then_broken() {
        let name = || "bob".to_string();
        let mut players = players();
        assert_eq!(players.alliance_with("bob"), Alliance::None);
        players.apply_order(&GameMsg::RequestAlliance { to_player: name() });
        assert_eq!(players.alliance_with("bob"), Alliance::Asked);
        // bob asked too: the player can answer
        players.invitations.push(name());
        assert_eq!(players.alliance_with("bob"), Alliance::Invited);
        players.apply_order(&GameMsg::AcceptAlliance { from_player: name() });
        assert_eq!(players.alliance_with("bob"), Alliance::Allied);
        players.apply_order(&GameMsg::BreakAlliance { with_player: name() });
        assert_eq!(players.alliance_with("bob"), Alliance::None);
    }

    #[test]
    fn the_player_keeps_an_enemy() {
        let mut players = OtherPlayers { teammates: vec![], ..players() };
        // eve is an ally: bob is the only enemy
        assert!(!players.can_ask("bob"));
        players.opponents.push(unknown("zoe"));
        assert!(players.can_ask("bob"));
        players.opponents[2].eliminated = true;
        assert!(!players.can_ask("bob"));
    }

    #[test]
    fn no_alliance_in_a_team_game() {
        let mut players = players();
        players.opponents.push(unknown("zoe"));
        assert!(!players.can_ask("bob"));
    }
}
