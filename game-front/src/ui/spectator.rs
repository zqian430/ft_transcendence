//! an eliminated player only watches the game: no hand, no orders, and a text that says so

use bevy::prelude::*;

use crate::parse_map::CurrentHand;
use crate::selection::Selection;
use crate::ui::in_game_screen::InGameUi;
use crate::ui::leave_button::LeaveStep;

/// the box shown where the hand was
#[derive(Component)]
pub struct SpectatorNotice;

/// run condition: the player is eliminated
pub fn is_spectator(step: Res<LeaveStep>) -> bool {
    matches!(*step, LeaveStep::Leave)
}

/// drops the hand and what was selected. Runs on every frame: game-server can still send a hand
pub fn drop_hand_and_selection(mut hand: ResMut<CurrentHand>, mut selection: ResMut<Selection>) {
    // only when there is something to drop: a changed hand is drawn again
    if !hand.cards.is_empty() {
        *hand = CurrentHand::default();
    }
    selection.set_if_neq(Selection::Nothing);
}

pub fn spectator_ui(mut commands: Commands) {
    commands
        .spawn((
            InGameUi,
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
            row.spawn((
                Pickable::IGNORE,
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    row_gap: Val::Px(4.0),
                    padding: UiRect::axes(Val::Px(12.0), Val::Px(8.0)),
                    border_radius: BorderRadius::all(Val::Px(6.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.85)),
            ))
            .with_children(|panel| {
                for (text, size) in [
                    ("Spectator mode", 20.0),
                    ("You are eliminated: keep watching or leave the game", 16.0),
                ] {
                    panel.spawn((
                        Pickable::IGNORE,
                        Text::new(text),
                        TextFont::from_font_size(size),
                        TextColor::WHITE,
                        TextLayout::justify(Justify::Center),
                    ));
                }
            });
        });
}

pub fn show_spectator_notice(
    step: Res<LeaveStep>,
    mut notice: Single<&mut Visibility, With<SpectatorNotice>>,
) {
    let wanted = if is_spectator(step) { Visibility::Inherited } else { Visibility::Hidden };
    notice.set_if_neq(wanted);
}
