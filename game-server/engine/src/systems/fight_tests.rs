//! tests of the spells, attacks and deaths, on a world without players
//! (owners without a Player are enemies of each other, without element)

use std::sync::Arc;
use std::time::{Duration, Instant};

use bevy_ecs::prelude::*;
use bevy_ecs::system::RunSystemOnce;
use hexx::Hex;

use super::{GameClock, PendingSpells, SpellCast, apply_spells, attack, remove_dead, remove_expired_buffs};
use crate::cards::card::{CardEffect, CardRarity};
use crate::cards::deployed::{Base, Building};
use crate::cards::{AttackCooldown, Buffs, Card, CardType, Effects, Health, MaxHealth, Occupancy, Owner, Position, Reach};
use crate::combat;
use crate::exchange::PendingEvents;
use crate::player::{ElementBonus, Names, PlayerId, PlayerNames};
use game_protocol::{Element, GameEvent};

fn world() -> World {
    let mut world = World::new();
    world.insert_resource(GameClock::new(Instant::now()));
    world.init_resource::<Occupancy>();
    world.init_resource::<PendingSpells>();
    world.init_resource::<PendingEvents>();
    world.insert_resource(Names(Arc::new(PlayerNames(vec!["p0".into(), "p1".into()]))));
    world
}

fn spawn(world: &mut World, owner: u8, hex: Hex, health: u32, damage: u32, reach: (u8, u8), team: CardEffect) -> Entity {
    world
        .spawn((
            Position::at_center(hex),
            Owner(PlayerId(owner)),
            Effects { team, opps: CardEffect { damage, ..Default::default() } },
            Buffs::default(),
            AttackCooldown::default(),
            Health(health),
            MaxHealth(health),
            Reach { range: reach.0, radius: reach.1 },
            Building,
        ))
        .id()
}

fn health(world: &World, entity: Entity) -> Option<u32> {
    world.get::<Health>(entity).map(|health| health.0)
}

fn advance(world: &mut World, by: Duration) {
    let mut clock = world.resource_mut::<GameClock>();
    let now = clock.now + by;
    clock.advance(now);
}

fn spell(team: CardEffect, opps: CardEffect, radius: u8, duration: u8) -> Card {
    Card {
        name: "test spell".into(),
        cost: 1,
        card_type: CardType::Spell { radius, range: 5, duration },
        rarity: CardRarity::Common,
        team_effects: team,
        opps_effects: opps,
    }
}

#[test]
fn attacks_closest_enemy_in_range_then_waits() {
    let mut world = world();
    let archer = spawn(&mut world, 0, Hex::new(0, 0), 50, 10, (3, 0), CardEffect::default());
    let near = spawn(&mut world, 1, Hex::new(2, 0), 50, 0, (1, 0), CardEffect::default());
    let far = spawn(&mut world, 1, Hex::new(3, 0), 50, 0, (1, 0), CardEffect::default());
    let out = spawn(&mut world, 1, Hex::new(5, 0), 50, 0, (1, 0), CardEffect::default());
    let friend = spawn(&mut world, 0, Hex::new(1, 0), 50, 0, (1, 0), CardEffect::default());

    world.run_system_once(attack).unwrap();
    assert_eq!(health(&world, near), Some(40));
    assert_eq!(health(&world, far), Some(50));
    assert_eq!(health(&world, out), Some(50));
    assert_eq!(health(&world, friend), Some(50));
    assert_eq!(health(&world, archer), Some(50));

    // cooldown: no attack before BASE_ATTACK_PERIOD
    advance(&mut world, Duration::from_millis(500));
    world.run_system_once(attack).unwrap();
    assert_eq!(health(&world, near), Some(40));
    advance(&mut world, Duration::from_millis(500));
    world.run_system_once(attack).unwrap();
    assert_eq!(health(&world, near), Some(30));
}

#[test]
fn splash_hits_every_enemy_around_the_target() {
    let mut world = world();
    spawn(&mut world, 0, Hex::new(0, 0), 50, 10, (2, 1), CardEffect::default());
    let target = spawn(&mut world, 1, Hex::new(2, 0), 50, 0, (1, 0), CardEffect::default());
    let next_to = spawn(&mut world, 1, Hex::new(3, 0), 50, 0, (1, 0), CardEffect::default());
    let friend = spawn(&mut world, 0, Hex::new(2, 1), 50, 0, (1, 0), CardEffect::default());

    world.run_system_once(attack).unwrap();
    assert_eq!(health(&world, target), Some(40));
    assert_eq!(health(&world, next_to), Some(40));
    assert_eq!(health(&world, friend), Some(50));
}

#[test]
fn protection_reduces_damage_and_dead_entities_are_removed() {
    let mut world = world();
    spawn(&mut world, 0, Hex::new(0, 0), 50, 20, (1, 0), CardEffect::default());
    let tank = spawn(&mut world, 1, Hex::new(1, 0), 50, 0, (1, 0), CardEffect { protection: 50, ..Default::default() });
    world.run_system_once(attack).unwrap();
    assert_eq!(health(&world, tank), Some(40));

    // the tank leaves, a weak enemy comes in range
    world.entity_mut(tank).despawn();
    let weak = spawn(&mut world, 1, Hex::new(0, 1), 5, 0, (1, 0), CardEffect::default());
    advance(&mut world, Duration::from_secs(1));
    world.run_system_once(attack).unwrap();
    assert_eq!(health(&world, weak), Some(0));
    world.run_system_once(remove_dead).unwrap();
    assert!(world.get_entity(weak).is_err());
}

#[test]
fn spell_damages_enemies_heals_and_buffs_allies_in_radius() {
    let mut world = world();
    let enemy = spawn(&mut world, 1, Hex::new(0, 0), 100, 0, (1, 0), CardEffect::default());
    let far_enemy = spawn(&mut world, 1, Hex::new(3, 0), 100, 0, (1, 0), CardEffect::default());
    let ally = spawn(&mut world, 0, Hex::new(1, 0), 100, 0, (1, 0), CardEffect::default());
    world.get_mut::<Health>(ally).unwrap().0 = 60;

    let card = spell(
        CardEffect { health: 50, speed: 1.5, ..Default::default() },
        CardEffect { damage: 40, ..Default::default() },
        1,
        8,
    );
    world.resource_mut::<PendingSpells>().0.push(SpellCast { caster: PlayerId(0), card, hex: Hex::new(0, 0) });
    world.run_system_once(apply_spells).unwrap();

    assert_eq!(health(&world, enemy), Some(60));
    assert_eq!(health(&world, far_enemy), Some(100));
    assert_eq!(health(&world, ally), Some(100), "heal capped to the max health");
    assert_eq!(world.get::<Buffs>(ally).unwrap().speed(), 1.5);
    assert!(world.get::<Buffs>(enemy).unwrap().0.is_empty(), "opps effects of the spell are not lasting");
    assert!(world.resource::<PendingSpells>().0.is_empty());

    // the buff ends after `duration`
    advance(&mut world, Duration::from_secs(8));
    world.run_system_once(remove_expired_buffs).unwrap();
    assert_eq!(world.get::<Buffs>(ally).unwrap().speed(), 1.0);
}

#[test]
fn element_bonus() {
    let fire = ElementBonus::of(Some(Element::Fire));
    let air = ElementBonus::of(Some(Element::Air));
    let earth = ElementBonus::of(Some(Element::Earth));
    let water = ElementBonus::of(Some(Element::Water));

    assert!(fire.damage_of(40) > 40 && fire.cost_of(4) > 4);
    assert!(air.speed > 1.0 && air.damage_of(40) < 40);
    assert!(earth.protection > 0 && earth.speed < 1.0);
    assert!(water.cost_of(5) < 5 && water.protection < 0);
    assert_eq!(water.cost_of(1), 1, "a card never becomes free");
    assert_eq!(ElementBonus::of(None), ElementBonus::NONE);

    // Earth takes less damage than nothing, Water more
    let effects = Effects { team: CardEffect::default(), opps: CardEffect::default() };
    let buffs = Buffs::default();
    let taken = |bonus| combat::damage_taken(100, combat::protection(&effects, &buffs, bonus));
    assert!(taken(earth) < taken(ElementBonus::NONE));
    assert!(taken(water) > taken(ElementBonus::NONE));
}

#[test]
fn destroyed_base_is_announced() {
    let mut world = world();
    spawn(&mut world, 0, Hex::new(0, 0), 50, 30, (1, 0), CardEffect::default());
    let base = spawn(&mut world, 1, Hex::new(1, 0), 20, 0, (1, 0), CardEffect::default());
    world.entity_mut(base).insert(Base);

    world.run_system_once(attack).unwrap();
    world.run_system_once(remove_dead).unwrap();
    assert!(world.get_entity(base).is_err());
    let events = &world.resource::<PendingEvents>().0;
    assert!(matches!(&events[..], [event] if matches!(&event.event, GameEvent::BaseDestroyed { player } if player == "p1")));
}

#[test]
fn buffs_are_sent_with_their_spell_and_time_left() {
    let mut world = world();
    let ally = spawn(&mut world, 0, Hex::new(0, 0), 100, 0, (1, 0), CardEffect::default());
    let card = spell(CardEffect { protection: 40, ..Default::default() }, CardEffect::default(), 1, 10);
    world.resource_mut::<PendingSpells>().0.push(SpellCast { caster: PlayerId(0), card, hex: Hex::new(0, 0) });
    world.run_system_once(apply_spells).unwrap();

    advance(&mut world, Duration::from_secs(4));
    let now = world.resource::<GameClock>().now;
    let sent = world.get::<Buffs>(ally).unwrap().to_protocol(now);
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].card, "test spell");
    assert!((sent[0].seconds_left - 6.0).abs() < 0.01);
}
