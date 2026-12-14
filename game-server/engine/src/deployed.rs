use std::collections::{HashMap, VecDeque};

use bevy_ecs::prelude::*;
use hexx::{Hex, Vec2};

use crate::card::{CardId, CardType};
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

#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Attack {
    pub damage: u32,
    pub range: u8,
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

/// marker of a building
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Building;

/// deployed entities on each hex
#[derive(Resource, Debug, Default)]
pub struct Occupancy(HashMap<Hex, Vec<Entity>>);

impl Occupancy {
    /// every entity on `hex`, of any player
    pub fn at(&self, hex: Hex) -> &[Entity] {
        self.0.get(&hex).map_or(&[], Vec::as_slice)
    }

    pub fn is_empty(&self, hex: Hex) -> bool {
        self.at(hex).is_empty()
    }

    // Place the entity of a card at `pos`
    pub fn deploy(
        &mut self,
        commands: &mut Commands,
        map: &Map,
        owner: Option<PlayerId>,
        card_id: CardId,
        card_type: &CardType,
        pos: Position,
    ) -> Option<Entity> {
        if !map.contains(pos.hex) {
            return None;
        }

        let base = (pos, CardRef(card_id));
        let entity = match *card_type {
            CardType::Spell { .. } => return None,
            CardType::Unit {
                health,
                damage,
                range,
                speed,
            } => commands
                .spawn((
                    base,
                    Health(health),
                    Attack { damage, range },
                    Unit { speed },
                ))
                .id(),
            CardType::Building {
                health,
                damage,
                range,
            } => commands
                .spawn((base, Health(health), Attack { damage, range }, Building))
                .id(),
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
        commands.entity(entity).despawn();
    }

    fn insert(&mut self, hex: Hex, entity: Entity) {
        self.0.entry(hex).or_default().push(entity);
    }

    fn remove(&mut self, hex: Hex, entity: Entity) {
        let Some(entities) = self.0.get_mut(&hex) else {
            return;
        };
        entities.retain(|&e| e != entity);
        if entities.is_empty() {
            self.0.remove(&hex);
        }
    }
}
