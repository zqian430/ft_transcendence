//! the end of a match: who won, then everything the match left is removed

use bevy::prelude::*;
use game_protocol::{GameEvent, MatchmakingEvent, ServerMsg};

use crate::camera::ortho_cam::OrthoCam;
use crate::camera::persp_cam::CamBackground;
use crate::game_state::AppState;
use crate::mouse::HoveredCell;
use crate::network::FromServer;
use crate::parse_map::CurrentMap;
use crate::selection::Selection;
use crate::ui::chat::Chat;
use crate::ui::hand::CurrentHand;
use crate::units::deployed::{Deployed, OtherPlayers, Units};
use crate::units::labels::UnitLabel;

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
pub fn receive_result(
    mut messages: MessageReader<FromServer>,
    mut result: ResMut<MatchResult>,
    mut next: ResMut<NextState<AppState>>,
    mut opponents: Local<Vec<String>>,
) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Matchmaking(MatchmakingEvent::MatchFound { opponents: names, .. }) => {
                *opponents = names.clone();
            }
            // after a reload of the page, there is no MatchFound
            ServerMsg::Game(GameEvent::Snapshot { opponents: players, .. }) => {
                *opponents = players.iter().map(|player| player.name.clone()).collect();
            }
            ServerMsg::Game(GameEvent::GameOver { winners }) => {
                *result = if winners.is_empty() {
                    MatchResult::TimeOver
                } else if winners.iter().any(|name| opponents.contains(name)) {
                    MatchResult::Lost
                } else {
                    MatchResult::Won
                };
                next.set(AppState::Stats);
            }
            _ => {}
        }
    }
}

/// the models of the map: they have no parent, unlike the ones of the units
type MapModel = (With<WorldAssetRoot>, Without<ChildOf>, Without<CamBackground>);

/// removes the map, the units and the camera: the next match starts from nothing
pub fn clear_match(
    mut commands: Commands,
    old: Query<Entity, Or<(MapModel, With<Deployed>, With<UnitLabel>, With<OrthoCam>)>>,
) {
    for entity in &old {
        commands.entity(entity).despawn();
    }
    commands.insert_resource(CurrentMap::default());
    commands.insert_resource(CurrentHand::default());
    commands.insert_resource(Units::default());
    commands.insert_resource(OtherPlayers::default());
    commands.insert_resource(Chat::default());
    commands.insert_resource(Selection::default());
    commands.insert_resource(HoveredCell::default());
}
