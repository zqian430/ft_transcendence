use std::collections::{HashMap, VecDeque};

use bevy_ecs::prelude::*;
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

/// reach of a unit or building, copied from its card (`range` and `radius` of the specs)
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

/// marker + movement speed of a unit
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unit {
    pub speed: u8,
}

/// remaining route of a moving unit: the first cell is the next one to reach,
/// the unit stops at `goal` (world position inside the last cell)
#[derive(Component, Debug, Clone, PartialEq)]
pub struct MovePath {
    pub cells: VecDeque<Hex>,
    pub goal: Vec2,
}

/// marker of a building, with the `speed` of its card
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Building {
    pub speed: u8,
}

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
        );
        let entity = match card.card_type {
            CardType::Spell { .. } => return None,
            CardType::Unit { health, range, radius, speed } => commands
                .spawn((base, Health(health), Reach { range, radius }, Unit { speed }))
                .id(),
            CardType::Building { health, range, radius, speed } => {
                let entity = commands
                    .spawn((base, Health(health), Reach { range, radius }, Building { speed }))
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
