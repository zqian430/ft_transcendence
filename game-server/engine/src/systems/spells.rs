//! effects of the spells played during the tick

use std::time::Duration;

use bevy_ecs::prelude::*;
use hexx::Hex;

use super::clock::GameClock;
use crate::cards::{Buff, Buffs, Card, CardType, Health, MaxHealth, Owner, Position, Protection};
use crate::combat::{self, Relations};
use crate::player::{Player, PlayerId};
use crate::vision::TemporaryVisions;

/// a spell played by `caster` on `hex`, applied by `apply_spells` in the same tick
#[derive(Debug)]
pub struct SpellCast {
    pub caster: PlayerId,
    /// the card with the stats of its level
    pub card: Card,
    pub hex: Hex,
}

#[derive(Resource, Debug, Default)]
pub struct PendingSpells(pub Vec<SpellCast>);

/// applies each spell to every entity within its radius, and reveals its zone if it is a vision spell:
pub(crate) fn apply_spells(
    clock: Res<GameClock>,
    mut spells: ResMut<PendingSpells>,
    mut visions: ResMut<TemporaryVisions>,
    players: Query<&Player>,
    mut targets: Query<(
        &Position,
        Option<&Owner>,
        &Protection,
        &MaxHealth,
        &mut Health,
        &mut Buffs,
    )>,
) {
    if spells.0.is_empty() {
        return;
    }
    let relations = Relations::new(players.iter());

    for spell in spells.0.drain(..) {
        let CardType::Spell {
            radius,
            duration,
            reveal,
        } = spell.card.card_type
        else {
            continue;
        };
        if reveal {
            visions.reveal_zone(
                spell.caster,
                spell.hex,
                radius as u32,
                clock.now,
                Duration::from_secs(duration as u64),
            );
        }
        let caster = Some(spell.caster);
        let caster_bonus = relations.bonus(caster);

        for (pos, owner, base_protection, max_health, mut health, mut buffs) in &mut targets {
            if pos.hex().unsigned_distance_to(spell.hex) > radius as u32 {
                continue;
            }
            let owner = owner.map(|owner| owner.0);
            let effect = if relations.are_enemies(caster, owner) {
                &spell.card.opps_effects
            } else {
                &spell.card.team_effects
            };

            // Instant: damage then heal
            if effect.damage > 0 || effect.health > 0 {
                let protection =
                    combat::protection(base_protection, &buffs, relations.bonus(owner));
                let damage =
                    combat::damage_taken(caster_bonus.damage_of(effect.damage), protection);
                let new_health = health
                    .0
                    .saturating_sub(damage)
                    .saturating_add(effect.health)
                    .min(max_health.0);
                if new_health != health.0 {
                    health.0 = new_health;
                }
            }

            // Lasting: protection, speed, attack speed
            if duration > 0 && effect.is_lasting() {
                buffs.apply(Buff {
                    source: spell.card.name.clone(),
                    effect: effect.clone(),
                    expires_at: clock.now + Duration::from_secs(duration as u64),
                });
            }
        }
    }
}

/// removes the buffs that are over
pub(crate) fn remove_expired_buffs(clock: Res<GameClock>, mut query: Query<&mut Buffs>) {
    for mut buffs in &mut query {
        if buffs.0.iter().any(|buff| buff.expires_at <= clock.now) {
            buffs.0.retain(|buff| clock.now < buff.expires_at);
        }
    }
}
