use bevy::prelude::*;
use crate::game_state::AppState;
use crate::network::{ConnectionStatus, Network};

pub fn keyboard_input_connection(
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
