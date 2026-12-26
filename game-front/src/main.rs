use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;

mod camera;
mod game_state;
mod map;
mod mouse;
mod network;
mod page;
mod parse_map;
mod remove_loading;
mod selection;
mod state;
mod ui;
mod units;

use crate::parse_map::{CurrentHand, CurrentMap, draw_map, load_test_map, receive_map};
use crate::ui::intro_screen::despawn_intro_ui;
use game_state::AppState;
use mouse::{HoveredCell, MapClick, log_map_click, update_hovered_cell};
use network::{NetworkPlugin, start_connection};

use state::intro::keyboard_input;

use state::connection::keyboard_input_connection;
use state::in_game::keyboard_input_in_game;
use state::in_game::mouse_move_input_game;
use state::in_game::zoom_scroll;
use state::lobby::keyboard_input_lobby;

use ui::connection_screen::{status_ui, update_status};

use ui::intro_screen::intro_ui;
use ui::intro_screen::spawn_rect_transition;
use ui::intro_screen::tick_rect_transition;

use ui::lobby_screen::despawn_lobby_ui;
use ui::lobby_screen::lobby_ui;

use ui::in_game_screen::despawn_in_game_ui;
use ui::in_game_screen::in_game_ui;
use ui::glucide::{GlucideProduction, production_ui, receive_production, update_production};
use ui::hand::{draw_hand, receive_hand};
use ui::play_card::{cancel_selection, choose_card, play_card, show_chosen_card};
use ui::remaining_time::{
    GameEnd, receive_remaining_time, remaining_time_ui, update_remaining_time,
};
use ui::server_errors::{receive_errors, remove_old_errors, server_errors_ui};

use selection::Selection;
use units::deployed::{OtherPlayers, Units, move_units, receive_units};
use units::labels::{spawn_labels, update_labels};
use units::models::UnitModels;
use units::select::{SelectionRingModel, select_unit, show_selected_units};
use units::target::{TargetRingModel, Targets, show_targets};

use camera::persp_cam::despawn_cam;
use camera::persp_cam::despawn_cam_background;
use camera::persp_cam::perspective_setup;

use camera::ortho_cam::ortho_setup;

use remove_loading::LoadingScreenPlugin;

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
        .init_state::<AppState>()
        .add_plugins(LoadingScreenPlugin)
        .add_plugins(NetworkPlugin)
        .init_resource::<HoveredCell>()
        .init_resource::<CurrentMap>()
        .init_resource::<CurrentHand>()
        .init_resource::<Units>()
        .init_resource::<OtherPlayers>()
        .init_resource::<UnitModels>()
        .init_resource::<Selection>()
        .init_resource::<SelectionRingModel>()
        .init_resource::<Targets>()
        .init_resource::<TargetRingModel>()
        .init_resource::<GameEnd>()
        .init_resource::<GlucideProduction>()
        .add_message::<MapClick>()
        .add_systems(Startup, perspective_setup)
        .add_systems(Startup, status_ui)
        // intro
        .add_systems(OnEnter(AppState::Intro), (intro_ui, spawn_rect_transition))
        .add_systems(OnExit(AppState::Intro), despawn_intro_ui)
        .add_systems(Update, keyboard_input.run_if(in_state(AppState::Intro)))
        .add_systems(Update, tick_rect_transition)
        // connection
        .add_systems(OnEnter(AppState::Connection), start_connection)
        .add_systems(Update, update_status)
        .add_systems(
            Update,
            keyboard_input_connection.run_if(in_state(AppState::Connection)),
        )
        // lobby
        .add_systems(OnEnter(AppState::Lobby), lobby_ui)
        .add_systems(
            OnExit(AppState::Lobby),
            (despawn_lobby_ui, despawn_cam_background, despawn_cam),
        )
        .add_systems(
            Update,
            keyboard_input_lobby.run_if(in_state(AppState::Lobby)),
        )
        // in_game
        .add_systems(
            OnEnter(AppState::InGame),
            (load_test_map, ortho_setup, in_game_ui).chain(),
        )
        .add_systems(OnExit(AppState::InGame), despawn_in_game_ui)
        // the page hides the friends panel during a match
        .add_systems(OnEnter(AppState::InGame), page::match_started)
        .add_systems(OnExit(AppState::InGame), page::match_ended)
        .add_systems(
            Update,
            (receive_map, draw_map.run_if(in_state(AppState::InGame))).chain(),
        )
        .add_systems(
            Update,
            (
                keyboard_input_in_game.run_if(in_state(AppState::InGame)),
                (update_hovered_cell, mouse_move_input_game, log_map_click)
                    .chain()
                    .run_if(in_state(AppState::InGame)),
                zoom_scroll.run_if(in_state(AppState::InGame)),
            ),
        )
        // units and buildings
        .add_systems(Update, receive_units)
        .add_systems(
            Update,
            (move_units, spawn_labels, update_labels)
                .chain()
                .after(receive_units)
                .run_if(in_state(AppState::InGame)),
        )
        // hand
        .add_systems(Update, receive_hand.after(receive_map))
        .add_systems(
            Update,
            draw_hand
                .after(receive_hand)
                .run_if(in_state(AppState::InGame).and_then(resource_changed::<CurrentHand>)),
        )
        // remaining time
        .add_systems(OnEnter(AppState::InGame), remaining_time_ui)
        .add_systems(
            Update,
            (
                receive_remaining_time,
                update_remaining_time.run_if(in_state(AppState::InGame)),
            )
                .chain(),
        )
        // glucide production
        .add_systems(OnEnter(AppState::InGame), production_ui)
        .add_systems(
            Update,
            (
                receive_production,
                update_production.run_if(in_state(AppState::InGame)),
            )
                .chain(),
        )
        // errors sent by game-server
        .add_systems(Startup, server_errors_ui)
        .add_systems(Update, (receive_errors, remove_old_errors).chain())
        // play a card, send units
        .add_observer(choose_card)
        .add_systems(
            Update,
            // select_unit is first: the click that plays a card must not select a unit too
            (
                select_unit,
                play_card,
                cancel_selection,
                show_chosen_card,
                show_selected_units,
                show_targets,
            )
                .chain()
                .after(mouse_move_input_game)
                .after(receive_units)
                .run_if(in_state(AppState::InGame)),
        )
        .run();
}
