use bevy::prelude::*;

use crate::game_state::AppState;

#[derive(Component)]
pub struct AirUnit;

#[derive(Component)]
pub struct FireUnit;

#[derive(Component)]
pub struct WaterUnit;

#[derive(Component)]
pub struct EarthUnit;

pub fn keyboard_input(input: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if input.get_just_pressed().next().is_some() {
        next.set(AppState::Connection);
    }
}
