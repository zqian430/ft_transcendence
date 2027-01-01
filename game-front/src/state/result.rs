//! the end of a match: who won, then everything the match left is removed

use bevy::prelude::*;
use game_protocol::{GameEvent, ServerMsg};

use crate::game_state::{AppState, FrameSet};
use crate::map::current::{CurrentMap, receive_map};
use crate::mouse::HoveredCell;
use crate::network::FromServer;
use crate::players::{OtherPlayers, receive_players};
use crate::selection::Selection;
use crate::ui::chat::Chat;
use crate::ui::hand::CurrentHand;
use crate::units::deployed::{Deployed, Units};

/// how the last match ended for the player
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub enum MatchResult {
    Won,
    Lost,
    /// game-server sends no winner when the time is over: everybody loses
    #[default]
    TimeOver,
}

/// waits for the end of the match, then opens the result screen
fn receive_result(
    mut messages: MessageReader<FromServer>,
    mut result: ResMut<MatchResult>,
    mut next: ResMut<NextState<AppState>>,
    players: Res<OtherPlayers>,
) {
    for FromServer(message) in messages.read() {
        let ServerMsg::Game(GameEvent::GameOver { winners }) = message else {
            continue;
        };
        // game-server sends the names of the winners: the player is not in our list
        *result = if winners.is_empty() {
            MatchResult::TimeOver
        } else if winners.iter().any(|name| players.is_opponent(name)) {
            MatchResult::Lost
        } else {
            MatchResult::Won
        };
        next.set(AppState::Stats);
    }
}

/// forgets the match and removes the units: the next match starts from nothing.
/// The rest of the screen has a `DespawnOnExit`, but the units can arrive when the map is not open
fn clear_match(mut commands: Commands, units: Query<Entity, With<Deployed>>) {
    for unit in &units {
        commands.entity(unit).despawn();
    }
    commands.insert_resource(CurrentMap::default());
    commands.insert_resource(CurrentHand::default());
    commands.insert_resource(Units::default());
    commands.insert_resource(Chat::default());
    commands.insert_resource(Selection::default());
    commands.insert_resource(HoveredCell::default());
}

pub struct ResultPlugin;

impl Plugin for ResultPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MatchResult>()
            .add_systems(
                Update,
                receive_result.in_set(FrameSet::Receive).after(receive_map).after(receive_players),
            )
            // the match is over, or the player left it
            .add_systems(OnExit(AppState::InGame), clear_match)
            // again: messages of a match the player left can arrive after they left it
            .add_systems(OnEnter(AppState::ChooseElement), clear_match);
    }
}
