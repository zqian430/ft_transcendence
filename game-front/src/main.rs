use bevy::asset::AssetMetaCheck;
use bevy::log::{DEFAULT_FILTER, LogPlugin};
use bevy::prelude::*;

mod camera;
mod cards;
mod game_state;
mod map;
mod mouse;
mod network;
mod page;
mod players;
mod remove_loading;
mod selection;
mod state;
mod ui;
mod units;

/// effects of Bevy the game does not use: each one warns in the console that WebGL cannot run it
const UNUSED_EFFECTS: &str = "bevy_core_pipeline::oit=error,\
    bevy_core_pipeline::prepass::background_motion_vectors=error,\
    bevy_pbr::ssao=error,\
    bevy_pbr::atmosphere=error";

/// each feature connects itself to the game in its own plugin: this list stays short
fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(LogPlugin {
                    filter: format!("{DEFAULT_FILTER},{UNUSED_EFFECTS}"),
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: false,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .add_plugins((
            game_state::GameStatePlugin,
            remove_loading::LoadingScreenPlugin,
            network::NetworkPlugin,
            page::PagePlugin,
            state::StatePlugin,
            players::PlayersPlugin,
            mouse::MousePlugin,
            camera::CameraPlugin,
            map::MapPlugin,
            units::UnitsPlugin,
            ui::UiPlugin,
        ))
        .run();
}
