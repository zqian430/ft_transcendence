use bevy::prelude::*;

use crate::game_state::AppState;

#[derive(Component)]
pub struct AirChief;

#[derive(Component)]
pub struct FireChief;

#[derive(Component)]
pub struct WaterChief;

#[derive(Component)]
pub struct EarthChief;

pub fn keyboard_input(input: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if input.get_just_pressed().next().is_some() {
        next.set(AppState::Connection);
    }
}
