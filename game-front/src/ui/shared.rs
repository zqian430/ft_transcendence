//! what the screens and the panels of the interface share

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::Button;

/// background of the panels in front of the map
pub const PANEL_COLOR: Color = Color::srgba(0.0, 0.0, 0.0, 0.85);
pub const PANEL_RADIUS: Val = Val::Px(6.0);
/// colour of the less important texts
pub const GREY: Color = Color::srgb(0.75, 0.75, 0.75);

const BUTTON_COLOR: Color = Color::srgb(0.8, 0.35, 0.1);
const SMALL_BUTTON_COLOR: Color = Color::srgb(0.25, 0.28, 0.36);

/// a text; the mouse goes through it, to the button or to the map behind
pub fn ui_text(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (Pickable::IGNORE, Text::new(text), TextFont::from_font_size(size), TextColor(color))
}

/// a small panel in front of the map, with centered lines
pub fn notice() -> impl Bundle {
    (
        Pickable::IGNORE,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(4.0),
            padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
            border_radius: BorderRadius::all(PANEL_RADIUS),
            ..default()
        },
        BackgroundColor(PANEL_COLOR),
    )
}

/// 75 seconds are written "1:15"
pub fn clock(seconds: u64) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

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
        .with_child(ui_text(label, 48.0, Color::WHITE));
}

/// a button on a line of a panel; `marker` as in `spawn_button`
pub fn spawn_small_button(parent: &mut ChildSpawnerCommands, marker: impl Component, label: &str) {
    parent
        .spawn((
            marker,
            Button,
            Hovered::default(),
            Node { padding: UiRect::axes(Val::Px(8.0), Val::Px(2.0)), ..default() },
            BackgroundColor(SMALL_BUTTON_COLOR),
        ))
        .with_child(ui_text(label, 16.0, Color::WHITE));
}
