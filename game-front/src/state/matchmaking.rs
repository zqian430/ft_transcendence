use bevy::prelude::*;
use game_protocol::{GameEvent, MatchmakingEvent, ServerMsg};

use crate::game_state::{AppState, FrameSet};
use crate::map::current::receive_map;
use crate::network::FromServer;

/// opens the right screen between the lobby and the map: game-server decides, not the clicks
fn follow_matchmaking(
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

pub struct MatchmakingPlugin;

impl Plugin for MatchmakingPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, follow_matchmaking.in_set(FrameSet::Receive).before(receive_map));
    }
}
