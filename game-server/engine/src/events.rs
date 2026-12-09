
use bevy_ecs::prelude::{Commands, Query};
use hexx::hex;
use tracing::warn;

use crate::card::CardDatabase;
use crate::constants::HAND_SIZE;
use crate::deployed::{Occupancy, Position};
use crate::map::Map;
use crate::player::Player;
use crate::engine_struct::EventTarget;
use game_protocol::{GameEvent, SpecialGameEvent};

/// name of the card deployed by the robber goblin event, in cards.json
const ROBBER_GOBLIN_CARD: &str = "Robber Goblin";

/// deploy a neutral robber goblin (no owner, no cost) in the middle of the map
pub fn event_robber_goblin(
    cards: &CardDatabase,
    map: &Map,
    occupancy: &mut Occupancy,
    ecs_commands: &mut Commands,
) -> Vec<(EventTarget, GameEvent)> {
    // Center of the map
    let (width, height) = map.get_dimensions();
    let center = Position::at_center(hex(width as i32 / 2, height as i32 / 2));

    // Play robber goblin card
    match cards
        .get_id_of(ROBBER_GOBLIN_CARD)
        .and_then(|id| cards.get_card(id).map(|c| (id, c)))
    {
        Some((card_id, card_datas)) => {
            occupancy.deploy(ecs_commands, map, None, card_id, &card_datas.card_type, center);
        }
        None => warn!("robber goblin event: card {ROBBER_GOBLIN_CARD:?} not found"),
    }

    // Notify players
    vec![(
        EventTarget::All,
        GameEvent::SpecialGameEvent(SpecialGameEvent::RobberGoblin)
    )]
}

pub fn event_picolo_delete_card(player_datas: &mut Query<&mut Player>) -> Vec<(EventTarget, GameEvent)> {
    let mut new_events = vec![(
        EventTarget::All,
        GameEvent::SpecialGameEvent(SpecialGameEvent::PicoloDeleteCard)
    )];

    // Chose the number of card to use
    let nb_cards = rand::random_range(1..=HAND_SIZE/2);

    // Delete nb_cards for each players
    for mut datas in player_datas.iter_mut() {
        let mut card_to_use = Vec::new();

        // Get cards to use
        let mut hand = datas.deck.hand().to_vec();
        if hand.len() <= nb_cards {
        // Not enough cards == use all of them
            card_to_use.extend(hand);

        } else {
            // Add nb_cards random cards to use
            for _ in 0..nb_cards {
                let index = rand::random_range(0..hand.len());
                card_to_use.push(hand.remove(index));
            }
        }

        // Use cards
        for card in card_to_use.iter() {
            datas.deck.cycle(card.name.clone());
        }

        // Notify player
        new_events.push((
            EventTarget::Player(datas.id),
            GameEvent::NewHand { player: datas.name.clone(), cards: datas.deck.get_hand_names() }
        ));
    }

    new_events
}

// TODO
// pub fn event_todo() {
//
// }
