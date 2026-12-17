use crate::camera::ortho_cam::OrthoCam;
use crate::game_state::AppState;
use bevy::prelude::*;
use bevy::input::mouse::MouseMotion;

pub fn keyboard_input_in_game(
    input: Res<ButtonInput<KeyCode>>,
    mut camera: Query<&mut Transform, With<OrthoCam>>,
    time: Res<Time>,
) {
    let Ok(mut transform) = camera.single_mut() else {
        return;
    };

    let forward = transform.forward().as_vec3();
    let forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();

    let right = transform.right().as_vec3();
    let right = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();

    let mut direction = Vec3::ZERO;

    if input.pressed(KeyCode::KeyW) {
        direction += forward;
    }
    if input.pressed(KeyCode::KeyS) {
        direction -= forward;
    }
    if input.pressed(KeyCode::KeyD) {
        direction += right;
    }
    if input.pressed(KeyCode::KeyA) {
        direction -= right;
    }

    if direction != Vec3::ZERO {
        let speed = 12.0;
        transform.translation += direction.normalize() * speed * time.delta_secs();
    }
}

pub fn mouse_move_input_game(
    input: Res<ButtonInput<MouseButton>>,
    mut camera: Query<&mut Transform, With<OrthoCam>>,
    time: Res<Time>,
    mut evr_motion: MessageReader<MouseMotion>,
) {
    let Ok(mut transform) = camera.single_mut() else {
        return;
    };

    let forward = transform.forward().as_vec3();
    let forward = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero();

    let right = transform.right().as_vec3();
    let right = Vec3::new(right.x, 0.0, right.z).normalize_or_zero();

    let mut drag = Vec2::ZERO;
    for ev in evr_motion.read() {
        drag += ev.delta;
    }

    if input.pressed(MouseButton::Left) && drag != Vec2::ZERO {
        let sensitivity = 0.02; // unités monde par pixel

        let movement = (-right * drag.x + forward * drag.y) * sensitivity;
        transform.translation += movement;
    }
}
