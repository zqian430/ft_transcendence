use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;

mod camera;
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

/// each feature connects itself to the game in its own plugin: this list stays short
fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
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
