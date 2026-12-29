use bevy::prelude::*;

use crate::game_state::AppState;
use crate::network::{ConnectionStatus, Network};
use crate::ui::shared::ui_text;

#[derive(Component)]
struct StatusText;

fn status_ui(mut commands: Commands) {
    commands.spawn((
        ui_text("", 32.0, Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(40.0),
            left: Val::Percent(5.0),
            ..default()
        },
        GlobalZIndex(1),
        StatusText,
    ));
}

fn update_status(status: Res<ConnectionStatus>, mut text: Single<&mut Text, With<StatusText>>) {
    if status.is_changed() {
        text.0 = status.0.to_string();
    }
}

/// any key tries again
fn connect_again(
    input: Res<ButtonInput<KeyCode>>,
    mut network: NonSendMut<Network>,
    mut status: ResMut<ConnectionStatus>,
    mut next: ResMut<NextState<AppState>>,
) {
    if input.get_just_pressed().next().is_none() {
        return;
    }
    if network.is_connecting() {
        return;
    }
    if cfg!(debug_assertions) {
        // "make web" has no server: the lobby still opens in a debug build
        status.0 = "";
        next.set(AppState::Lobby);
    } else {
        status.0 = "Connecting...";
        network.connect();
    }
}

pub struct ConnectionScreenPlugin;

impl Plugin for ConnectionScreenPlugin {
    fn build(&self, app: &mut App) {
        // the text stays on every screen: the connection can be lost later
        app.add_systems(Startup, status_ui).add_systems(
            Update,
            (update_status, connect_again.run_if(in_state(AppState::Connection))),
        );
    }
}
