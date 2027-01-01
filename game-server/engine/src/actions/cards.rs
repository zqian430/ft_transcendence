use std::collections::{HashSet, VecDeque};
use std::time::Duration;

use bevy_ecs::prelude::{Entity, Has, Query};
use game_protocol::{Cell, CellTerrain, EntityId, GameEvent, Target};
use hexx::{Hex, Vec2};

use super::utils::get_player_name;
use super::{ActionContext, Responses};
use crate::cards::{Card, CardType, Engaged, Fleeing, Focus, MovePath, Owner, Position, Unit};
use crate::errors::Error;
use crate::exchange::EventTarget;
use crate::map::{Map, move_cost};
use crate::player::{Player, PlayerId};
use crate::systems::SpellCast;

/// play `card` from the player's hand at the world position `pos`,
/// a unit then goes to its `target`: a world position, or an enemy to hunt
pub fn play_card(
    player: PlayerId,
    datas: &mut Player,
    card: String,
    pos: Vec2,
    target: Target,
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

    // Check player carbs capacity, the cost depends on his element
    let cost = datas.element_bonus().cost_of(card_datas.cost);
    if !datas.can_pay_carbs(cost) {
        return Err(Error::NotEnoughCarbs(
            datas.convert_carbs_for_client(),
            cost,
            card_datas.name.clone(),
        ));
    }

    // Check the position is on the map
    let position = Position::from_world(pos);
    if !map.contains(position.hex()) {
        return Err(Error::OutOfMap(pos.x, pos.y));
    }

    check_placement(player, &card_datas, position, pos, ctx)?;

    // Focus and route of a unit, checked before anything is spent
    let focus = match card_datas.card_type {
        CardType::Unit { .. } => Some(focus_of(&datas.visible, &ctx.deployed, target)?),
        _ => None,
    };
    let route = match focus {
        Some(Focus::Cell(cell)) => Some(unit_route(map, position, cell)?),
        _ => None,
    };

    // Apply the card
    let mut responses = Vec::new();
    let player_name = get_player_name(&ctx.names.0, player);
    match card_datas.card_type {
        // applied to the entities around `position` by the apply_spells system, after its delay
        CardType::Spell {
            radius,
            duration,
            reveal,
            delay,
        } => {
            let delay = Duration::from_secs(delay as u64);
            ctx.spells.0.push(SpellCast {
                caster: player,
                card: card_datas.clone(),
                hex: position.hex(),
                effect_at: ctx.clock.now + delay,
            });
            // the caster sees the zone from now until the end of the effect
            if reveal {
                ctx.visions.reveal_zone(
                    player,
                    position.hex(),
                    radius as u32,
                    ctx.clock.now,
                    delay + Duration::from_secs(duration as u64),
                );
            }
            // everybody is warned of a delayed spell
            if !delay.is_zero() {
                responses.push((
                    EventTarget::All,
                    GameEvent::SpellIncoming {
                        player: player_name.clone(),
                        card: card.clone(),
                        x: pos.x,
                        y: pos.y,
                        radius,
                        in_secs: delay.as_secs() as u8,
                    },
                ));
            }
        }
        CardType::Unit { .. } | CardType::Building { .. } => {
            let entity = ctx.occupancy.deploy(
                &mut ctx.commands,
                map,
                Some(player),
                card_id,
                &card_datas,
                position,
            );
            if let (Some(entity), Some(focus)) = (entity, focus) {
                ctx.commands.entity(entity).insert(focus);
                if let Some(route) = route {
                    ctx.commands.entity(entity).insert(route);
                }
            }
        }
    }

    // Update player datas
    datas.deck.cycle(card.clone());
    datas.pay_carbs(cost);

    responses.insert(
        0,
        (
            EventTarget::All,
            GameEvent::CardPlayed {
                player: player_name,
                card,
                x: pos.x,
                y: pos.y,
            },
        ),
    );
    // the next card of the deck came in the hand
    responses.push((EventTarget::Player(player), datas.new_hand_event()));
    responses.push((EventTarget::Player(player), datas.carbs_changed_event()));
    Ok(responses)
}

/// gives the unit `id` of `player` a new `target`: it leaves the fight and walks there,
/// or hunts the enemy (it must be seen by the player)
pub fn update_card_target(
    player: PlayerId,
    datas: &Player,
    id: EntityId,
    target: Target,
    ctx: &mut ActionContext,
) -> Result<Responses, Error> {
    // Check the entity exists (not dead) and belongs to the player
    let entity = Entity::try_from_bits(id).ok_or(Error::UnknownEntity(id))?;
    let (owner, position, is_unit) = ctx
        .deployed
        .get(entity)
        .map_err(|_| Error::UnknownEntity(id))?;
    if owner.is_none_or(|owner| owner.0 != player) {
        return Err(Error::NotYourEntity(id));
    }
    if !is_unit {
        return Err(Error::NotAUnit(id));
    }

    let focus = focus_of(&datas.visible, &ctx.deployed, target)?;
    match focus {
        // new route from its current position, the unit obeys without noticing the enemies
        Focus::Cell(cell) => {
            let route = unit_route(&ctx.map, *position, cell)?;
            ctx.commands
                .entity(entity)
                .insert((route, focus, Fleeing))
                .remove::<Engaged>();
        }
        // the engage system leads it to the enemy at the next tick
        Focus::Entity(_) => {
            ctx.commands
                .entity(entity)
                .insert(focus)
                .remove::<(Engaged, Fleeing, MovePath)>();
        }
    }
    Ok(vec![])
}

/// what a unit is sent to do, an enemy being a deployed entity on a cell `visible` by the player
/// (an ally is dropped by the engage system)
fn focus_of(
    visible: &HashSet<Hex>,
    deployed: &Query<(Option<&Owner>, &Position, Has<Unit>)>,
    target: Target,
) -> Result<Focus, Error> {
    match target {
        Target::Cell { x, y } => Ok(Focus::Cell(Vec2::new(x, y))),
        Target::Entity { id } => {
            let entity = Entity::try_from_bits(id).ok_or(Error::UnknownEntity(id))?;
            let (_, position, _) = deployed.get(entity).map_err(|_| Error::UnknownEntity(id))?;
            if !visible.contains(&position.hex()) {
                return Err(Error::UnknownEntity(id));
            }
            Ok(Focus::Entity(entity))
        }
    }
}

/// where a card can be played (never on Water):
fn check_placement(
    player: PlayerId,
    card: &Card,
    position: Position,
    pos: Vec2,
    ctx: &ActionContext,
) -> Result<(), Error> {
    let hex = position.hex();

    if !ctx.territory.is_owned_by(hex, player) {
        // a reveal spell can be played anywhere
        let needs_territory = match card.card_type {
            CardType::Spell { reveal, .. } => !reveal,
            _ => true,
        };
        if needs_territory {
            return Err(Error::NotYourTerritory(pos.x, pos.y));
        }
    }

    if ctx
        .map
        .get_cell(hex)
        .is_some_and(|cell| cell.terrain == CellTerrain::Water)
    {
        return Err(Error::CannotPlaceOnWater(pos.x, pos.y));
    }
    if matches!(card.card_type, CardType::Building { .. }) {
        if ctx.occupancy.has_building(hex) {
            return Err(Error::CellOccupied(pos.x, pos.y));
        }
        if ctx
            .map
            .get_cell(hex)
            .is_some_and(|cell| matches!(cell.terrain, CellTerrain::Mountain | CellTerrain::Mud))
        {
            return Err(Error::BuildingTerrain(pos.x, pos.y));
        }
    }
    Ok(())
}

/// fastest route (terrain move costs, no Water) from `start` to the world position `target`
pub(crate) fn unit_route(map: &Map, start: Position, target: Vec2) -> Result<MovePath, Error> {
    let goal = Position::from_world(target);
    if !map.contains(goal.hex()) {
        return Err(Error::OutOfMap(target.x, target.y));
    }

    let mut cells: VecDeque<Hex> = map
        .path(start.hex(), goal.hex(), |cell: &Cell| {
            move_cost(cell.terrain)
        })
        .ok_or(Error::NoPath(target.x, target.y))?
        .into();
    // the path begins with the start cell, where the unit already is
    cells.pop_front();

    Ok(MovePath {
        cells,
        goal: target,
    })
}
