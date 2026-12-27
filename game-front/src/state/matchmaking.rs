use bevy::prelude::*;
use game_protocol::{MatchmakingEvent, ServerMsg};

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
            _ => {}
        }
    }
}
