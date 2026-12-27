use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::game_state::AppState;
use crate::state::result::MatchResult;
use crate::ui::screen::{centered_column, spawn_button};

#[derive(Component)]
pub struct ResultUi;

#[derive(Component)]
pub struct BackButton;

pub fn result_ui(mut commands: Commands, result: Res<MatchResult>) {
    let (title, details) = match *result {
        MatchResult::Won => ("Victory", "You won the game"),
        MatchResult::Lost => ("Defeat", "You lost the game"),
        MatchResult::TimeOver => ("Defeat", "Time is up: everybody loses"),
    };
    commands
        .spawn((
            ResultUi,
            centered_column(),
            // keeps the text readable in front of the models
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        ))
        .with_children(|screen| {
            screen.spawn((Text::new(title), TextFont::from_font_size(72.0), TextColor::WHITE));
            screen.spawn((Text::new(details), TextFont::from_font_size(28.0), TextColor::WHITE));
            spawn_button(screen, BackButton, "Lobby");
        });
}

pub fn back_to_lobby(
    event: On<Activate>,
    buttons: Query<(), With<BackButton>>,
    mut next: ResMut<NextState<AppState>>,
) {
    if buttons.contains(event.entity) {
        next.set(AppState::Lobby);
    }
}

pub fn despawn_result_ui(mut commands: Commands, query: Query<Entity, With<ResultUi>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
