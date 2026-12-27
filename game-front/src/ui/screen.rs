//! what the screens outside the game share

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

const BUTTON_COLOR: Color = Color::srgb(0.8, 0.35, 0.1);

/// covers the whole screen, what is in it is in the middle, from top to bottom
pub fn centered_column() -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        row_gap: Val::Px(16.0),
        ..default()
    }
}

/// the big button; `marker` tells which button it is when the player clicks on it
pub fn spawn_button(parent: &mut ChildSpawnerCommands, marker: impl Component, label: &str) {
    parent
        .spawn((
            marker,
            Button,
            Hovered::default(),
            Node {
                padding: UiRect::axes(Val::Px(64.0), Val::Px(24.0)),
                ..default()
            },
            BackgroundColor(BUTTON_COLOR),
        ))
        .with_children(|button| {
            button.spawn((
                Pickable::IGNORE,
                Text::new(label),
                TextFont::from_font_size(48.0),
                TextColor::WHITE,
            ));
        });
}
