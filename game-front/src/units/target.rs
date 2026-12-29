//! Which enemy the selected units were sent to attack: a red ring on the target.

use std::collections::{HashMap, HashSet};

use bevy::prelude::*;
use game_protocol::EntityId;

use crate::game_state::{AppState, FrameSet};
use crate::map::marks::Mark;
use crate::players::OtherPlayers;
use crate::selection::Selection;
use crate::units::deployed::{Deployed, Units};
use crate::units::ring::show_rings;
use crate::units::select::show_selected_units;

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
#[derive(Component, Default)]
struct TargetRing;

/// mesh and material for the target ring, created once
#[derive(Resource)]
struct TargetRingModel(Mark);

impl FromWorld for TargetRingModel {
    fn from_world(world: &mut World) -> Self {
        TargetRingModel(Mark::new(world, Torus::new(RING_INNER, RING_OUTER), RING_COLOR))
    }
}

/// draws one red ring on each enemy the selected units attack
fn show_targets(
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

    show_rings(&mut commands, &wanted, &rings, &model.0);
}

/// a new match starts with no target
fn clear_targets(mut targets: ResMut<Targets>) {
    targets.0.clear();
}

pub struct TargetPlugin;

impl Plugin for TargetPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Targets>()
            .init_resource::<TargetRingModel>()
            // show_selected_units forgets the units that are gone
            .add_systems(Update, show_targets.in_set(FrameSet::Show).after(show_selected_units))
            .add_systems(OnExit(AppState::InGame), clear_targets);
    }
}
