use bevy::prelude::*;
use crate::game_state::AppState;
use crate::network::Network;

/// "make web" has no server: in a debug build, any key opens the test map.
/// With a server, the player gets into a game with the "Play" button.
pub fn keyboard_input_lobby(
    input: Res<ButtonInput<KeyCode>>,
    network: NonSend<Network>,
    mut next: ResMut<NextState<AppState>>,
) {
    if !cfg!(debug_assertions) || network.is_connected() {
        return;
    }
    if input.get_just_pressed().next().is_some() {
        next.set(AppState::InGame);
    }
}
