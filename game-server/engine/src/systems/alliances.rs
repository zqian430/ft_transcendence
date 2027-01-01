//! cancels the alliances and invitations that are not allowed anymore, and tells the players
//!
//! - a player who is eliminated has no alliance nor invitation
//! - a player in game always keeps an enemy: if not, his most recent alliance is cancelled
//! - an invitation that could not be accepted anymore (same rule) is cancelled

use std::collections::HashMap;

use bevy_ecs::prelude::*;
use game_protocol::{AllianceCancelReason, GameEvent};

use crate::actions::alliance::{can_ally, enemies_left};
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::player::{Names, Player, PlayerId, PlayerNames, Team};

/// removes the alliance between `a` and `b` from both lists
fn remove_alliance(
    all: &mut [Mut<Player>],
    index: &HashMap<PlayerId, usize>,
    a: PlayerId,
    b: PlayerId,
) {
    all[index[&a]].alliances.retain(|&id| id != b);
    all[index[&b]].alliances.retain(|&id| id != a);
}

fn name(names: &PlayerNames, id: PlayerId) -> String {
    names.name_of(id).unwrap_or_default().to_string()
}

fn alliance_events(
    names: &PlayerNames,
    a: PlayerId,
    b: PlayerId,
    reason: AllianceCancelReason,
    alive: &[(PlayerId, Team)],
) -> Vec<OutgoingEvent> {
    let is_alive = |id| alive.iter().any(|(alive_id, _)| *alive_id == id);
    [(a, b), (b, a)]
        .into_iter()
        .map(|(player, other)| {
            let other_name = name(names, other);
            let why = match reason {
                AllianceCancelReason::PlayerEliminated if !is_alive(other) => {
                    format!("{other_name} was eliminated")
                }
                AllianceCancelReason::PlayerEliminated => "you were eliminated".to_string(),
                AllianceCancelReason::NoOpponentLeft => {
                    "a player cannot be allied with every opponent left".to_string()
                }
            };
            OutgoingEvent {
                target: EventTarget::Player(player),
                event: GameEvent::AllianceCancelled {
                    message: format!("alliance with {other_name} cancelled: {why}"),
                    with: other_name,
                    reason,
                },
            }
        })
        .collect()
}

fn invitation_events(
    names: &PlayerNames,
    from: PlayerId,
    to: PlayerId,
    reason: AllianceCancelReason,
    alive: &[(PlayerId, Team)],
) -> Vec<OutgoingEvent> {
    let is_alive = |id| alive.iter().any(|(alive_id, _)| *alive_id == id);
    let (from_name, to_name) = (name(names, from), name(names, to));
    let why = match reason {
        AllianceCancelReason::PlayerEliminated if !is_alive(from) => {
            format!("{from_name} was eliminated")
        }
        AllianceCancelReason::PlayerEliminated => format!("{to_name} was eliminated"),
        AllianceCancelReason::NoOpponentLeft => {
            "accepting it would leave a player allied with every opponent left".to_string()
        }
    };
    [from, to]
        .into_iter()
        .map(|player| OutgoingEvent {
            target: EventTarget::Player(player),
            event: GameEvent::InvitationCancelled {
                from: from_name.clone(),
                to: to_name.clone(),
                reason,
                message: format!("invitation from {from_name} to {to_name} cancelled: {why}"),
            },
        })
        .collect()
}

pub(crate) fn enforce_alliances(
    mut players: Query<&mut Player>,
    names: Res<Names>,
    mut events: ResMut<PendingEvents>,
) {
    let mut all: Vec<Mut<Player>> = players.iter_mut().collect();
    if all
        .iter()
        .all(|p| p.alliances.is_empty() && p.invitations.is_empty())
    {
        return;
    }
    let index: HashMap<PlayerId, usize> = all.iter().enumerate().map(|(i, p)| (p.id, i)).collect();
    let alive: Vec<(PlayerId, Team)> = all
        .iter()
        .filter(|p| !p.eliminated)
        .map(|p| (p.id, p.team))
        .collect();
    let is_alive = |id| alive.iter().any(|(alive_id, _)| *alive_id == id);
    let names = &names.0;
    let mut out: Vec<OutgoingEvent> = Vec::new();

    // Alliances and invitations of the eliminated players
    for i in 0..all.len() {
        let id = all[i].id;
        for ally in all[i].alliances.clone() {
            if !is_alive(id) || !is_alive(ally) {
                remove_alliance(&mut all, &index, id, ally);
                out.extend(alliance_events(
                    names,
                    id,
                    ally,
                    AllianceCancelReason::PlayerEliminated,
                    &alive,
                ));
            }
        }
        for from in all[i].invitations.clone() {
            if !is_alive(id) || !is_alive(from) {
                all[i].invitations.retain(|&p| p != from);
                out.extend(invitation_events(
                    names,
                    from,
                    id,
                    AllianceCancelReason::PlayerEliminated,
                    &alive,
                ));
            }
        }
    }

    // A player in game without enemy left: his most recent alliances are cancelled
    for i in 0..all.len() {
        let id = all[i].id;
        if !is_alive(id) {
            continue;
        }
        while enemies_left(&all[i], None, &alive) == 0 {
            let Some(&ally) = all[i].alliances.last() else {
                break;
            };
            remove_alliance(&mut all, &index, id, ally);
            out.extend(alliance_events(
                names,
                id,
                ally,
                AllianceCancelReason::NoOpponentLeft,
                &alive,
            ));
        }
    }

    // Invitations that could not be accepted anymore
    for i in 0..all.len() {
        let id = all[i].id;
        for from in all[i].invitations.clone() {
            if !can_ally(&all[i], &all[index[&from]], &alive) {
                all[i].invitations.retain(|&p| p != from);
                out.extend(invitation_events(
                    names,
                    from,
                    id,
                    AllianceCancelReason::NoOpponentLeft,
                    &alive,
                ));
            }
        }
    }

    events.0.extend(out);
}
