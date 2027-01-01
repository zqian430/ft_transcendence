use bevy::prelude::*;

use crate::game_state::AppState;
use crate::ui::shared::ui_text;

#[derive(Component)]
struct IntroTransition {
    elapsed: f32,
    duration: f32,
}

const INTRO_TRANSITION_SIZE: f32 = 200.0;
const INTRO_TRANSITION_TRAVEL: f32 = 170.0;

fn spawn_rect_transition(mut commands: Commands) {
    commands.spawn((
        IntroTransition {
            elapsed: 0.0,
            duration: 1.8,
        },
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(50.0),
            left: Val::Percent(50.0),
            width: Val::VMax(INTRO_TRANSITION_SIZE),
            height: Val::VMax(INTRO_TRANSITION_SIZE),
            ..default()
        },
        BackgroundColor(Color::BLACK),
        UiTransform {
            rotation: Rot2::radians(core::f32::consts::FRAC_PI_4),
            translation: Val2::all(Val::VMax(-(INTRO_TRANSITION_SIZE / 2.0))),
            ..default()
        },
        GlobalZIndex(1000),
    ));
}

fn tick_rect_transition(
    time: Res<Time>,
    mut commands: Commands,
    mut transitions: Query<(Entity, &mut IntroTransition, &mut UiTransform)>,
) {
    for (entity, mut transition, mut transform) in &mut transitions {
        transition.elapsed += time.delta_secs();

        let raw = (transition.elapsed / transition.duration).clamp(0.0, 1.0);
        let t = raw * raw * (3.0 - 2.0 * raw);

        let offset = -(INTRO_TRANSITION_SIZE / 2.0) - INTRO_TRANSITION_TRAVEL * t;
        transform.translation = Val2::all(Val::VMax(offset));

        if raw >= 1.0 {
            commands.entity(entity).despawn();
        }
    }
}

fn intro_ui(mut commands: Commands) {
    commands.spawn((
        ui_text("Press a touch...", 32.0, Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(90.0),
            left: Val::Percent(5.0),
            ..default()
        },
        DespawnOnExit(AppState::Intro),
    ));

    // this is temporary the game logo will be an image
    commands.spawn((
        ui_text("Game title", 32.0, Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(5.0),
            left: Val::Percent(5.0),
            ..default()
        },
        DespawnOnExit(AppState::Intro),
    ));
}

fn leave_intro(input: Res<ButtonInput<KeyCode>>, mut next: ResMut<NextState<AppState>>) {
    if input.get_just_pressed().next().is_some() {
        next.set(AppState::Connection);
    }
}

pub struct IntroScreenPlugin;

impl Plugin for IntroScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Intro), (intro_ui, spawn_rect_transition)).add_systems(
            Update,
            (leave_intro.run_if(in_state(AppState::Intro)), tick_rect_transition),
        );
    }
}
