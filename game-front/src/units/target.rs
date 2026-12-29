//! Which enemy the selected units were sent to attack: a red ring on the target.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use game_protocol::EntityId;

use crate::players::OtherPlayers;
use crate::selection::Selection;
use crate::units::deployed::{Deployed, Units};

/// the ring sits just above the ground so it does not fight the unit for depth
const RING_HEIGHT: f32 = 0.1;
// wider than the ring of a selected unit
const RING_INNER: f32 = 0.6;
const RING_OUTER: f32 = 0.75;
const RING_COLOR: Color = Color::srgb(1.0, 0.15, 0.1);

/// our unit → the enemy it was sent to attack
#[derive(Resource, Default)]
pub struct Targets(HashMap<EntityId, EntityId>);

impl Targets {
    /// the unit was sent to a cell (None) or to an enemy (Some)
    pub fn set(&mut self, unit: EntityId, enemy: Option<EntityId>) {
        match enemy {
            Some(enemy) => {
                self.0.insert(unit, enemy);
            }
            None => {
                self.0.remove(&unit);
            }
        }
    }
}

/// a red ring drawn on an enemy the selected units attack
#[derive(Component)]
pub struct TargetRing;

/// mesh and material for the target ring, created once
#[derive(Resource)]
pub struct TargetRingModel {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

impl FromWorld for TargetRingModel {
    fn from_world(world: &mut World) -> Self {
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        let mesh = meshes.add(Torus::new(RING_INNER, RING_OUTER));

        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        let material = materials.add(StandardMaterial {
            base_color: RING_COLOR,
            unlit: true,
            ..default()
        });

        TargetRingModel {
            mesh,
            material,
        }
    }
}

#[allow(clippy::too_many_arguments)]
/// draws one red ring on each enemy the selected units attack
pub fn show_targets(
    mut commands: Commands,
    mut targets: ResMut<Targets>,
    selection: Res<Selection>,
    units: Res<Units>,
    deployed: Query<&Deployed>,
    players: Res<OtherPlayers>,
    rings: Query<(Entity, &ChildOf), With<TargetRing>>,
    model: Res<TargetRingModel>,
) {
    // drop an entry when its unit is gone, its enemy left sight, or the enemy
    // is now an ally; keeps rings from persisting on stale or friendly targets
    targets.0.retain(|unit, enemy| {
        units.entities.contains_key(unit)
            && units
                .entities
                .get(enemy)
                .and_then(|e| deployed.get(*e).ok())
                .is_some_and(|d| !d.is_ally(&players))
    });

    // the drawn targets of the selected units; nothing wanted otherwise
    let wanted = match &*selection {
        Selection::Units(ids) => ids
            .iter()
            .filter_map(|id| targets.0.get(id))
            .filter_map(|enemy| units.entities.get(enemy).copied())
            .collect::<HashSet<Entity>>(),
        _ => HashSet::new(),
    };

    // despawn rings whose parent is not wanted
    for (ring, parent) in rings.iter() {
        if !wanted.contains(&parent.0) {
            commands.entity(ring).despawn();
        }
    }

    // spawn a ring as child of each wanted entity that has none
    for entity in &wanted {
        let has_ring = rings.iter().any(|(_, parent)| parent.0 == *entity);
        if !has_ring {
            commands.entity(*entity).with_child((
                TargetRing,
                Mesh3d(model.mesh.clone()),
                MeshMaterial3d(model.material.clone()),
                Transform::from_xyz(0.0, RING_HEIGHT, 0.0),
            ));
        }
    }
}

/// a new match starts with no target
pub fn clear_targets(mut targets: ResMut<Targets>) {
    targets.0.clear();
}
