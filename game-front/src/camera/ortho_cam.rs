use bevy::asset::AssetMetaCheck;
use bevy::camera::ScalingMode;
use bevy::prelude::*;

#[derive(Component)]
pub struct OrthoCam;

// use this cam for the game
pub fn ortho_setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // setup angle cam, when playing
    // let target = Vec3::new(0.0, 0.75, 0.0);
    let target = Vec3::new(45.9, 0.0, 43.5);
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
    ));
}

// TODO: func to update the map
