//! units and buildings attacking the enemies in their range, and the death of entities

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use bevy_ecs::prelude::*;
use hexx::Hex;

use super::clock::GameClock;
use super::sync::{KnownEntities, entity_id};
use game_protocol::{Attack, GameEvent, ProductionBoost};

use crate::actions::cards::unit_route;
use crate::cards::{
    AttackCooldown, AttackSpeed, Base, Buff, Buffs, CardRef, Cards, Effects, Engaged, Fleeing,
    Focus, Health, LastHitBy, MovePath, Occupancy, Owner, Position, Protection, Reach, Unit,
};
use crate::combat::{self, Relations};
use crate::constants::{
    ATTACK_REVEAL_DURATION, BASE_ATTACK_PERIOD, BASE_DESTROYED_BOOST_COEFF,
    BASE_DESTROYED_BOOST_DURATION, HIT_EFFECT_DURATION,
};
use crate::exchange::{EventTarget, OutgoingEvent, PendingEvents};
use crate::map::Map;
use crate::player::{ModifierType, Names, Player, PlayerId, StatModifier};
use crate::vision::TemporaryVisions;

/// what an attacker needs to know about a possible target
struct Target {
    entity: Entity,
    hex: Hex,
    owner: Option<PlayerId>,
    protection: i32,
}

/// a unit notices the closest living enemy within `vision_range` cells (`Unit`)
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
            Option<&Focus>,
            Option<&Engaged>,
            Has<MovePath>,
            &Unit,
            Has<Fleeing>,
        ),
        With<Unit>,
    >,
    mut commands: Commands,
) {
    let relations = Relations::new(players.iter());

    for (entity, pos, owner, reach, effects, focus, engaged, has_path, unit, fleeing) in &units {
        if fleeing {
            if !has_path {
                commands.entity(entity).remove::<Fleeing>();
            }
            continue;
        }
        if effects.opps.damage == 0 {
            continue;
        }
        let owner = owner.map(|owner| owner.0);
        let seen = |hex| {
            players
                .iter()
                .find(|player| Some(player.id) == owner)
                .is_some_and(|player| player.visible.contains(&hex))
        };
        let is_enemy = |other: Option<&Owner>, health: &Health| {
            health.0 > 0 && relations.are_enemies(owner, other.map(|o| o.0))
        };
        let distance_to = |target_pos: &Position| target_pos.hex().unsigned_distance_to(pos.hex());

        let enemy = match focus {
            // the hunted enemy, wherever it is; the hunt ends when it is dead, allied or not seen
            Some(Focus::Entity(hunted)) => {
                let hunted = targets
                    .get(*hunted)
                    .ok()
                    .filter(|(_, target_pos, other, health)| {
                        is_enemy(*other, health) && seen(target_pos.hex())
                    });
                let Some((target, target_pos, _, _)) = hunted else {
                    commands
                        .entity(entity)
                        .remove::<(Focus, Engaged, MovePath)>();
                    continue;
                };
                Some((distance_to(target_pos), target, target_pos))
            }
            // closest living enemy it can notice
            _ => targets
                .iter()
                .filter(|(_, _, other, health)| is_enemy(*other, health))
                .map(|(target, target_pos, _, _)| (distance_to(target_pos), target, target_pos))
                .filter(|(distance, _, _)| *distance <= unit.vision_range)
                .min_by_key(|(distance, target, _)| (*distance, *target)),
        };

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
                let route = match focus {
                    Some(Focus::Cell(cell)) if cell.distance(pos.world()) > 0.01 => {
                        unit_route(&map, *pos, *cell).ok()
                    }
                    _ => None,
                };
                match route {
                    Some(route) => unit.insert(route),
                    None => unit.remove::<MovePath>(),
                };
            }
        }
    }
}

/// every entity with damage attacks the closest enemy within its `range`, hitting every enemy
/// within `radius` of it; its owner sees this zone and the line to it for ATTACK_REVEAL_DURATION.
/// each player is told the attacks between two entities he knows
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
        Option<&Focus>,
    )>,
    mut healths: Query<&mut Health>,
    mut buffs: Query<&mut Buffs>,
    mut commands: Commands,
    mut visions: ResMut<TemporaryVisions>,
    known: Res<KnownEntities>,
    mut events: ResMut<PendingEvents>,
) {
    let relations = Relations::new(players.iter());
    let targets: Vec<Target> = attackers
        .iter()
        .map(|(entity, pos, owner, _, _, _, base_protection, _, _, _)| {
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
    let mut last_hits: Vec<(Entity, PlayerId)> = Vec::new();
    // (attacker, main target) of every attack of this tick
    let mut attacks: Vec<(Entity, Entity)> = Vec::new();

    for (entity, pos, owner, reach, effects, attack_speed, _, card, mut cooldown, focus) in
        &mut attackers
    {
        if effects.opps.damage == 0 || cooldown.0.is_some_and(|ready_at| clock.now < ready_at) {
            continue;
        }
        if !is_alive(&healths, entity) {
            continue;
        }
        let owner = owner.map(|owner| owner.0);

        // the enemy it hunts, or the closest living enemy in range
        let hunted = match focus {
            Some(Focus::Entity(hunted)) => Some(*hunted),
            _ => None,
        };
        let Some((main_target, target)) = targets
            .iter()
            .filter(|target| {
                relations.are_enemies(owner, target.owner) && is_alive(&healths, target.entity)
            })
            .filter(|target| hunted.is_none_or(|hunted| target.entity == hunted))
            .map(|target| (target.hex.unsigned_distance_to(pos.hex()), target))
            .filter(|(distance, _)| *distance <= reach.range as u32)
            .min_by_key(|(distance, target)| (*distance, target.entity))
            .map(|(_, target)| (target.entity, target.hex))
        else {
            continue;
        };
        attacks.push((entity, main_target));

        // its owner sees the zone it hits and the cells around the line to it for a while
        if let Some(owner) = owner {
            for cell in pos.hex().line_to(target) {
                visions.reveal_zone(owner, cell, 1, clock.now, ATTACK_REVEAL_DURATION);
            }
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
                    last_hits.extend(owner.map(|owner| (victim.entity, owner)));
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

    for (victim, player) in last_hits {
        commands.entity(victim).insert(LastHitBy(player));
    }
    for (victim, buff) in hit_effects {
        if let Ok(mut victim_buffs) = buffs.get_mut(victim) {
            victim_buffs.apply(buff);
        }
    }
    // never name an entity the player does not see
    for player in &players {
        let seen: Vec<Attack> = attacks
            .iter()
            .filter(|(attacker, target)| {
                known.knows(player.id, *attacker) && known.knows(player.id, *target)
            })
            .map(|&(attacker, target)| Attack {
                attacker: entity_id(attacker),
                target: entity_id(target),
            })
            .collect();
        if !seen.is_empty() {
            events.0.push(OutgoingEvent {
                target: EventTarget::Player(player.id),
                event: GameEvent::Attacks { attacks: seen },
            });
        }
    }
}

/// (player, heir) to eliminate at this tick (base destroyed, surrender...), emptied by eliminate_players;
/// the heir (who destroyed the base) gets the troops of the player, without heir they disappear
#[derive(Resource, Debug, Default)]
pub struct PlayersToEliminate(pub Vec<(PlayerId, Option<PlayerId>)>);

/// despawns the entities without health left, and tells everybody when a base is destroyed:
/// its owner is eliminated
#[allow(clippy::too_many_arguments)]
pub(crate) fn remove_dead(
    clock: Res<GameClock>,
    mut players: Query<&mut Player>,
    mut occupancy: ResMut<Occupancy>,
    mut commands: Commands,
    mut events: ResMut<PendingEvents>,
    mut to_eliminate: ResMut<PlayersToEliminate>,
    names: Res<Names>,
    query: Query<(
        Entity,
        &Health,
        &Position,
        Option<&Owner>,
        Has<Base>,
        Option<&LastHitBy>,
    )>,
) {
    for (entity, health, pos, owner, is_base, last_hit) in &query {
        if health.0 > 0 {
            continue;
        }
        occupancy.despawn(&mut commands, entity, pos);

        // the player who destroys an opponent base gets a carbs boost
        if let (true, Some(LastHitBy(killer))) = (is_base, last_hit) {
            for mut player in &mut players {
                if player.id == *killer {
                    player
                        .stats
                        .add_modifier(base_destroyed_boost(entity, clock.now));
                    events.0.push(OutgoingEvent {
                        target: EventTarget::Player(player.id),
                        event: GameEvent::ProductionBoostStarted(ProductionBoost {
                            multiplier: BASE_DESTROYED_BOOST_COEFF,
                            remaining_secs: BASE_DESTROYED_BOOST_DURATION.as_secs() as u16,
                        }),
                    });
                }
            }
        }

        // the owner of a destroyed base is eliminated by eliminate_players
        if let (true, Some(Owner(base_owner))) = (is_base, owner) {
            to_eliminate
                .0
                .push((*base_owner, last_hit.map(|LastHitBy(killer)| *killer)));
        }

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

/// eliminates the players of PlayersToEliminate: their units and buildings go to their heir, or are removed
pub(crate) fn eliminate_players(
    mut to_eliminate: ResMut<PlayersToEliminate>,
    mut players: Query<&mut Player>,
    entities: Query<(Entity, &Position, &Owner)>,
    mut occupancy: ResMut<Occupancy>,
    mut commands: Commands,
    mut events: ResMut<PendingEvents>,
) {
    if to_eliminate.0.is_empty() {
        return;
    }
    let eliminations: Vec<(PlayerId, Option<PlayerId>)> = to_eliminate.0.drain(..).collect();
    let eliminated_now: HashSet<PlayerId> = eliminations.iter().map(|(id, _)| *id).collect();

    // an heir must still be in the game
    let still_playing: HashSet<PlayerId> = players
        .iter()
        .filter(|player| !player.eliminated && !eliminated_now.contains(&player.id))
        .map(|player| player.id)
        .collect();
    let heirs: HashMap<PlayerId, PlayerId> = eliminations
        .iter()
        .filter_map(|&(id, heir)| Some((id, heir.filter(|heir| still_playing.contains(heir))?)))
        .collect();

    // their alliances and invitations are cancelled by enforce_alliances
    for mut eliminated_player in players
        .iter_mut()
        .filter(|player| eliminated_now.contains(&player.id))
    {
        if eliminated_player.eliminated {
            continue;
        }
        eliminated_player.eliminated = true;
        events.0.push(OutgoingEvent {
            target: EventTarget::All,
            event: GameEvent::PlayerEliminated {
                player: eliminated_player.name.clone(),
            },
        });
    }
    for (entity, position, owner) in &entities {
        if !eliminated_now.contains(&owner.0) {
            continue;
        }
        match heirs.get(&owner.0) {
            Some(&heir) => {
                commands.entity(entity).insert(Owner(heir));
            }
            None => occupancy.despawn(&mut commands, entity, position),
        }
    }
}

/// carbs boost given for the destruction of the base `base`
fn base_destroyed_boost(base: Entity, now: Instant) -> StatModifier {
    StatModifier {
        source: ModifierType::Temporary(format!("base {}", base.to_bits())),
        carbs_multiplier: BASE_DESTROYED_BOOST_COEFF,
        damage_reduction: 0.0,
        carbs_flat_bonus: 0.0,
        max_carbs_bonus: 0.0,
        vision_bonus: 0,
        expires_at: Some(now + BASE_DESTROYED_BOOST_DURATION),
    }
}
