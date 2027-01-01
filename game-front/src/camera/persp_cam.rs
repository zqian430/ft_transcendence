use bevy::prelude::*;

use crate::game_state::AppState;

#[derive(Component)]
struct PerspectiveCam;

#[derive(Component)]
pub struct CamBackground;

// guys use this camera for all the scene outside the game
// they are still there when the player comes from another screen outside the game
fn perspective_setup(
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
        DespawnOnEnter(AppState::InGame),
    ));

    commands.spawn((
        CamBackground,
        DespawnOnEnter(AppState::InGame),
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("model.gltf"))),
    ));
}

/// the light of every scene: created once, never removed
fn light_setup(mut commands: Commands) {
    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(1.0, 5.0, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

pub struct PerspCamPlugin;

impl Plugin for PerspCamPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, (perspective_setup, light_setup))
            .add_systems(OnEnter(AppState::Lobby), perspective_setup)
            .add_systems(OnEnter(AppState::Stats), perspective_setup);
    }
}
