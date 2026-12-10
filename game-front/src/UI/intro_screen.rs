use bevy::prelude::*;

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
    ));
}
