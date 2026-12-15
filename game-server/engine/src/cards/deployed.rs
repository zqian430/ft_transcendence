use std::collections::{HashMap, VecDeque};
use std::time::Instant;

use bevy_ecs::prelude::*;
use game_protocol::BuffState;
use hexx::{Hex, Vec2};

use super::card::{Card, CardEffect, CardId, CardType};
use crate::map::Map;
use crate::map::coords::{hex_norm, hex_to_world, world_to_hex};
use crate::player::PlayerId;

/// precise position of a deployed card, plus the hex that contains it
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Position {
    // private: `hex` must always be the hex containing `world`
    hex: Hex,
    world: Vec2,
}

impl Position {
    /// center of `hex`
    pub fn at_center(hex: Hex) -> Self {
        Self {
            hex,
            world: hex_to_world(hex),
        }
    }

    /// any world position, the hex is computed from it
    pub fn from_world(world: Vec2) -> Self {
        Self {
            hex: world_to_hex(world),
            world,
        }
    }

    pub fn hex(&self) -> Hex {
        self.hex
    }

    pub fn world(&self) -> Vec2 {
        self.world
    }

    /// offset from the center of its hex ((0, 0) = center)
    pub fn local(&self) -> Vec2 {
        self.world - hex_to_world(self.hex)
    }

    /// 0.0 at the center of its hex, 1.0 on its border
    pub fn distance_from_center(&self) -> f32 {
        hex_norm(self.local())
    }
}

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Owner(pub PlayerId);

/// card this entity was deployed from
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct CardRef(pub CardId);

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Health(pub u32);

/// health of the card when it was deployed: heals never go above it
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct MaxHealth(pub u32);

/// reach of a unit or building, copied from its card: it attacks an enemy at most `range` cells away,
/// and every enemy within `radius` cells of it (0 = only the target)
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reach {
    pub range: u8,
    pub radius: u8,
}

/// effects of the card on its team and on the opponents (`team_effects` / `opps_effects`)
#[derive(Component, Debug, Clone)]
pub struct Effects {
    pub team: CardEffect,
    pub opps: CardEffect,
}

/// a lasting effect of a spell on an entity
#[derive(Debug, Clone)]
pub struct Buff {
    /// name of the spell that gave it
    pub source: String,
    pub effect: CardEffect,
    pub expires_at: Instant,
}

/// buffs (team spells) and malus (enemy spells) currently on an entity
#[derive(Component, Debug, Clone, Default)]
pub struct Buffs(pub Vec<Buff>);

impl Buffs {
    pub fn speed(&self) -> f32 {
        self.0.iter().map(|buff| buff.effect.speed).product()
    }

    pub fn attack_speed(&self) -> f32 {
        self.0.iter().map(|buff| buff.effect.attack_speed).product()
    }

    pub fn protection(&self) -> i32 {
        self.0.iter().map(|buff| buff.effect.protection).sum()
    }

    /// what the clients know about these buffs at `now`
    pub fn to_protocol(&self, now: Instant) -> Vec<BuffState> {
        self.0
            .iter()
            .map(|buff| BuffState {
                card: buff.source.clone(),
                seconds_left: buff.expires_at.saturating_duration_since(now).as_secs_f32(),
            })
            .collect()
    }
}

/// when the entity can attack again (None: right now)
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct AttackCooldown(pub Option<Instant>);

/// marker of a unit, its speed is `team_effects.speed`
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unit;

/// remaining route of a moving unit: the first cell is the next one to reach,
/// the unit stops at `goal` (world position inside the last cell)
#[derive(Component, Debug, Clone, PartialEq)]
pub struct MovePath {
    pub cells: VecDeque<Hex>,
    pub goal: Vec2,
}

/// where the player sent a unit (PlayCard target, UpdateCardTarget): it goes back there after a fight
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Destination(pub Vec2);

/// a unit busy with an enemy: walking to it until it is in range, or fighting it.
/// `target_hex`: cell of the enemy when the path to it was computed (a new path is needed if it moves)
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Engaged {
    pub target: Entity,
    pub target_hex: Hex,
}

/// marker of a building
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Building;

/// marker of the base of a player (a building of the private card BASE_CARD)
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Base;

/// deployed entities on each hex
#[derive(Resource, Debug, Default)]
pub struct Occupancy {
    entities: HashMap<Hex, Vec<Entity>>,
    /// the building of each hex: at most one, and buildings never move
    buildings: HashMap<Hex, Entity>,
}

impl Occupancy {
    /// every entity on `hex`, of any player
    pub fn at(&self, hex: Hex) -> &[Entity] {
        self.entities.get(&hex).map_or(&[], Vec::as_slice)
    }

    /// true if a building stands on `hex` (units can share a cell with it)
    pub fn has_building(&self, hex: Hex) -> bool {
        self.buildings.contains_key(&hex)
    }

    /// spawn the entity of `card` at `pos`, owned by `owner` (None = neutral, ex: game events).
    /// returns None for spells (never deployed) and positions outside the map
    pub fn deploy(
        &mut self,
        commands: &mut Commands,
        map: &Map,
        owner: Option<PlayerId>,
        card_id: CardId,
        card: &Card,
        pos: Position,
    ) -> Option<Entity> {
        if !map.contains(pos.hex) {
            return None;
        }

        let base = (
            pos,
            CardRef(card_id),
            Effects { team: card.team_effects.clone(), opps: card.opps_effects.clone() },
            Buffs::default(),
            AttackCooldown::default(),
        );
        let entity = match card.card_type {
            CardType::Spell { .. } => return None,
            CardType::Unit { health, range, radius } => commands
                .spawn((base, Health(health), MaxHealth(health), Reach { range, radius }, Unit))
                .id(),
            CardType::Building { health, range, radius } => {
                let entity = commands
                    .spawn((base, Health(health), MaxHealth(health), Reach { range, radius }, Building))
                    .id();
                // indexed now: the spawn is deferred, a second building played in the same tick must see it
                self.buildings.insert(pos.hex, entity);
                entity
            }
        };

        if let Some(owner) = owner {
            commands.entity(entity).insert(Owner(owner));
        }

        self.insert(pos.hex, entity);
        Some(entity)
    }

    /// move `entity` (whose position is `pos`) to `world`
    /// returns false, without moving, if `world` is outside the map
    pub fn move_to(&mut self, map: &Map, entity: Entity, pos: &mut Position, world: Vec2) -> bool {
        let new = Position::from_world(world);
        if !map.contains(new.hex) {
            return false;
        }

        if new.hex != pos.hex {
            self.remove(pos.hex, entity);
            self.insert(new.hex, entity);
        }
        *pos = new;
        true
    }

    /// remove `entity` (whose position is `pos`) from the index and the world
    pub fn despawn(&mut self, commands: &mut Commands, entity: Entity, pos: &Position) {
        self.remove(pos.hex, entity);
        if self.buildings.get(&pos.hex) == Some(&entity) {
            self.buildings.remove(&pos.hex);
        }
        commands.entity(entity).despawn();
    }

    fn insert(&mut self, hex: Hex, entity: Entity) {
        self.entities.entry(hex).or_default().push(entity);
    }

    fn remove(&mut self, hex: Hex, entity: Entity) {
        let Some(entities) = self.entities.get_mut(&hex) else {
            return;
        };
        entities.retain(|&e| e != entity);
        if entities.is_empty() {
            self.entities.remove(&hex);
        }
    }
}
