//! a ring on the ground around some units

use std::collections::HashSet;

use bevy::prelude::*;

use crate::map::marks::Mark;

/// just above the ground so it does not fight with the ground material
const RING_HEIGHT: f32 = 0.1;

/// puts a ring on each wanted unit that has none, and removes the other rings.
/// `R` is the marker of this kind of ring: a unit can have one of each kind
pub fn show_rings<R: Component + Default>(
    commands: &mut Commands,
    wanted: &HashSet<Entity>,
    rings: &Query<(Entity, &ChildOf), With<R>>,
    model: &Mark,
) {
    for (ring, parent) in rings {
        if !wanted.contains(&parent.0) {
            commands.entity(ring).despawn();
        }
    }
    for unit in wanted {
        let has_ring = rings.iter().any(|(_, parent)| parent.0 == *unit);
        if !has_ring {
            let transform = Transform::from_xyz(0.0, RING_HEIGHT, 0.0);
            commands.entity(*unit).with_child((R::default(), model.at(transform)));
        }
    }
}
