use bevy::prelude::*;

use game_protocol::GameEvent;
use game_protocol::ServerMsg;

use crate::game_state::{AppState, FrameSet};
use crate::network::FromServer;
use crate::ui::shared::ui_text;

/// the player's glucide, as last sent by game-server
/// (the server calls this resource "carbs", the game calls it glucide)
#[derive(Resource, Default)]
struct Glucide {
    /// what the player can spend now
    stock: f32,
    /// glucide gained per second
    per_sec: f32,
}

/// marker on the text that shows the glucide stock and its production
#[derive(Component)]
struct GlucideText;

/// where the glucide HUD sits on screen
const GLUCIDE_TOP: Val = Val::Px(12.0);
const GLUCIDE_LEFT: Val = Val::Px(16.0);
const GLUCIDE_FONT: f32 = 24.0;

/// keeps the local glucide stock and production up to date from server messages
fn receive_glucide(
    mut messages: MessageReader<FromServer>,
    mut glucide: ResMut<Glucide>,
) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Game(GameEvent::Snapshot { carbs, carbs_per_sec, .. }) => {
                glucide.stock = *carbs;
                glucide.per_sec = *carbs_per_sec;
            }
            ServerMsg::Game(GameEvent::CarbsChanged { carbs }) => glucide.stock = *carbs,
            ServerMsg::Game(GameEvent::CarbsProduction { carbs_per_sec }) => {
                glucide.per_sec = *carbs_per_sec;
            }
            _ => {}
        }
    }
}

/// spawns the glucide HUD once the in-game screen exists
fn glucide_ui(mut commands: Commands) {
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        GlucideText,
        Node {
            position_type: PositionType::Absolute,
            top: GLUCIDE_TOP,
            left: GLUCIDE_LEFT,
            ..default()
        },
        ui_text("", GLUCIDE_FONT, Color::WHITE),
    ));
}

/// the values can arrive before the screen exists: compare them with the shown text
fn update_glucide(
    glucide: Res<Glucide>,
    mut text: Query<&mut Text, With<GlucideText>>,
) {
    let shown = format!("Glucide: {:.1} (+{:.1} / s)", glucide.stock, glucide.per_sec);
    if let Ok(mut text) = text.single_mut()
        && text.0 != shown
    {
        text.0 = shown;
    }
}

pub struct GlucidePlugin;

impl Plugin for GlucidePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Glucide>().add_systems(OnEnter(AppState::InGame), glucide_ui).add_systems(
            Update,
            (receive_glucide.in_set(FrameSet::Receive), update_glucide.in_set(FrameSet::Show)),
        );
    }
}
