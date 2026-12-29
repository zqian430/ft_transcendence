//! the waiting screen: the player is in the queue

use std::time::Duration;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use game_protocol::{ClientMsg, MatchmakingMsg};

use crate::game_state::AppState;
use crate::network::ToServer;
use crate::ui::shared::{centered_column, clock, spawn_button, ui_text};

#[derive(Component)]
struct CancelButton;

/// the text with the waiting time; holds the moment the player joined the queue
#[derive(Component)]
struct SearchTime(Duration);

// the real clock: the game clock slows down while the browser tab is hidden
fn search_ui(mut commands: Commands, time: Res<Time<Real>>) {
    commands
        .spawn((DespawnOnExit(AppState::SearchGame), centered_column()))
        .with_children(|screen| {
            screen.spawn(ui_text("Searching for players...", 32.0, Color::WHITE));
            screen.spawn((
                SearchTime(time.elapsed()),
                ui_text("0:00", 28.0, Color::WHITE),
            ));
            spawn_button(screen, CancelButton, "Cancel");
        });
}

fn update_search_time(time: Res<Time<Real>>, mut texts: Query<(&SearchTime, &mut Text)>) {
    for (SearchTime(start), mut text) in &mut texts {
        let seconds = (time.elapsed() - *start).as_secs();
        text.set_if_neq(Text(clock(seconds)));
    }
}

/// the lobby comes back when game-server confirms
fn cancel_search(
    event: On<Activate>,
    buttons: Query<(), With<CancelButton>>,
    mut orders: MessageWriter<ToServer>,
) {
    if buttons.contains(event.entity) {
        orders.write(ToServer(ClientMsg::Matchmaking(MatchmakingMsg::LeaveQueue {})));
    }
}

pub struct SearchScreenPlugin;

impl Plugin for SearchScreenPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::SearchGame), search_ui)
            .add_systems(Update, update_search_time.run_if(in_state(AppState::SearchGame)))
            .add_observer(cancel_search);
    }
}
