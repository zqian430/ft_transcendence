use bevy::prelude::*;

#[derive(Component)]
pub struct IntroUi;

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
