use bevy::asset::AssetMetaCheck;
use bevy::prelude::*;
use bevy::text::EditableTextSystems;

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
use state::matchmaking::follow_matchmaking;
use state::result::{MatchResult, clear_match, receive_result};

use ui::connection_screen::{status_ui, update_status};

use ui::intro_screen::intro_ui;
use ui::intro_screen::spawn_rect_transition;
use ui::intro_screen::tick_rect_transition;

use ui::chat::{
    Chat, chat_ui, close_chat_field, is_mouse_on_chat, is_typing, receive_chat, update_chat,
    write_message,
};
use ui::lobby_screen::despawn_lobby_ui;
use ui::lobby_screen::join_queue;
use ui::lobby_screen::{ChosenFormat, choose_format, show_chosen_format};
use ui::lobby_screen::lobby_ui;

use ui::element_screen::{choose_element, element_ui};
use ui::elimination::{announce_eliminations, elimination_ui, remove_old_announcements};
use ui::search_screen::{cancel_search, search_ui, update_search_time};
use ui::result_screen::{back_to_lobby, despawn_result_ui, result_ui};

use ui::in_game_screen::despawn_in_game_ui;
use ui::in_game_screen::in_game_ui;
use ui::glucide::{Glucide, glucide_ui, receive_glucide, update_glucide};
use ui::hand::{draw_hand, receive_hand};
use ui::play_card::{cancel_selection, choose_card, play_card, show_chosen_card};
use ui::players::{Players, players_ui, receive_players, update_players};
use ui::leave_button::{
    LeaveStep, leave_button_ui, receive_elimination, surrender_or_leave, update_leave_button,
};
use ui::remaining_time::{
    GameEnd, receive_remaining_time, remaining_time_ui, update_remaining_time,
};
use ui::server_errors::{receive_errors, remove_old_errors, server_errors_ui};
use ui::spectator::{
    drop_hand_and_selection, is_spectator, show_spectator_notice, spectator_ui,
};

use selection::Selection;
use units::deployed::{OtherPlayers, Units, move_units, receive_units};
use units::labels::{spawn_labels, update_labels};
use units::models::UnitModels;
use units::select::{SelectionRingModel, select_unit, show_selected_units};
use units::target::{TargetRingModel, Targets, clear_targets, show_targets};
use units::hover::HoverPlugin;
use map::fog::FogPlugin;
use map::resource_owners::ResourceOwnersPlugin;

use camera::persp_cam::despawn_cam;
use camera::persp_cam::despawn_cam_background;
use camera::persp_cam::light_setup;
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
        .add_plugins((HoverPlugin, ResourceOwnersPlugin, FogPlugin))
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
        .init_resource::<Glucide>()
        .init_resource::<Players>()

        .init_resource::<MatchResult>()
        .add_message::<MapClick>()
        .add_systems(Startup, (perspective_setup, light_setup))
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
        .add_systems(OnEnter(AppState::Lobby), (perspective_setup, lobby_ui))
        .add_observer(join_queue)
        .init_resource::<ChosenFormat>()
        .add_observer(choose_format)
        .add_systems(Update, show_chosen_format.run_if(in_state(AppState::Lobby)))
        .add_systems(OnExit(AppState::Lobby), despawn_lobby_ui)
        .add_systems(
            Update,
            keyboard_input_lobby.run_if(in_state(AppState::Lobby)),
        )
        // from the queue to the map
        .add_systems(Update, follow_matchmaking.before(receive_map))
        .add_systems(OnEnter(AppState::SearchGame), search_ui)
        .add_systems(Update, update_search_time.run_if(in_state(AppState::SearchGame)))
        .add_observer(cancel_search)
        // clear_match again: messages of a match the player left can arrive after they left it
        .add_systems(OnEnter(AppState::ChooseElement), (clear_match, element_ui))
        .add_observer(choose_element)
        // in_game
        .add_systems(
            OnEnter(AppState::InGame),
            (despawn_cam_background, despawn_cam, load_test_map, ortho_setup, in_game_ui).chain(),
        )
        // the match is over, or the player left it
        .add_systems(OnExit(AppState::InGame), (despawn_in_game_ui, clear_match, clear_targets))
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
                keyboard_input_in_game.run_if(in_state(AppState::InGame).and_then(not(is_typing))),
                (
                    update_hovered_cell,
                    mouse_move_input_game.run_if(not(is_mouse_on_chat)),
                    log_map_click,
                )
                    .chain()
                    .run_if(in_state(AppState::InGame)),
                zoom_scroll.run_if(in_state(AppState::InGame)),
            ),
        )
        // result of the match
        .add_systems(Update, receive_result.after(receive_map))
        .add_systems(
            OnEnter(AppState::Stats),
            (perspective_setup, result_ui),
        )
        .add_systems(OnExit(AppState::Stats), despawn_result_ui)
        .add_observer(back_to_lobby)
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
        // glucide stock and production
        .add_systems(OnEnter(AppState::InGame), glucide_ui)
        .add_systems(
            Update,
            (
                receive_glucide,
                update_glucide.run_if(in_state(AppState::InGame)),
            )
                .chain(),
        )
        // list of the other players
        .add_systems(OnEnter(AppState::InGame), players_ui)
        .add_systems(
            Update,
            (
                receive_players,
                update_players.run_if(in_state(AppState::InGame)),
            )
                .chain(),
        )
        // surrender, then leave the game
        .init_resource::<LeaveStep>()
        .add_systems(OnEnter(AppState::InGame), leave_button_ui)
        .add_systems(
            Update,
            (
                receive_elimination.after(receive_units),
                update_leave_button.run_if(in_state(AppState::InGame)),
            )
                .chain(),
        )
        .add_observer(surrender_or_leave)
        // announcement of the eliminated players
        .add_systems(OnEnter(AppState::InGame), elimination_ui)
        .add_systems(
            Update,
            (announce_eliminations.after(receive_units), remove_old_announcements).chain(),
        )
        // an eliminated player only watches the game
        .add_systems(OnEnter(AppState::InGame), spectator_ui)
        .add_systems(
            Update,
            (
                drop_hand_and_selection
                    .after(receive_hand)
                    .before(draw_hand)
                    .before(select_unit)
                    .run_if(is_spectator),
                show_spectator_notice.run_if(in_state(AppState::InGame)),
            )
                .after(receive_elimination),
        )
        // chat
        .init_resource::<Chat>()
        .add_systems(OnEnter(AppState::InGame), chat_ui)
        .add_systems(
            Update,
            (
                receive_chat,
                (close_chat_field.after(receive_elimination), update_chat)
                    .run_if(in_state(AppState::InGame)),
            )
                .chain(),
        )
        .add_systems(
            PostUpdate,
            // after the last letters are written in the field
            write_message
                .after(EditableTextSystems)
                .run_if(in_state(AppState::InGame).and_then(not(is_spectator))),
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
                select_unit.run_if(not(is_spectator)),
                play_card.run_if(not(is_spectator)),
                cancel_selection.run_if(not(is_typing)),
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
