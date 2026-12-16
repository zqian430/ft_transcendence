//! tells each player which units and buildings he sees, at the end of each tick
//!
//! a player sees an entity if it belongs to him, a teammate or an ally,
//! or if it stands on a cell currently seen by one of them (around their entities and bases).
//! `KnownEntities` remembers what each client displays, so only the differences are sent

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use bevy_ecs::prelude::*;
use game_protocol::{EntityId, EntityState, EntityUpdate, GameEvent};
use hexx::Hex;

use super::clock::GameClock;
use crate::cards::{Buffs, CardDatabase, CardRef, Cards, Health, Owner, Position};
use crate::constants::{BASE_VISION_RADIUS, UNIT_VISION_RADIUS};
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::map::Map;
use crate::player::{Names, Player, PlayerId, PlayerNames};

/// entities each player currently knows, i.e. what his client displays
#[derive(Resource, Debug, Default)]
pub struct KnownEntities(HashMap<PlayerId, HashSet<Entity>>);

impl KnownEntities {
    pub fn of(&self, player: PlayerId) -> impl Iterator<Item = Entity> + '_ {
        self.0.get(&player).into_iter().flatten().copied()
    }
}

pub(crate) fn entity_id(entity: Entity) -> EntityId {
    entity.to_bits()
}

/// what a player receives about a deployed entity
pub(crate) fn entity_state(
    entity: Entity,
    pos: &Position,
    health: &Health,
    buffs: &Buffs,
    card: &CardRef,
    owner: Option<&Owner>,
    cards: &CardDatabase,
    names: &PlayerNames,
    now: Instant,
) -> EntityState {
    EntityState {
        id: entity_id(entity),
        owner: owner
            .and_then(|owner| names.name_of(owner.0))
            .map(str::to_string),
        card: cards
            .get_card(card.0)
            .map(|card| card.name.clone())
            .unwrap_or_default(),
        x: pos.world().x,
        y: pos.world().y,
        health: health.0,
        buffs: buffs.to_protocol(now),
    }
}

/// players whose entities and vision are shared with `player`: himself, his teammates and his allies
fn friends_of(player: &Player, players: &[(PlayerId, &Player)]) -> HashSet<PlayerId> {
    players
        .iter()
        .filter(|(id, other)| other.team == player.team || player.alliances.contains(id))
        .map(|(id, _)| *id)
        .collect()
}

/// sends to each player the entities that appeared, changed, left his vision or were removed
pub(crate) fn sync_entities(
    mut known: ResMut<KnownEntities>,
    mut events: ResMut<PendingEvents>,
    players: Query<(&PlayerId, &Player)>,
    deployed: Query<(
        Entity,
        Ref<Position>,
        Ref<Health>,
        Ref<Buffs>,
        &CardRef,
        Option<&Owner>,
    )>,
    clock: Res<GameClock>,
    map: Res<Map>,
    cards: Res<Cards>,
    names: Res<Names>,
) {
    let players: Vec<(PlayerId, &Player)> =
        players.iter().map(|(id, player)| (*id, player)).collect();

    // Cells seen by each player alone: around his entities and his base
    let mut seen_by: HashMap<PlayerId, HashSet<Hex>> = HashMap::new();
    let vision_radius: HashMap<PlayerId, u32> = players
        .iter()
        .map(|(id, player)| (*id, player.card_vision_radius()))
        .collect();
    for (_, pos, _, _, _, owner) in &deployed {
        if let Some(owner) = owner {
            let radius = vision_radius
                .get(&owner.0)
                .copied()
                .unwrap_or(UNIT_VISION_RADIUS);
            seen_by
                .entry(owner.0)
                .or_default()
                .extend(pos.hex().range(radius));
        }
    }
    for (id, _) in &players {
        if let Some(&base) = map.bases.get(id.0 as usize) {
            seen_by
                .entry(*id)
                .or_default()
                .extend(base.range(BASE_VISION_RADIUS));
        }
    }

    for &(id, player) in &players {
        // the client does not display the game before the element is chosen
        if player.element.is_none() {
            continue;
        }

        let friends = friends_of(player, &players);
        let visible: HashSet<Hex> = friends
            .iter()
            .filter_map(|friend| seen_by.get(friend))
            .flatten()
            .copied()
            .collect();
        let known = known.0.entry(id).or_default();

        // Entities despawned since the previous tick
        let removed: Vec<Entity> = known
            .iter()
            .copied()
            .filter(|&e| !deployed.contains(e))
            .collect();
        for entity in &removed {
            known.remove(entity);
        }

        let mut appeared = Vec::new();
        let mut updated = Vec::new();
        let mut hidden = Vec::new();
        for (entity, pos, health, buffs, card, owner) in &deployed {
            let is_visible = owner.is_some_and(|owner| friends.contains(&owner.0))
                || visible.contains(&pos.hex());

            match (is_visible, known.contains(&entity)) {
                (true, false) => {
                    known.insert(entity);
                    appeared.push(entity_state(
                        entity, &pos, &health, &buffs, card, owner, &cards.0, &names.0, clock.now,
                    ));
                }
                (true, true) if pos.is_changed() || health.is_changed() || buffs.is_changed() => {
                    updated.push(EntityUpdate {
                        id: entity_id(entity),
                        x: pos.world().x,
                        y: pos.world().y,
                        health: health.0,
                        buffs: buffs.to_protocol(clock.now),
                    })
                }
                (false, true) => {
                    known.remove(&entity);
                    hidden.push(entity_id(entity));
                }
                _ => {}
            }
        }

        let removed = removed.into_iter().map(entity_id).collect::<Vec<_>>();
        let target = EventTarget::Player(id);
        let mut send = |event| events.0.push(OutgoingEvent { target, event });
        if !removed.is_empty() {
            send(GameEvent::EntitiesRemoved { ids: removed });
        }
        if !hidden.is_empty() {
            send(GameEvent::EntitiesHidden { ids: hidden });
        }
        if !appeared.is_empty() {
            send(GameEvent::EntitiesAppeared { entities: appeared });
        }
        if !updated.is_empty() {
            send(GameEvent::EntitiesUpdated { entities: updated });
        }
    }
}
