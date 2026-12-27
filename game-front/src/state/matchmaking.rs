use bevy::prelude::*;
use game_protocol::{GameEvent, MatchmakingEvent, ServerMsg};

use crate::game_state::AppState;
use crate::network::FromServer;

/// opens the right screen between the lobby and the map: game-server decides, not the clicks
pub fn follow_matchmaking(
    mut messages: MessageReader<FromServer>,
    mut next: ResMut<NextState<AppState>>,
) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Matchmaking(MatchmakingEvent::Joined {}) => next.set(AppState::SearchGame),
            ServerMsg::Matchmaking(MatchmakingEvent::Left {}) => next.set(AppState::Lobby),
            ServerMsg::Matchmaking(MatchmakingEvent::MatchFound { .. }) => {
                next.set(AppState::ChooseElement);
            }
            // the page was reloaded before the choice: the map only comes after it
            ServerMsg::Game(GameEvent::Snapshot { map: None, element: None, .. }) => {
                next.set(AppState::ChooseElement);
            }
            _ => {}
        }
    }
}
