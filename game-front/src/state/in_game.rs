use bevy::prelude::*;
use crate::game_state::AppState;

pub fn keyboard_input_in_game(input: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    // if input.get_just_pressed().next().is_some() {
    //     next.set(AppState::Lobby);
    // }
}
