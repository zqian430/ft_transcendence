//! Play a card from the hand: the player chooses a card, then clicks on a map
//! cell to play it there.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use hexx::HexLayout;

use crate::game_state::FrameSet;
use crate::mouse::MapClick;
use crate::network::ToServer;
use crate::selection::Selection;
use crate::ui::chat::is_typing;
use crate::ui::hand::{CurrentHand, HandCard};
use crate::ui::spectator::is_spectator;
use crate::units::select::select_unit;
use game_protocol::{ClientMsg, GameMsg, Target};

/// colour of the outline drawn around the card the player has chosen
const CHOSEN_COLOR: Color = Color::srgb(1.0, 0.85, 0.2);

/// the player clicked on a card of the hand: choose it, or unchoose it when it
/// is already the chosen one
fn choose_card(
    event: On<Activate>,
    cards: Query<&HandCard>,
    hand: Res<CurrentHand>,
    mut selection: ResMut<Selection>,
) {
    let Ok(hand_card) = cards.get(event.entity) else {
        return;
    };
    let Some(name) = hand.cards.get(hand_card.0) else {
        return;
    };
    if *selection == Selection::Card(name.clone()) {
        *selection = Selection::Nothing;
    } else {
        *selection = Selection::Card(name.clone());
    }
}

/// show which card of the hand is chosen: an outline around the chosen card,
/// no outline on the others. Written only when the colour changes because the
/// cards are spawned again at each new hand.
fn show_chosen_card(
    selection: Res<Selection>,
    hand: Res<CurrentHand>,
    mut cards: Query<(&HandCard, &mut Outline)>,
) {
    let chosen = match &*selection {
        Selection::Card(name) => Some(name.as_str()),
        _ => None,
    };
    for (HandCard(index), mut outline) in &mut cards {
        let want = match (chosen, hand.cards.get(*index)) {
            (Some(chosen_name), Some(card_name)) if chosen_name == card_name => CHOSEN_COLOR,
            _ => Color::NONE,
        };
        if outline.color != want {
            outline.color = want;
        }
    }
}

/// the player clicked on the map while a card is chosen: play the card on that
/// cell. A unit stays where it was put until the player sends it somewhere.
pub fn play_card(
    mut clicks: MessageReader<MapClick>,
    mut selection: ResMut<Selection>,
    mut orders: MessageWriter<ToServer>,
) {
    for MapClick(hex) in clicks.read() {
        let Selection::Card(name) = selection.clone() else {
            continue;
        };
        let position = HexLayout::pointy().hex_to_world_pos(*hex);
        orders.write(ToServer(ClientMsg::Game(GameMsg::PlayCard {
            card: name,
            x: position.x,
            y: position.y,
            target: Target::Cell {
                x: position.x,
                y: position.y,
            },
        })));
        *selection = Selection::Nothing;
    }
}

/// Escape cancels the chosen card or unit
fn cancel_selection(
    input: Res<ButtonInput<KeyCode>>,
    mut selection: ResMut<Selection>,
) {
    if input.just_pressed(KeyCode::Escape) {
        selection.set_if_neq(Selection::Nothing);
    }
}

pub struct PlayCardPlugin;

impl Plugin for PlayCardPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(choose_card).add_systems(
            Update,
            (
                // select_unit is first: the click that plays a card must not select a unit too
                (play_card.run_if(not(is_spectator)), cancel_selection.run_if(not(is_typing)))
                    .chain()
                    .after(select_unit)
                    .in_set(FrameSet::Play),
                show_chosen_card.in_set(FrameSet::Show),
            ),
        );
    }
}
