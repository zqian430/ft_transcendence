use bevy::prelude::*;

#[derive(Component)]
pub struct IntroUi;

#[derive(Component)]
pub struct IntroTransition {
    elapsed: f32,
    duration: f32,
}

const INTRO_TRANSITION_SIZE: f32 = 200.0;
const INTRO_TRANSITION_TRAVEL: f32 = 170.0;

pub fn spawn_rect_transition(mut commands: Commands) {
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

pub fn tick_rect_transition(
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

pub fn intro_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("Press a touch..."),
        TextFont::from_font_size(32.0),
        TextColor::WHITE,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(90.0),
            left: Val::Percent(5.0),
            ..default()
        },
        IntroUi,
    ));

    // this is temporary the game logo will be an image
    commands.spawn((
        Text::new("Game title"),
        TextFont::from_font_size(32.0),
        TextColor::WHITE,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(5.0),
            left: Val::Percent(5.0),
            ..default()
        },
        IntroUi,
    ));
}

pub fn despawn_intro_ui(mut commands: Commands, query: Query<Entity, With<IntroUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
