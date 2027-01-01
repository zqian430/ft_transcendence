//! commands sent by the players (cards, card upgrades, elements, alliances)

use bevy_ecs::prelude::*;
use game_protocol::{GameEvent, GameMsg};
use hexx::Vec2;

use crate::actions::{self, ActionContext};
use crate::errors::Error;
use crate::exchange::{
    EventTarget, GameCommand, OutgoingEvent, PendingCommands, PendingEvents, PendingSnapshots,
};
use crate::player::{Player, PlayerId, PlayerNames, Players, Team};
use crate::systems::PlayersToEliminate;

type Responses = Vec<(EventTarget, GameEvent)>;

/// executes every command received since the previous tick
pub(crate) fn apply_commands(
    mut pending: ResMut<PendingCommands>,
    mut events: ResMut<PendingEvents>,
    mut snapshots: ResMut<PendingSnapshots>,
    players: Res<Players>,
    mut to_eliminate: ResMut<PlayersToEliminate>,
    mut ctx: ActionContext,
    mut query: Query<&mut Player>,
) {
    for GameCommand { player, msg } in pending.0.drain(..) {
        // players still in game, read before the datas are borrowed (alliances change between commands)
        let alive: Vec<(PlayerId, Team)> = query
            .iter()
            .filter(|player| !player.eliminated)
            .map(|player| (player.id, player.team))
            .collect();

        // Get player datas, plus the other player's for alliance commands
        let (mut datas, other) = match get_datas(
            &players,
            &ctx.names.0,
            &mut query,
            player,
            alliance_target(&msg),
        ) {
            Ok(datas) => datas,
            Err(err) => {
                events.0.push(error_event(player, err));
                continue;
            }
        };

        // an eliminated player can only watch the game
        if datas.eliminated {
            events.0.push(error_event(player, Error::PlayerEliminated));
            continue;
        }

        let needs_element = !matches!(msg, GameMsg::ChoseElement { .. } | GameMsg::Surrender {});
        if datas.element.is_none() && needs_element {
            events.0.push(error_event(player, Error::ElementNotChose));
            continue;
        }

        let chose_element = matches!(msg, GameMsg::ChoseElement { .. });

        // Execute player command and get response
        let result: Result<Responses, Error> = match (msg, other) {
            (GameMsg::Surrender {}, _) => {
                to_eliminate.0.push((player, None));
                Ok(vec![])
            }
            // handled by the server, the engine has nothing to do
            (GameMsg::LeaveGame {}, _) => Ok(vec![]),
            (GameMsg::ChoseElement { element }, _) => {
                // Check Element is not already chosen
                if datas.element.is_some() {
                    Err(Error::ElementAlreadyChose)
                } else {
                    // Set player Element
                    Ok(vec![(
                        EventTarget::All,
                        actions::chose_element(&ctx.names.0, player, &mut datas, element),
                    )])
                }
            }
            (GameMsg::PlayCard { card, x, y, target }, _) => {
                actions::play_card(player, &mut datas, card, Vec2::new(x, y), target, &mut ctx)
            }
            (GameMsg::UpdateCardsTargets { updates }, _) => {
                for update in updates {
                    if let Err(err) = actions::update_card_target(
                        player,
                        &datas,
                        update.id,
                        update.target,
                        &mut ctx,
                    ) {
                        events.0.push(error_event(player, err));
                    }
                }
                Ok(vec![])
            }
            (GameMsg::UnlockCardUpgrade {}, _) => actions::unlock_card_upgrade(player, &mut datas),
            (GameMsg::UpgradeCard { card }, _) => {
                actions::upgrade_card(player, &mut datas, card, ctx.clock.now)
            }
            (GameMsg::UnlockPassiveTree {}, _) => {
                actions::unlock_passive_tree(player, &mut datas, &ctx.passives.0)
            }
            (GameMsg::UpgradePassive { node }, _) => {
                actions::upgrade_passive(player, &mut datas, &ctx.passives.0, node, ctx.clock.now)
            }

            (GameMsg::RequestAlliance { .. }, Some((other, mut other_datas))) => {
                actions::request_alliance(
                    &ctx.names.0,
                    player,
                    &datas,
                    other,
                    &mut other_datas,
                    &alive,
                )
            }
            (GameMsg::AcceptAlliance { .. }, Some((other, mut other_datas))) => {
                actions::accept_alliance(
                    &ctx.names.0,
                    player,
                    &mut datas,
                    other,
                    &mut other_datas,
                    &ctx.map,
                    &alive,
                )
            }
            (GameMsg::RejectAlliance { .. }, Some((other, _))) => {
                actions::reject_alliance(&ctx.names.0, player, &mut datas, other)
            }
            (GameMsg::BreakAlliance { .. }, Some((other, mut other_datas))) => {
                actions::break_alliance(&ctx.names.0, player, &mut datas, other, &mut other_datas)
            }
            (_, None) => unreachable!("alliance commands always get the other player datas"),
        };

        // Add responses to events queue
        match result {
            Ok(responses) => events.0.extend(
                responses
                    .into_iter()
                    .map(|(target, event)| OutgoingEvent { target, event }),
            ),
            Err(err) => events.0.push(error_event(player, err)),
        }

        // send a snapshot if he chose an element
        if chose_element {
            snapshots.0.push(player);
        }
    }
}

/// name of the player targeted by an alliance command
fn alliance_target(msg: &GameMsg) -> Option<&str> {
    match msg {
        GameMsg::RequestAlliance { to_player: name }
        | GameMsg::AcceptAlliance { from_player: name }
        | GameMsg::RejectAlliance { from_player: name }
        | GameMsg::BreakAlliance { with_player: name } => Some(name),
        _ => None,
    }
}

/// datas of `player`, plus the id and datas of the player named `other` if given
fn get_datas<'a>(
    players: &Players,
    names: &PlayerNames,
    query: &'a mut Query<&mut Player>,
    player: PlayerId,
    other: Option<&str>,
) -> Result<(Mut<'a, Player>, Option<(PlayerId, Mut<'a, Player>)>), Error> {
    let unknown =
        |id: PlayerId| Error::UnknownPlayer(names.name_of(id).unwrap_or_default().to_string());
    let entity_of = |id: PlayerId| {
        players
            .0
            .get(id.0 as usize)
            .copied()
            .ok_or_else(|| unknown(id))
    };
    let entity = entity_of(player)?;

    let Some(other_name) = other else {
        let datas = query.get_mut(entity).map_err(|_| unknown(player))?;
        return Ok((datas, None));
    };

    let other = names
        .id_of(other_name)
        .ok_or_else(|| Error::UnknownPlayer(other_name.to_string()))?;
    if other == player {
        return Err(Error::TargetIsSelf);
    }
    let other_entity = entity_of(other)?;
    let [datas, other_datas] = query
        .get_many_mut([entity, other_entity])
        .map_err(|_| unknown(other))?;
    Ok((datas, Some((other, other_datas))))
}

fn error_event(player: PlayerId, err: Error) -> OutgoingEvent {
    OutgoingEvent {
        target: EventTarget::Player(player),
        event: GameEvent::Error {
            message: err.to_string(),
        },
    }
}
