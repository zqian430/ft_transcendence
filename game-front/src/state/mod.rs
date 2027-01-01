//! what opens the screens: the messages of game-server, before and after a match

mod matchmaking;
pub mod result;

use bevy::prelude::*;

pub struct StatePlugin;

impl Plugin for StatePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((matchmaking::MatchmakingPlugin, result::ResultPlugin));
    }
}
