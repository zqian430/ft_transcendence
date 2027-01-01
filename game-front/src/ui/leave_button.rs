//! the button in the corner of the map: "Surrender", then "Leave the game" once eliminated.
//! game-server only lets an eliminated player leave: the player has to surrender first

use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};
use game_protocol::{ClientMsg, GameEvent, GameMsg, ServerMsg};

use crate::game_state::{AppState, FrameSet};
use crate::network::{FromServer, ToServer};
use crate::players::{OtherPlayers, receive_players};
use crate::ui::shared::ui_text;

/// how long the player has to confirm that they surrender
const CONFIRM_SECONDS: f32 = 4.0;

/// what the next click on the button does
#[derive(Resource, Default)]
pub enum LeaveStep {
    #[default]
    AskConfirmation,
    /// a wrong click must not lose the game: a second one is needed before the timer ends
    Surrender(Timer),
    /// the player is eliminated and only watches the game
    Leave,
}

impl LeaveStep {
    fn label(&self) -> &'static str {
        match self {
            LeaveStep::AskConfirmation => "Surrender",
            LeaveStep::Surrender(_) => "Click again to surrender",
            LeaveStep::Leave => "Leave the game",
        }
    }
}

#[derive(Component)]
struct LeaveButton;

#[derive(Component)]
struct LeaveText;

fn leave_button_ui(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            LeaveButton,
            Button,
            Hovered::default(),
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(12.0),
                right: Val::Px(12.0),
                padding: UiRect::axes(Val::Px(16.0), Val::Px(8.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.35, 0.05, 0.05, 0.9)),
        ))
        .with_children(|button| {
            button.spawn((
                LeaveText,
                ui_text("", 20.0, Color::WHITE),
            ));
        });
}

/// is the player eliminated? The snapshot tells it at the start and after a reload of the page
fn receive_elimination(
    mut messages: MessageReader<FromServer>,
    players: Res<OtherPlayers>,
    mut step: ResMut<LeaveStep>,
) {
    for FromServer(message) in messages.read() {
        match message {
            ServerMsg::Game(GameEvent::Snapshot { eliminated, .. }) => {
                *step = if *eliminated { LeaveStep::Leave } else { LeaveStep::default() };
            }
            // sent for every player of the game
            ServerMsg::Game(GameEvent::PlayerEliminated { player }) if !players.contains(player) => {
                *step = LeaveStep::Leave;
            }
            _ => {}
        }
    }
}

/// forgets the first click after a few seconds, and keeps the text up to date
fn update_leave_button(
    time: Res<Time<Real>>,
    mut step: ResMut<LeaveStep>,
    mut text: Single<&mut Text, With<LeaveText>>,
) {
    if let LeaveStep::Surrender(timer) = &mut *step
        && timer.tick(time.delta()).is_finished()
    {
        *step = LeaveStep::default();
    }
    if text.0 != step.label() {
        text.0 = step.label().to_string();
    }
}

fn surrender_or_leave(
    event: On<Activate>,
    buttons: Query<(), With<LeaveButton>>,
    mut step: ResMut<LeaveStep>,
    mut orders: MessageWriter<ToServer>,
    mut next: ResMut<NextState<AppState>>,
) {
    if !buttons.contains(event.entity) {
        return;
    }
    match *step {
        LeaveStep::AskConfirmation => {
            *step = LeaveStep::Surrender(Timer::from_seconds(CONFIRM_SECONDS, TimerMode::Once));
        }
        // game-server answers with PlayerEliminated, or GameOver if only one team is left
        LeaveStep::Surrender(_) => {
            orders.write(ToServer(ClientMsg::Game(GameMsg::Surrender {})));
            *step = LeaveStep::default();
        }
        // game-server does not answer: the lobby opens at once
        LeaveStep::Leave => {
            orders.write(ToServer(ClientMsg::Game(GameMsg::LeaveGame {})));
            next.set(AppState::Lobby);
        }
    }
}

pub struct LeaveButtonPlugin;

impl Plugin for LeaveButtonPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LeaveStep>()
            .add_systems(OnEnter(AppState::InGame), leave_button_ui)
            .add_systems(
                Update,
                (
                    receive_elimination.in_set(FrameSet::Receive).after(receive_players),
                    update_leave_button.in_set(FrameSet::Show),
                ),
            )
            .add_observer(surrender_or_leave);
    }
}
