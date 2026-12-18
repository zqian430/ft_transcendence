use bevy::prelude::*;

#[derive(Component)]
pub struct ConnectionUi;

pub fn connection_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("Create an account"),
        TextFont::from_font_size(32.0),
        TextColor::WHITE,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(15.0),
            left: Val::Percent(5.0),
            ..default()
        },
        ConnectionUi,
    ));
}

pub fn despawn_connection_ui(mut commands: Commands, query: Query<Entity, With<ConnectionUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
