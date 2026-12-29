use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::game_state::AppState;
use crate::state::result::MatchResult;
use crate::ui::shared::{centered_column, spawn_button, ui_text};

#[derive(Component)]
struct BackButton;

fn result_ui(mut commands: Commands, result: Res<MatchResult>) {
    let (title, details) = match *result {
        MatchResult::Won => ("Victory", "You won the game"),
        MatchResult::Lost => ("Defeat", "You lost the game"),
        MatchResult::TimeOver => ("Defeat", "Time is up: everybody loses"),
    };
    commands
        .spawn((
            DespawnOnExit(AppState::Stats),
            centered_column(),
            // keeps the text readable in front of the models
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.6)),
        ))
        .with_children(|screen| {
            screen.spawn(ui_text(title, 72.0, Color::WHITE));
            screen.spawn(ui_text(details, 28.0, Color::WHITE));
            spawn_button(screen, BackButton, "Lobby");
        });
}

fn back_to_lobby(
    event: On<Activate>,
    buttons: Query<(), With<BackButton>>,
    mut next: ResMut<NextState<AppState>>,
) {
    if buttons.contains(event.entity) {
        next.set(AppState::Lobby);
    }
}

pub struct ResultScreenPlugin;

impl Plugin for ResultScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Stats), result_ui).add_observer(back_to_lobby);
    }
}
