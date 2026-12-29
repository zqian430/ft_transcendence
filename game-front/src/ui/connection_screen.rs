use bevy::prelude::*;
use crate::network::ConnectionStatus;
use crate::ui::shared::ui_text;

#[derive(Component)]
pub struct StatusText;

pub fn status_ui(mut commands: Commands) {
    commands.spawn((
        ui_text("", 32.0, Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Percent(40.0),
            left: Val::Percent(5.0),
            ..default()
        },
        GlobalZIndex(1),
        StatusText,
    ));
}

pub fn update_status(status: Res<ConnectionStatus>, mut text: Single<&mut Text, With<StatusText>>) {
    if status.is_changed() {
        text.0 = status.0.to_string();
    }
}
