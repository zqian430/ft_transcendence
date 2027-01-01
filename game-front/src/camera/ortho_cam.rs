use bevy::camera::ScalingMode;
use bevy::prelude::*;

use crate::game_state::AppState;
use crate::map::current::{CurrentMap, load_test_map};

#[derive(Component)]
pub struct OrthoCam;

// use this cam for the game
pub fn ortho_setup(mut commands: Commands, map: Res<CurrentMap>) {
    // setup angle cam, when playing
    let target = Vec3::new(map.home.x, 0.0, map.home.y);
    let yaw = 45.0_f32.to_radians();
    let pitch = 35.264_f32.to_radians();
    let dist = 100.0;
    let offset = Vec3::new(
        dist * pitch.cos() * yaw.sin(),
        dist * pitch.sin(),
        dist * pitch.cos() * yaw.cos(),
    );

    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 30.0,
                min_height: 7.5,
            },
            near: -100.0,
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_translation(offset + target).looking_at(target, Vec3::Y),
        OrthoCam,
        DespawnOnExit(AppState::InGame),
    ));
}

pub struct OrthoCamPlugin;

impl Plugin for OrthoCamPlugin {
    fn build(&self, app: &mut App) {
        // the camera starts on the player's base: the map must be there
        app.add_systems(OnEnter(AppState::InGame), ortho_setup.after(load_test_map));
    }
}
