//! the other players of the match, as last sent by game-server.
//! In 2v2v2, game-server does not say which opponents play together

use bevy::prelude::*;
use game_protocol::{GameEvent, MatchmakingEvent, PlayerState, ServerMsg};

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
            }
            // at the start, and after a reload of the page
            ServerMsg::Game(GameEvent::Snapshot { teammates, opponents, alliances, .. }) => {
                players.teammates = teammates.clone();
                players.opponents = opponents.clone();
                players.allies = alliances.clone();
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
            ServerMsg::Game(GameEvent::AllianceAccepted { with }) => {
                players.allies.push(with.clone());
            }
            ServerMsg::Game(
                GameEvent::AllianceBroke { from: name } | GameEvent::AllianceCancelled { with: name, .. },
            ) => {
                players.allies.retain(|ally| ally != name);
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
}
