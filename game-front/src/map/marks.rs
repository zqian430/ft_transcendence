//! simple shapes drawn on the ground: rings, highlighted cell, fog

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;

/// a shape and its colour, created once and shared by everything that looks the same
pub struct Mark {
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
}

impl Mark {
    pub fn new(world: &mut World, shape: impl Into<Mesh>, color: Color) -> Self {
        Mark {
            mesh: world.resource_mut::<Assets<Mesh>>().add(shape),
            material: world.resource_mut::<Assets<StandardMaterial>>().add(unlit(color)),
        }
    }

    pub fn at(&self, transform: Transform) -> impl Bundle + use<> {
        (Mesh3d(self.mesh.clone()), MeshMaterial3d(self.material.clone()), transform)
    }
}

/// always the same colour, whatever the light; see-through when the colour is
pub fn unlit(color: Color) -> StandardMaterial {
    StandardMaterial { unlit: true, ..StandardMaterial::from(color) }
}

/// lays a shape down on a cell: Bevy draws the flat shapes standing up
pub fn lying_on(pos: Vec2, height: f32) -> Transform {
    Transform::from_xyz(pos.x, height, pos.y).with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
}
