use bevy::prelude::*;

#[derive(Component)]
pub struct PerspectiveCam;

#[derive(Component)]
pub struct CamBackground;

// guys use this camera for all the scene outside the game
// they are still there when the player comes from another screen outside the game
pub fn perspective_setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    cameras: Query<(), With<PerspectiveCam>>,
) {
    if !cameras.is_empty() {
        return;
    }
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 50_f32.to_radians(),
            near: 0.1,
            far: 200.0,
            ..default()
        }),
        Transform::from_xyz(0.0, 3.0, 8.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
        PerspectiveCam,
    ));

    commands.spawn((
        CamBackground,
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("model.gltf"))),
    ));
}

/// the light of every scene: created once, never removed
pub fn light_setup(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(1.0, 5.0, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub fn despawn_cam_background(mut commands: Commands, query: Query<Entity, With<CamBackground>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

pub fn despawn_cam(mut commands: Commands, query: Query<Entity, With<PerspectiveCam>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
