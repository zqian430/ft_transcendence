//! the player moves the camera of the match; a click without a drag is a click on the map

use bevy::input::mouse::{MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

use crate::camera::ortho_cam::OrthoCam;
use crate::game_state::FrameSet;
use crate::mouse::{HoveredCell, MapClick, update_hovered_cell};
use crate::ui::chat::{is_mouse_on_chat, is_typing};
use crate::ui::minimap::is_using_minimap;

// the mouse moved less than this between press and release: it is a click, not a drag (in pixels)
const DRAG_THRESHOLD: f32 = 5.0;

/// where "up" and "right" on the screen go on the ground
fn ground_directions(camera: &Transform) -> (Vec3, Vec3) {
    let on_ground = |direction: Dir3| Vec3::new(direction.x, 0.0, direction.z).normalize_or_zero();
    (on_ground(camera.forward()), on_ground(camera.right()))
}

fn move_with_keys(
    input: Res<ButtonInput<KeyCode>>,
    mut camera: Query<&mut Transform, With<OrthoCam>>,
    time: Res<Time>,
) {
    let Ok(mut transform) = camera.single_mut() else {
        return;
    };

    let (forward, right) = ground_directions(&transform);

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

pub fn drag_or_click(
    input: Res<ButtonInput<MouseButton>>,
    mut camera: Query<(&mut Transform, &Projection), With<OrthoCam>>,
    mut evr_motion: MessageReader<MouseMotion>,
    hovered: Res<HoveredCell>,
    mut clicks: MessageWriter<MapClick>,
    // how far the mouse moved since the button was pressed
    mut dragged: Local<f32>,
) {
    let Ok((mut transform, projection)) = camera.single_mut() else {
        return;
    };
    let Projection::Orthographic(ortho) = projection else {
        return;
    };

    let (forward, right) = ground_directions(&transform);

    let mut drag = Vec2::ZERO;
    for ev in evr_motion.read() {
        drag += ev.delta;
    }

    if input.just_pressed(MouseButton::Left) {
        *dragged = 0.0;
    } else if input.pressed(MouseButton::Left) {
        *dragged += drag.length();
    }
    let is_drag = *dragged > DRAG_THRESHOLD;

    if input.just_released(MouseButton::Left)
        && !is_drag
        && let Some(cell) = hovered.0
    {
        clicks.write(MapClick(cell));
    }

    if input.pressed(MouseButton::Left) && is_drag {
        let base_sensitivity = 0.02;
        let sensitivity = base_sensitivity * ortho.scale;

        let movement = (-right * drag.x + forward * drag.y) * sensitivity;
        transform.translation += movement;
    }
}

fn zoom_scroll(
    mut evr_scroll: MessageReader<MouseWheel>,
    mut projection: Query<&mut Projection, With<OrthoCam>>,
) {
    let Ok(mut projection) = projection.single_mut() else {
        return;
    };
    let Projection::Orthographic(ortho) = projection.as_mut() else {
        return;
    };

    for ev in evr_scroll.read() {
        let delta = match ev.unit {
            MouseScrollUnit::Line => ev.y * 100.0,
            MouseScrollUnit::Pixel => ev.y,
        };

        ortho.scale = (ortho.scale * (1.0 - delta * 0.001)).clamp(0.2, 5.0);
    }
}

pub struct ControlsPlugin;

impl Plugin for ControlsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                move_with_keys.run_if(not(is_typing)),
                drag_or_click
                    .after(update_hovered_cell)
                    .run_if(not(is_mouse_on_chat))
                    .run_if(not(is_using_minimap)),
                zoom_scroll,
            )
                .in_set(FrameSet::Play),
        );
    }
}
