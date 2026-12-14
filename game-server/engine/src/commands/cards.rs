use bevy_ecs::prelude::Commands;
use game_protocol::GameEvent;
use hexx::Vec2;

use super::Responses;
use super::utils::get_player_name;
use crate::card::{CardDatabase, CardType};
use crate::deployed::{Occupancy, Position};
use crate::errors::Error;
use crate::map::Map;
use crate::{EventTarget, Player, PlayerId, PlayerNames};

/// play `card` from the player's hand at the world position `pos`
#[allow(clippy::too_many_arguments)]
pub fn play_card(
    player: PlayerId,
    datas: &mut Player,
    card: String,
    pos: Vec2,
    cards: &CardDatabase,
    map: &Map,
    occupancy: &mut Occupancy,
    ecs_commands: &mut Commands,
    names: &PlayerNames,
) -> Result<Responses, Error> {
    // Check the card is one of the first cards of the deck
    datas
        .deck
        .hand_index(&card)
        .ok_or_else(|| Error::CardNotInHand(card.clone()))?;

    // Get card datas
    let (card_id, card_datas) = cards
        .get_id_of(&card)
        .and_then(|id| cards.get_card(id).map(|c| (id, c)))
        .ok_or_else(|| Error::UnknownCard(card.clone()))?;

    // Check player elixir capacity
    if datas.elixir < card_datas.cost {
        return Err(Error::NotEnoughElixir(datas.elixir, card_datas.cost, card_datas.name.clone()));
    }

    // Check the position is on the map
    let position = Position::from_world(pos);
    if !map.contains(position.hex()) {
        return Err(Error::OutOfMap(pos.x, pos.y));
    }

    // TODO: check `position` is inside the player's territory
    // TODO: refuse cells the player has not explored

    // Apply the card
    match card_datas.card_type {
        // TODO: apply the spell effect around `position`
        CardType::Spell { .. } => {}
        CardType::Unit { .. } | CardType::Building { .. } => {
            occupancy.deploy(
                ecs_commands,
                map,
                Some(player),
                card_id,
                &card_datas.card_type,
                position,
            );
        }
    }

    // Update player datas
    datas.deck.cycle(card.clone());
    datas.elixir -= card_datas.cost;

    Ok(vec![(
        EventTarget::All,
        GameEvent::CardPlayed {
            player: get_player_name(names, player),
            card,
            x: pos.x,
            y: pos.y,
        },
    )])
}
