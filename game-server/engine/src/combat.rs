//! stats of the deployed entities during a fight, from three sources:
//! the effects of their card, their buffs (spells) and the element of their owner

use std::collections::HashMap;
use std::time::Duration;

use crate::cards::{AttackSpeed, Buffs, Protection, Unit};
use crate::constants::{BASE_ATTACK_PERIOD, MAX_PROTECTION, MIN_ATTACK_SPEED, MIN_PROTECTION};
use crate::player::{ElementBonus, Player, PlayerId, Team};

/// teams, alliances and element of every player, built from the players at each tick
pub struct Relations {
    players: HashMap<PlayerId, (Team, Vec<PlayerId>, ElementBonus)>,
}

impl Relations {
    pub fn new<'a>(players: impl Iterator<Item = &'a Player>) -> Self {
        Self {
            players: players
                .map(|player| {
                    (
                        player.id,
                        (
                            player.team,
                            player.alliances.clone(),
                            player.element_bonus(),
                        ),
                    )
                })
                .collect(),
        }
    }

    /// neutral entities (game events, no owner) fight everybody, but not each other
    pub fn are_enemies(&self, a: Option<PlayerId>, b: Option<PlayerId>) -> bool {
        let (Some(a), Some(b)) = (a, b) else {
            return a.is_some() || b.is_some();
        };
        match (self.players.get(&a), self.players.get(&b)) {
            (Some((team_a, allies_a, _)), Some((team_b, allies_b, _))) => {
                team_a != team_b && !allies_a.contains(&b) && !allies_b.contains(&a)
            }
            _ => a != b,
        }
    }

    pub fn bonus(&self, owner: Option<PlayerId>) -> ElementBonus {
        owner
            .and_then(|owner| self.players.get(&owner))
            .map_or(ElementBonus::NONE, |(_, _, bonus)| *bonus)
    }
}

/// movement speed of a unit: base speed of its card, buffs and malus, element of its owner
pub fn speed(unit: &Unit, buffs: &Buffs, bonus: ElementBonus) -> f32 {
    (unit.speed * buffs.speed() * bonus.speed).max(0.0)
}

/// time between two attacks: base attack speed of its card, buffs and malus
pub fn attack_period(attack_speed: &AttackSpeed, buffs: &Buffs) -> Duration {
    let attack_speed = (attack_speed.0 * buffs.attack_speed()).max(MIN_ATTACK_SPEED);
    BASE_ATTACK_PERIOD.div_f32(attack_speed)
}

/// percent of the damage taken that is ignored: base protection of its card, buffs and malus,
/// element of its owner
pub fn protection(protection: &Protection, buffs: &Buffs, bonus: ElementBonus) -> i32 {
    (protection.0 + buffs.protection() + bonus.protection).clamp(MIN_PROTECTION, MAX_PROTECTION)
}

/// damage really taken by an entity with this protection
pub fn damage_taken(damage: u32, protection: i32) -> u32 {
    (damage as i64 * (100 - protection as i64) / 100).max(0) as u32
}
