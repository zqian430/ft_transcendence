//! units and buildings attacking the enemies in their range, and the death of entities

use bevy_ecs::prelude::*;
use hexx::Hex;

use super::clock::GameClock;
use game_protocol::GameEvent;

use crate::cards::{AttackCooldown, Base, Buffs, Effects, Health, Occupancy, Owner, Position, Reach};
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::combat::{self, Relations};
use crate::player::{Names, Player, PlayerId};

/// what an attacker needs to know about a possible target
struct Target {
    entity: Entity,
    hex: Hex,
    owner: Option<PlayerId>,
    protection: i32,
}

/// every entity with damage attacks the closest enemy within its `range`,
/// hitting every enemy within `radius` of it, then waits for its attack period
pub(crate) fn attack(
    clock: Res<GameClock>,
    players: Query<&Player>,
    mut attackers: Query<(Entity, &Position, Option<&Owner>, &Reach, &Effects, &Buffs, &mut AttackCooldown)>,
    mut healths: Query<&mut Health>,
) {
    let relations = Relations::new(players.iter());
    let targets: Vec<Target> = attackers
        .iter()
        .map(|(entity, pos, owner, _, effects, buffs, _)| {
            let owner = owner.map(|owner| owner.0);
            Target {
                entity,
                hex: pos.hex(),
                owner,
                protection: combat::protection(effects, buffs, relations.bonus(owner)),
            }
        })
        .collect();
    let is_alive = |healths: &Query<&mut Health>, entity| healths.get(entity).is_ok_and(|health| health.0 > 0);

    for (entity, pos, owner, reach, effects, buffs, mut cooldown) in &mut attackers {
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
            .filter(|target| relations.are_enemies(owner, target.owner) && is_alive(&healths, target.entity))
            .map(|target| (target.hex.unsigned_distance_to(pos.hex()), target))
            .filter(|(distance, _)| *distance <= reach.range as u32)
            .min_by_key(|(distance, target)| (*distance, target.entity))
            .map(|(_, target)| target.hex)
        else {
            continue;
        };

        // Hit every enemy around the target
        let damage = relations.bonus(owner).damage_of(effects.opps.damage);
        for victim in targets.iter().filter(|victim| {
            victim.hex.unsigned_distance_to(target) <= reach.radius as u32
                && relations.are_enemies(owner, victim.owner)
        }) {
            if let Ok(mut health) = healths.get_mut(victim.entity) {
                let new_health = health.0.saturating_sub(combat::damage_taken(damage, victim.protection));
                if new_health != health.0 {
                    health.0 = new_health;
                }
            }
        }
        cooldown.0 = Some(clock.now + combat::attack_period(effects, buffs));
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
                event: GameEvent::BaseDestroyed { player: player.to_string() },
            });
        }
    }
}
