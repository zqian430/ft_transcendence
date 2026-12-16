//! units walking along their MovePath

use bevy_ecs::prelude::*;

use super::clock::GameClock;
use crate::cards::{Buffs, Effects, MovePath, Occupancy, Owner, Position, Unit};
use crate::combat::{self, Relations};
use crate::constants::UNIT_SPEED_SCALE;
use crate::map::coords::hex_to_world;
use crate::map::{Map, move_cost};
use crate::player::Player;

/// moves every unit with a MovePath at its speed (card, buffs and element of its owner),
pub(crate) fn move_units(
    clock: Res<GameClock>,
    map: Res<Map>,
    mut occupancy: ResMut<Occupancy>,
    players: Query<&Player>,
    mut units: Query<
        (
            Entity,
            &mut Position,
            &mut MovePath,
            &Effects,
            &Buffs,
            Option<&Owner>,
        ),
        With<Unit>,
    >,
    mut commands: Commands,
) {
    let relations = Relations::new(players.iter());
    for (entity, mut pos, mut path, effects, buffs, owner) in &mut units {
        // distance this unit can cover during this tick on a cell of move cost 1
        let speed = combat::speed(effects, buffs, relations.bonus(owner.map(|owner| owner.0)));
        let mut budget = speed * UNIT_SPEED_SCALE * clock.delta_secs();

        while budget > 0.0 {
            let Some(&next) = path.cells.front() else {
                break;
            };
            // center of each cell on the way, the exact goal in the last one
            let destination = if path.cells.len() == 1 {
                path.goal
            } else {
                hex_to_world(next)
            };

            // the terrain under the unit slows it down
            let Some(cost) = map
                .get_cell(pos.hex())
                .and_then(|cell| move_cost(cell.terrain))
            else {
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
