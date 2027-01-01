//! Server error messages shown to the player: when the server refuses
//! something, the player reads why, then the message goes away.

use bevy::prelude::*;

use crate::network::FromServer;
use crate::ui::shared::ui_text;
use game_protocol::{GameEvent, ServerMsg};

/// how many seconds an error message stays on screen
const ERROR_SECONDS: f32 = 4.0;

/// the column that holds all the error messages
#[derive(Component)]
struct ErrorList;

/// one shown error message: its text and how long it remains visible
#[derive(Component)]
struct ErrorMessage {
    text: String,
    timer: Timer,
}

/// build the error column: full width, at the top of the screen, on top of
/// everything else so the player can read it whatever screen is open
fn server_errors_ui(mut commands: Commands) {
    commands.spawn((
        ErrorList,
        GlobalZIndex(2),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(64.0),
            left: Val::Px(0.0),
            width: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(6.0),
            ..default()
        },
    ));
}

/// read every error coming from the server and show it as a new message, or
/// reset the timer of an identical message already shown
fn receive_errors(
    mut commands: Commands,
    mut messages: MessageReader<FromServer>,
    list: Single<Entity, With<ErrorList>>,
    mut shown: Query<&mut ErrorMessage>,
) {
    let mut added_this_frame: Vec<&String> = Vec::new();
    for FromServer(message) in messages.read() {
        let text = match message {
            ServerMsg::Error { message } | ServerMsg::Game(GameEvent::Error { message }) => message,
            _ => continue,
        };
        // reset the timer of an identical message already shown
        // (an order to many units can be refused once per unit)
        if let Some(mut same) = shown.iter_mut().find(|error| error.text == *text) {
            same.timer.reset();
            continue;
        }
        // two identical messages can arrive in the same frame, before the first
        // one is in the query: remember those added this frame
        if added_this_frame.contains(&text) {
            continue;
        }
        added_this_frame.push(text);
        commands.entity(*list).with_child((
            ui_text(sentence(text), 22.0, Color::srgb(1.0, 0.8, 0.75)),
            BackgroundColor(Color::srgba(0.25, 0.0, 0.0, 0.8)),
            Node {
                padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                ..default()
            },
            ErrorMessage {
                text: text.clone(),
                timer: Timer::from_seconds(ERROR_SECONDS, TimerMode::Once),
            },
        ));
    }
}

/// the server writes its errors without a capital letter
fn sentence(message: &str) -> String {
    let mut chars = message.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

/// remove the messages whose timer ran out
fn remove_old_errors(
    mut commands: Commands,
    time: Res<Time>,
    mut shown: Query<(Entity, &mut ErrorMessage)>,
) {
    for (entity, mut message) in &mut shown {
        message.timer.tick(time.delta());
        if message.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

pub struct ServerErrorsPlugin;

impl Plugin for ServerErrorsPlugin {
    fn build(&self, app: &mut App) {
        // on every screen
        app.add_systems(Startup, server_errors_ui)
            .add_systems(Update, (receive_errors, remove_old_errors).chain());
    }
}
