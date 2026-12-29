pub mod current;
pub mod draw;
pub mod fog;
pub mod marks;
pub mod models;
mod random;
pub mod resource_owners;
mod variants;
mod water;

use bevy::prelude::*;

pub struct MapPlugin;

impl Plugin for MapPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            current::CurrentMapPlugin,
            draw::DrawPlugin,
            fog::FogPlugin,
            resource_owners::ResourceOwnersPlugin,
        ));
    }
}
