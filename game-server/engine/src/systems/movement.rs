//! units walking along their MovePath

use bevy_ecs::prelude::*;

use crate::constants::UNIT_SPEED_SCALE;
use crate::deployed::{MovePath, Occupancy, Position, Unit};
use super::clock::GameClock;
use crate::map::{Map, move_cost};
use crate::map::coords::hex_to_world;

/// moves every unit with a MovePath, slowed down by the terrain of the cell it is on.
/// the MovePath is removed when the goal is reached, or if the unit is stuck (Water)
pub(crate) fn move_units(
    clock: Res<GameClock>,
    map: Res<Map>,
    mut occupancy: ResMut<Occupancy>,
    mut units: Query<(Entity, &Unit, &mut Position, &mut MovePath)>,
    mut commands: Commands,
) {
    for (entity, unit, mut pos, mut path) in &mut units {
        // distance this unit can cover during this tick on a cell of move cost 1
        let mut budget = unit.speed as f32 * UNIT_SPEED_SCALE * clock.delta_secs();

        while budget > 0.0 {
            let Some(&next) = path.cells.front() else {
                break;
            };
            // center of each cell on the way, the exact goal in the last one
            let destination = if path.cells.len() == 1 { path.goal } else { hex_to_world(next) };

            // the terrain under the unit slows it down
            let Some(cost) = map.get_cell(pos.hex()).and_then(|cell| move_cost(cell.terrain)) else {
                path.cells.clear();
                break;
            };
            let reachable = budget / cost as f32;
            let offset = destination - pos.world();
            let distance = offset.length();

            if reachable >= distance {
                // reaches this step and keeps the rest of the budget for the next one
                occupancy.move_to(&map, entity, &mut pos, destination);
                budget -= distance * cost as f32;
                path.cells.pop_front();
            } else {
                let step = pos.world() + offset / distance * reachable;
                occupancy.move_to(&map, entity, &mut pos, step);
                budget = 0.0;
            }
        }

        if path.cells.is_empty() {
            commands.entity(entity).remove::<MovePath>();
        }
    }
}
