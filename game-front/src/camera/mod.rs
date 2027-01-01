pub mod controls;
pub mod ortho_cam;
pub mod persp_cam;

use bevy::prelude::*;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((controls::ControlsPlugin, ortho_cam::OrthoCamPlugin, persp_cam::PerspCamPlugin));
    }
}
