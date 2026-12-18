use bevy::prelude::*;

#[derive(Component)]
pub struct LobbyUi;

pub fn lobby_ui(mut commands: Commands) {
    commands.spawn((
        Text::new("lobbyyyyyyyy"),
        TextFont::from_font_size(32.0),
        TextColor::WHITE,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(15.0),
            left: Val::Percent(5.0),
            ..default()
        },
        LobbyUi,
    ));
}

pub fn despawn_lobby_ui(mut commands: Commands, query: Query<Entity, With<LobbyUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
