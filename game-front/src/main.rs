use bevy::asset::AssetMetaCheck;
use bevy::camera::ScalingMode;
use bevy::prelude::*;

mod game_state;
mod state;
mod ui;

use crate::ui::intro_screen::despawn_intro_ui;
use game_state::AppState;
use state::intro::AirChief;
use state::intro::keyboard_input;
use ui::connection_screen::connection_ui;
use ui::intro_screen::intro_ui;
use ui::intro_screen::spawn_rect_transition;
use ui::intro_screen::tick_rect_transition;

fn main() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    meta_check: AssetMetaCheck::Never,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        fit_canvas_to_parent: true,
                        prevent_default_event_handling: false,
                        ..default()
                    }),
                    ..default()
                }),
        )
        .init_state::<AppState>()
        .add_systems(Startup, perspective_setup)
        .add_systems(OnEnter(AppState::Intro), (intro_ui, spawn_rect_transition))
        .add_systems(OnExit(AppState::Intro), despawn_intro_ui)
        .add_systems(Update, keyboard_input.run_if(in_state(AppState::Intro)))
        .add_systems(Update, tick_rect_transition)
        .add_systems(OnEnter(AppState::Connection), connection_ui)
        .run();
}

// use this cam for the game
fn ortho_setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // setup angle cam, when playing
    let target = Vec3::new(0.0, 0.75, 0.0);
    let yaw = 45.0_f32.to_radians();
    let pitch = 35.264_f32.to_radians();
    let dist = 10.0;
    let offset = Vec3::new(
        dist * pitch.cos() * yaw.sin(),
        dist * pitch.sin(),
        dist * pitch.cos() * yaw.cos(),
    );

    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: 15.0,
                min_height: 7.5,
            },
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_translation(offset + target).looking_at(target, Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(1.0, 5.0, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

// guys use this camera for all the scene outside the game
fn perspective_setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Camera3d::default(),
        Projection::Perspective(PerspectiveProjection {
            fov: 50_f32.to_radians(),
            near: 0.1,
            far: 200.0,
            ..default()
        }),
        Transform::from_xyz(0.0, 3.0, 8.0).looking_at(Vec3::new(0.0, 1.0, 0.0), Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(1.0, 5.0, 1.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        AirChief,
        WorldAssetRoot(asset_server.load(GltfAssetLabel::Scene(0).from_asset("model.gltf"))),
    ));
}

fn start_game(mut next: ResMut<NextState<AppState>>) {
    next.set(AppState::SearchGame);
}
