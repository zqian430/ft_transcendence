//! units and buildings attacking the enemies in their range, and the death of entities

use bevy_ecs::prelude::*;
use hexx::Hex;

use super::clock::GameClock;
use game_protocol::GameEvent;

use crate::actions::cards::unit_route;
use crate::cards::{
    AttackCooldown, AttackSpeed, Base, Buff, Buffs, CardRef, Cards, Destination, Effects, Engaged,
    Health, MovePath, Occupancy, Owner, Position, Protection, Reach, Unit,
};
use crate::combat::{self, Relations};
use crate::constants::{
    ATTACK_REVEAL_DURATION, BASE_ATTACK_PERIOD, HIT_EFFECT_DURATION, UNIT_DETECTION_EXTRA_RANGE,
};
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::map::Map;
use crate::player::{Names, Player, PlayerId};
use crate::vision::TemporaryVisions;

/// what an attacker needs to know about a possible target
struct Target {
    entity: Entity,
    hex: Hex,
    owner: Option<PlayerId>,
    protection: i32,
}

/// notices the closest living enemy within `range + UNIT_DETECTION_EXTRA_RANGE` cells:
pub(crate) fn engage(
    map: Res<Map>,
    players: Query<&Player>,
    targets: Query<(Entity, &Position, Option<&Owner>, &Health)>,
    units: Query<
        (
            Entity,
            &Position,
            Option<&Owner>,
            &Reach,
            &Effects,
            Option<&Destination>,
            Option<&Engaged>,
            Has<MovePath>,
        ),
        With<Unit>,
    >,
    mut commands: Commands,
) {
    let relations = Relations::new(players.iter());

    for (entity, pos, owner, reach, effects, destination, engaged, has_path) in &units {
        if effects.opps.damage == 0 {
            continue;
        }
        let owner = owner.map(|owner| owner.0);
        let detection = reach.range as u32 + UNIT_DETECTION_EXTRA_RANGE;

        // Closest living enemy it can notice
        let enemy = targets
            .iter()
            .filter(|(_, _, other, health)| {
                health.0 > 0 && relations.are_enemies(owner, other.map(|o| o.0))
            })
            .map(|(target, target_pos, _, _)| {
                (
                    target_pos.hex().unsigned_distance_to(pos.hex()),
                    target,
                    target_pos,
                )
            })
            .filter(|(distance, _, _)| *distance <= detection)
            .min_by_key(|(distance, target, _)| (*distance, *target));

        match enemy {
            // In range: stop and fight
            Some((distance, target, target_pos)) if distance <= reach.range as u32 => {
                let mut unit = commands.entity(entity);
                if has_path {
                    unit.remove::<MovePath>();
                }
                let now = Engaged {
                    target,
                    target_hex: target_pos.hex(),
                };
                if engaged != Some(&now) {
                    unit.insert(now);
                }
            }
            // Noticed but too far: walk to it, new path only if needed
            Some((_, target, target_pos)) => {
                let now = Engaged {
                    target,
                    target_hex: target_pos.hex(),
                };
                if has_path && engaged == Some(&now) {
                    continue;
                }
                if let Ok(route) = unit_route(&map, *pos, target_pos.world()) {
                    commands.entity(entity).insert((route, now));
                }
            }
            // Fight over (or nothing around): back to its destination
            None => {
                if engaged.is_none() {
                    continue;
                }
                let mut unit = commands.entity(entity);
                unit.remove::<Engaged>();
                let route = destination
                    .filter(|destination| destination.0.distance(pos.world()) > 0.01)
                    .and_then(|destination| unit_route(&map, *pos, destination.0).ok());
                match route {
                    Some(route) => unit.insert(route),
                    None => unit.remove::<MovePath>(),
                };
            }
        }
    }
}

/// every entity with damage attacks the closest enemy within its `range`, hitting every enemy
/// within `radius` of it; its owner sees this zone for ATTACK_REVEAL_DURATION
pub(crate) fn attack(
    clock: Res<GameClock>,
    cards: Res<Cards>,
    players: Query<&Player>,
    mut attackers: Query<(
        Entity,
        &Position,
        Option<&Owner>,
        &Reach,
        &Effects,
        &AttackSpeed,
        &Protection,
        &CardRef,
        &mut AttackCooldown,
    )>,
    mut healths: Query<&mut Health>,
    mut buffs: Query<&mut Buffs>,
    mut visions: ResMut<TemporaryVisions>,
) {
    let relations = Relations::new(players.iter());
    let targets: Vec<Target> = attackers
        .iter()
        .map(|(entity, pos, owner, _, _, _, base_protection, _, _)| {
            let owner = owner.map(|owner| owner.0);
            let protection = buffs.get(entity).map_or(base_protection.0, |buffs| {
                combat::protection(base_protection, &buffs, relations.bonus(owner))
            });
            Target {
                entity,
                hex: pos.hex(),
                owner,
                protection,
            }
        })
        .collect();
    let is_alive =
        |healths: &Query<&mut Health>, entity| healths.get(entity).is_ok_and(|health| health.0 > 0);
    // lasting effects given by the hits, applied once every attack is done
    let mut hit_effects: Vec<(Entity, Buff)> = Vec::new();

    for (entity, pos, owner, reach, effects, attack_speed, _, card, mut cooldown) in &mut attackers
    {
        if effects.opps.damage == 0 || cooldown.0.is_some_and(|ready_at| clock.now < ready_at) {
            continue;
        }
        if !is_alive(&healths, entity) {
            continue;
        }
        let owner = owner.map(|owner| owner.0);

        // Closest living enemy in range
        let Some(target) = targets
            .iter()
            .filter(|target| {
                relations.are_enemies(owner, target.owner) && is_alive(&healths, target.entity)
            })
            .map(|target| (target.hex.unsigned_distance_to(pos.hex()), target))
            .filter(|(distance, _)| *distance <= reach.range as u32)
            .min_by_key(|(distance, target)| (*distance, target.entity))
            .map(|(_, target)| target.hex)
        else {
            continue;
        };

        // its owner sees the zone it hits for a while
        if let Some(owner) = owner {
            visions.reveal_zone(
                owner,
                target,
                reach.radius as u32,
                clock.now,
                ATTACK_REVEAL_DURATION,
            );
        }

        // Hit every enemy around the target
        let damage = relations.bonus(owner).damage_of(effects.opps.damage);
        let source = cards
            .0
            .get_card(card.0)
            .map(|card| card.name.clone())
            .unwrap_or_default();
        for victim in targets.iter().filter(|victim| {
            victim.hex.unsigned_distance_to(target) <= reach.radius as u32
                && relations.are_enemies(owner, victim.owner)
        }) {
            if let Ok(mut health) = healths.get_mut(victim.entity) {
                let new_health = health
                    .0
                    .saturating_sub(combat::damage_taken(damage, victim.protection));
                if new_health != health.0 {
                    health.0 = new_health;
                }
            }
            if effects.opps.is_lasting() {
                hit_effects.push((
                    victim.entity,
                    Buff {
                        source: source.clone(),
                        effect: effects.opps.clone(),
                        expires_at: clock.now + HIT_EFFECT_DURATION,
                    },
                ));
            }
        }

        let period = buffs.get(entity).map_or(BASE_ATTACK_PERIOD, |own| {
            combat::attack_period(attack_speed, &own)
        });
        cooldown.0 = Some(clock.now + period);
    }

    for (victim, buff) in hit_effects {
        if let Ok(mut victim_buffs) = buffs.get_mut(victim) {
            victim_buffs.apply(buff);
        }
    }
}

/// despawns the entities without health left, and tells everybody when a base is destroyed
pub(crate) fn remove_dead(
    mut occupancy: ResMut<Occupancy>,
    mut commands: Commands,
    mut events: ResMut<PendingEvents>,
    names: Res<Names>,
    query: Query<(Entity, &Health, &Position, Option<&Owner>, Has<Base>)>,
) {
    for (entity, health, pos, owner, is_base) in &query {
        if health.0 > 0 {
            continue;
        }
        occupancy.despawn(&mut commands, entity, pos);

        if let (true, Some(player)) = (is_base, owner.and_then(|owner| names.0.name_of(owner.0))) {
            events.0.push(OutgoingEvent {
                target: EventTarget::All,
                event: GameEvent::BaseDestroyed {
                    player: player.to_string(),
                },
            });
        }
    }
}
