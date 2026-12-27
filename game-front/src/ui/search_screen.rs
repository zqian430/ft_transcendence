//! the waiting screen: the player is in the queue

use std::time::Duration;

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use game_protocol::{ClientMsg, MatchmakingMsg};

use crate::game_state::AppState;
use crate::network::ToServer;
use crate::ui::screen::{centered_column, spawn_button};

#[derive(Component)]
pub struct CancelButton;

/// the text with the waiting time; holds the moment the player joined the queue
#[derive(Component)]
pub struct SearchTime(Duration);

// the real clock: the game clock slows down while the browser tab is hidden
pub fn search_ui(mut commands: Commands, time: Res<Time<Real>>) {
    commands
        .spawn((DespawnOnExit(AppState::SearchGame), centered_column()))
        .with_children(|screen| {
            screen.spawn((
                Text::new("Searching for players..."),
                TextFont::from_font_size(32.0),
                TextColor::WHITE,
            ));
            screen.spawn((
                SearchTime(time.elapsed()),
                Text::new("0:00"),
                TextFont::from_font_size(28.0),
                TextColor::WHITE,
            ));
            spawn_button(screen, CancelButton, "Cancel");
        });
}

pub fn update_search_time(time: Res<Time<Real>>, mut texts: Query<(&SearchTime, &mut Text)>) {
    for (SearchTime(start), mut text) in &mut texts {
        let seconds = (time.elapsed() - *start).as_secs();
        text.set_if_neq(Text(format!("{}:{:02}", seconds / 60, seconds % 60)));
    }
}

/// the lobby comes back when game-server confirms
pub fn cancel_search(
    event: On<Activate>,
    buttons: Query<(), With<CancelButton>>,
    mut orders: MessageWriter<ToServer>,
) {
    if buttons.contains(event.entity) {
        orders.write(ToServer(ClientMsg::Matchmaking(MatchmakingMsg::LeaveQueue {})));
    }
}
