//! Show the time left in the game at the top of the screen.
//! The end instant is taken from the real clock (`Time<Real>`), not the game
//! clock, because the game clock stops while the browser tab is hidden.

use bevy::prelude::*;

use crate::game_state::{AppState, FrameSet};
use crate::network::FromServer;
use crate::ui::shared::{clock, ui_text};
use game_protocol::{GameEvent, ServerMsg};

/// when the game ends, in seconds on the real clock
#[derive(Resource, Default)]
struct GameEnd(f64);

/// marker on the text that shows the remaining time
#[derive(Component)]
struct RemainingTimeText;

/// the row is pinned 12 px from the top of the screen
const TOP: Val = Val::Px(12.0);
/// font size of the remaining-time text
const FONT_SIZE: f32 = 32.0;
/// when the text turns red: the last minute of the game
const LAST_MINUTE_SECS: u64 = 60;
/// colour of the text in the last minute
const RED: Color = Color::srgb(1.0, 0.35, 0.3);

/// game-server sent a new snapshot: remember when the game will end.
/// The server sends the time only in the snapshot, we count down ourselves.
fn receive_remaining_time(
    mut messages: MessageReader<FromServer>,
    time: Res<Time<Real>>,
    mut end: ResMut<GameEnd>,
) {
    for FromServer(message) in messages.read() {
        if let ServerMsg::Game(GameEvent::Snapshot { remaining_secs, .. }) = message {
            end.0 = time.elapsed_secs_f64() + (*remaining_secs as f64);
        }
    }
}

/// spawn the remaining-time row at the top of the screen
fn remaining_time_ui(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                top: TOP,
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                RemainingTimeText,
                ui_text("", FONT_SIZE, Color::WHITE),
            ));
        });
}

/// count down and refresh the shown time and its colour.
/// Each is written only when it changes.
fn update_remaining_time(
    mut query: Query<(&mut Text, &mut TextColor), With<RemainingTimeText>>,
    time: Res<Time<Real>>,
    end: Res<GameEnd>,
) {
    let seconds_left = (end.0 - time.elapsed_secs_f64()).max(0.0).ceil() as u64;
    let new_text = clock(seconds_left);
    let new_color = if seconds_left <= LAST_MINUTE_SECS {
        RED
    } else {
        Color::WHITE
    };
    let Ok((mut text, mut color)) = query.single_mut() else {
        return;
    };
    if text.0 != new_text {
        text.0 = new_text;
    }
    if color.0 != new_color {
        color.0 = new_color;
    }
}

pub struct RemainingTimePlugin;

impl Plugin for RemainingTimePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameEnd>().add_systems(OnEnter(AppState::InGame), remaining_time_ui).add_systems(
            Update,
            (receive_remaining_time.in_set(FrameSet::Receive), update_remaining_time.in_set(FrameSet::Show)),
        );
    }
}
