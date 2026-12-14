use std::collections::VecDeque;

use game_protocol::{Cell, GameEvent};
use hexx::{Hex, Vec2};

use super::utils::get_player_name;
use super::{ActionContext, Responses};
use crate::card::CardType;
use crate::deployed::{MovePath, Position};
use crate::exchange::EventTarget;
use crate::errors::Error;
use crate::map::{Map, move_cost};
use crate::player::{Player, PlayerId};

/// play `card` from the player's hand at the world position `pos`,
/// a unit then walks to the world position `target`
pub fn play_card(
    player: PlayerId,
    datas: &mut Player,
    card: String,
    pos: Vec2,
    target: Vec2,
    ctx: &mut ActionContext,
) -> Result<Responses, Error> {
    let cards = &ctx.cards.0;
    let map = &ctx.map;

    // Check the card is one of the first cards of the deck, with the stats of its level
    let card_datas = datas
        .deck
        .hand_contains_card(&card)
        .cloned()
        .ok_or_else(|| Error::CardNotInHand(card.clone()))?;

    let card_id = cards
        .get_id_of(&card)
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

    // Route of a unit, checked before anything is spent
    let route = match card_datas.card_type {
        CardType::Unit { .. } => Some(unit_route(map, position, target)?),
        _ => None,
    };

    // Apply the card
    match card_datas.card_type {
        // TODO: apply the spell effect around `position`
        CardType::Spell { .. } => {}
        CardType::Unit { .. } | CardType::Building { .. } => {
            let entity = ctx.occupancy.deploy(
                &mut ctx.commands,
                map,
                Some(player),
                card_id,
                &card_datas.card_type,
                position,
            );
            if let (Some(entity), Some(route)) = (entity, route) {
                ctx.commands.entity(entity).insert(route);
            }
        }
    }

    // Update player datas
    datas.deck.cycle(card.clone());
    datas.elixir -= card_datas.cost;

    Ok(vec![(
        EventTarget::All,
        GameEvent::CardPlayed {
            player: get_player_name(&ctx.names.0, player),
            card,
            x: pos.x,
            y: pos.y,
        },
    )])
}

/// fastest route (terrain move costs, no Water) from `start` to the world position `target`
fn unit_route(map: &Map, start: Position, target: Vec2) -> Result<MovePath, Error> {
    let goal = Position::from_world(target);
    if !map.contains(goal.hex()) {
        return Err(Error::OutOfMap(target.x, target.y));
    }

    let mut cells: VecDeque<Hex> = map
        .path(start.hex(), goal.hex(), |cell: &Cell| move_cost(cell.terrain))
        .ok_or(Error::NoPath(target.x, target.y))?
        .into();
    // the path begins with the start cell, where the unit already is
    cells.pop_front();

    Ok(MovePath { cells, goal: target })
}
