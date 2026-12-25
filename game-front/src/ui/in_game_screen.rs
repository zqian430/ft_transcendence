use bevy::prelude::*;

#[derive(Component)]
pub struct InGameUi;

pub fn in_game_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("i'm in game"),
        TextFont::from_font_size(32.0),
        TextColor::WHITE,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(90.0),
            left: Val::Percent(5.0),
            ..default()
        },
        InGameUi,
    ));
}

pub fn despawn_in_game_ui(mut commands: Commands, query: Query<Entity, With<InGameUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
