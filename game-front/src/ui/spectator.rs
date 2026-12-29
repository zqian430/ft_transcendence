//! an eliminated player only watches the game: no hand, no orders, and a text that says so

use bevy::prelude::*;

use crate::game_state::{AppState, FrameSet};
use crate::selection::Selection;
use crate::ui::hand::CurrentHand;
use crate::ui::leave_button::LeaveStep;
use crate::ui::shared::{notice, ui_text};
use crate::units::select::select_unit;

/// the box shown where the hand was
#[derive(Component)]
struct SpectatorNotice;

/// run condition: the player is eliminated
pub fn is_spectator(step: Res<LeaveStep>) -> bool {
    matches!(*step, LeaveStep::Leave)
}

/// drops the hand and what was selected. Runs on every frame: game-server can still send a hand
fn drop_hand_and_selection(mut hand: ResMut<CurrentHand>, mut selection: ResMut<Selection>) {
    // only when there is something to drop: a changed hand is drawn again
    if !hand.cards.is_empty() {
        *hand = CurrentHand::default();
    }
    selection.set_if_neq(Selection::Nothing);
}

fn spectator_ui(mut commands: Commands) {
    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            SpectatorNotice,
            Visibility::Hidden,
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(20.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                padding: UiRect::horizontal(Val::Px(16.0)),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|row| {
            row.spawn(notice()).with_children(|panel| {
                for (text, size) in [
                    ("Spectator mode", 20.0),
                    ("You are eliminated: keep watching or leave the game", 16.0),
                ] {
                    panel.spawn((
                        ui_text(text, size, Color::WHITE),
                        TextLayout::justify(Justify::Center),
                    ));
                }
            });
        });
}

fn show_spectator_notice(
    step: Res<LeaveStep>,
    mut notice: Single<&mut Visibility, With<SpectatorNotice>>,
) {
    let wanted = if is_spectator(step) { Visibility::Inherited } else { Visibility::Hidden };
    notice.set_if_neq(wanted);
}

pub struct SpectatorPlugin;

impl Plugin for SpectatorPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::InGame), spectator_ui).add_systems(
            Update,
            (
                drop_hand_and_selection
                    .in_set(FrameSet::Play)
                    .before(select_unit)
                    .run_if(is_spectator),
                show_spectator_notice.in_set(FrameSet::Show),
            ),
        );
    }
}
